use anyhow::Result;
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

#[derive(Default)]
pub struct TaskEventDlqHandler {}

#[async_trait::async_trait]
impl MessageHandler for TaskEventDlqHandler {
	async fn handle(&self, data: &[u8]) -> Result<()> {
		let env: Envelope<TaskEventV1> = serde_json::from_slice(data)?;

		tracing::warn!(?env, "received event DLQ");

		Ok(())
	}
}
