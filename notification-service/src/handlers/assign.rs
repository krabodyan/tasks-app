use anyhow::{Result, bail};
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

#[derive(Default)]
pub struct AssignEventHandler {}

#[async_trait::async_trait]
impl MessageHandler for AssignEventHandler {
	async fn handle(&self, data: &[u8]) -> Result<()> {
		let env: Envelope<TaskEventV1> = serde_json::from_slice(data)?;

		if !env.payload.is_assign() {
			return Ok(());
		}

		tracing::info!(
			"assign event at {} - {}: {}",
			env.occurred_at.time(),
			env.payload.routing_key(),
			env.event_id,
		);

		match env.payload {
			TaskEventV1::AssignmentRequested { task_id: _ } => {
				bail!("assign request error");
				// tracing::info!("task {task_id} assign requested");
			}

			TaskEventV1::AssignmentReverted { task_id } => {
				tracing::info!("task {task_id} assign reverted");
			}

			_ => {}
		}

		Ok(())
	}
}
