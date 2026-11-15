use contracts::Envelope;
use futures_util::StreamExt;
use lapin::Channel;
use lapin::options::{
	BasicAckOptions, BasicConsumeOptions, BasicNackOptions, BasicQosOptions,
};
use lapin::types::FieldTable;
use serde::de::DeserializeOwned;
use tokio_util::sync::CancellationToken;
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt as _;

#[async_trait::async_trait]
pub trait MessageHandler: Send + Sync {
	type Event: DeserializeOwned;

	async fn handle(&self, data: Envelope<Self::Event>) -> anyhow::Result<()>;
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
						delivery.nack(BasicNackOptions::default()).await?;
					}
				}
			}
		}
	}

	Ok(())
}
