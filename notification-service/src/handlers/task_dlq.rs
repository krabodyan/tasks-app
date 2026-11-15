use anyhow::Result;
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

#[derive(Default)]
pub struct TaskEventDlqHandler {}

#[async_trait::async_trait]
impl MessageHandler for TaskEventDlqHandler {
	type Event = TaskEventV1;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		tracing::warn!(?env, "received event DLQ");
		Ok(())
	}
}
