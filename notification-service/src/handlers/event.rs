#![allow(unused)] // TODO remove

use anyhow::Result;
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

#[derive(Default)]
pub struct EventHandler {}

#[async_trait::async_trait]
impl MessageHandler for EventHandler {
	async fn handle(&self, data: &[u8]) -> Result<()> {
		let env: Envelope<TaskEventV1> = serde_json::from_slice(data)?;

		tracing::info!(?env, "received event");

		// anyhow::bail!("some error");

		Ok(())
	}
}
