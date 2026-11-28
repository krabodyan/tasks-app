use anyhow::ensure;
use contracts::Envelope;
use futures_util::StreamExt;
use lapin::Channel;
use lapin::message::Delivery;
use lapin::options::{
	BasicAckOptions, BasicConsumeOptions, BasicNackOptions,
	BasicPublishOptions, BasicQosOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use serde::de::DeserializeOwned;
use tokio_util::sync::CancellationToken;
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt as _;

#[async_trait::async_trait]
pub trait MessageHandler: Send + Sync {
	type Event: DeserializeOwned;

	async fn handle(&self, env: Envelope<Self::Event>) -> anyhow::Result<()>;
}

async fn process<H>(handler: &H, queue: &str, data: &[u8]) -> anyhow::Result<()>
where
	H: MessageHandler,
{
	let env = serde_json::from_slice::<Envelope<H::Event>>(data)?;

	let span = tracing::info_span!(
		"amqp.consume",
		queue,
		trace_id = tracing::field::Empty
	);

	if let Some(tp) = &env.traceparent {
		_ = span.set_parent(crate::tracing::extract_traceparent(tp));
		if let Some(id) = crate::tracing::trace_id(&span) {
			span.record("trace_id", id);
		}
	}

	handler.handle(env).instrument(span).await
}

const MAX_ATTEMPTS: i64 = 3;
const RETRY_HEADER: &str = "x-retry-count";

fn attempts(delivery: &Delivery) -> i64 {
	delivery
		.properties
		.headers()
		.as_ref()
		.and_then(|headers| headers.inner().get(RETRY_HEADER))
		.and_then(|count| {
			match count {
				AMQPValue::LongLongInt(n) => Some(*n),
				_ => None,
			}
		})
		.unwrap_or(0)
}

async fn retry(
	ch: &Channel,
	queue: &str,
	delivery: &Delivery,
) -> anyhow::Result<()> {
	let mut headers = delivery
		.properties
		.headers()
		.clone()
		.unwrap_or_default();

	headers.insert(
		RETRY_HEADER.into(),
		AMQPValue::LongLongInt(attempts(delivery) + 1),
	);

	let confirm = ch
		.basic_publish(
			"".into(),
			queue.into(),
			BasicPublishOptions::default(),
			&delivery.data,
			delivery.properties.clone().with_headers(headers),
		)
		.await?
		.await?;

	ensure!(!confirm.is_nack(), "broker did not ack the retry message");

	Ok(())
}

pub async fn consume<H>(
	ch: &Channel,
	queue: &str,
	tag: &str,
	ct: CancellationToken,
	handler: &H,
) -> lapin::Result<()>
where
	H: MessageHandler,
{
	consume_with_retry(ch, queue, None, tag, ct, handler).await
}

pub async fn consume_with_retry<H>(
	ch: &Channel,
	queue: &str,
	retry_queue: Option<&str>,
	tag: &str,
	ct: CancellationToken,
	handler: &H,
) -> lapin::Result<()>
where
	H: MessageHandler,
{
	ch.basic_qos(10, BasicQosOptions::default()).await?;

	let mut consumer = ch
		.basic_consume(
			queue.into(),
			tag.into(),
			BasicConsumeOptions {
				no_ack: false,
				..Default::default()
			},
			FieldTable::default(),
		)
		.await?;

	loop {
		tokio::select! {
			() = ct.cancelled() => {
				break
			}

			next = consumer.next() => {
				let Some(delivery) = next else {
					break;
				};

				let delivery = delivery?;

				let result = process(handler, queue, &delivery.data).await;

				metrics::counter!(
					"amqp_messages_consumed_total",
					"queue" => queue.to_owned(),
					"result" => if result.is_ok() { "ok" } else { "err" }
				)
				.increment(1);

				match result {
					Ok(()) => {
						delivery.ack(BasicAckOptions::default()).await?;
					}

					Err(e) => {
						tracing::error!(error = %e, "handler error");

						let transient = !e.is::<serde_json::Error>() &&
							attempts(&delivery) + 1 < MAX_ATTEMPTS;

						match retry_queue {
							Some(rq) if transient => {
								match retry(ch, rq, &delivery).await {
									Ok(()) => {
										delivery
											.ack(BasicAckOptions::default())
											.await?;
									}

									Err(e) => {
										tracing::error!(error = %e, "retry error");
										delivery
											.nack(BasicNackOptions::default())
											.await?;
									}
								}
							}

							_ => {
								delivery
									.nack(BasicNackOptions::default())
									.await?;
							}
						}
					}
				}
			}
		}
	}

	Ok(())
}
