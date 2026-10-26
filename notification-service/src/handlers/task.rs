use anyhow::Result;
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

#[derive(Default)]
pub struct TaskEventHandler {}

#[async_trait::async_trait]
impl MessageHandler for TaskEventHandler {
	async fn handle(&self, data: &[u8]) -> Result<()> {
		let env: Envelope<TaskEventV1> = serde_json::from_slice(data)?;

		if !env.payload.is_task() {
			return Ok(());
		}

		tracing::info!(
			"task event at {} - {}: {}",
			env.occurred_at.time(),
			env.payload.routing_key(),
			env.event_id,
		);

		match env.payload {
			TaskEventV1::Created { task_id } => {
				tracing::info!("task {task_id} created");
			}

			TaskEventV1::Updated { task_id } => {
				tracing::info!("task {task_id} updated");
			}

			TaskEventV1::Completed { task_id } => {
				tracing::info!("task {task_id} completed");
			}

			_ => {}
		}

		Ok(())
	}
}
