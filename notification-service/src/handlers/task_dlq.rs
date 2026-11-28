use anyhow::Result;
use contracts::Envelope;
use infra::amqp::MessageHandler;

use super::IncomingEvent;

#[derive(Default)]
pub struct TaskEventDlqHandler {}

#[async_trait::async_trait]
impl MessageHandler for TaskEventDlqHandler {
	type Event = IncomingEvent;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		tracing::warn!(?env, "received event DLQ");
		Ok(())
	}
}
