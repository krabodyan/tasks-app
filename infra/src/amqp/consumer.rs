use contracts::Envelope;
use contracts::events::TaskEventV1;
use futures_lite::StreamExt;
use lapin::Channel;
use lapin::options::{BasicAckOptions, BasicConsumeOptions, BasicNackOptions};
use lapin::types::FieldTable;
use tokio_util::sync::CancellationToken;

const ACK: BasicAckOptions = BasicAckOptions { multiple: false };
const NACK: BasicNackOptions = BasicNackOptions {
	requeue: false,
	multiple: false,
};

#[allow(clippy::unused_async)]
async fn handle(data: &[u8]) -> anyhow::Result<()> {
	let env: Envelope<TaskEventV1> = serde_json::from_slice(data)?;

	tracing::info!(?env, "received event");

	Ok(())
}

pub async fn run_consumer(
	ch: &Channel,
	ct: CancellationToken,
) -> lapin::Result<()> {
	let mut consumer = ch
		.basic_consume(
			contracts::Q_NOTIFY_EVENTS.into(),
			"notification-service".into(),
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

				match handle(&delivery.data).await {
					Ok(()) => {
						delivery.ack(ACK).await?;
					}

					Err(e) => {
						tracing::error!(error = %e, "handler error");
						delivery.nack(NACK).await?;
					}
				}
			}
		}
	}

	Ok(())
}
