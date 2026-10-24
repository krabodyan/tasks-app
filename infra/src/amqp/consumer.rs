use futures_util::StreamExt;
use lapin::Channel;
use lapin::options::{
	BasicAckOptions, BasicConsumeOptions, BasicNackOptions, BasicQosOptions,
};
use lapin::types::FieldTable;
use tokio_util::sync::CancellationToken;

#[async_trait::async_trait]
pub trait MessageHandler: Send + Sync {
	async fn handle(&self, data: &[u8]) -> anyhow::Result<()>;
}

pub async fn consume(
	ch: &Channel,
	queue: &str,
	tag: &str,
	ct: CancellationToken,
	handler: &impl MessageHandler,
) -> lapin::Result<()> {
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

				match handler.handle(&delivery.data).await {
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
