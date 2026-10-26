use anyhow::Result;
use async_trait::async_trait;
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

use crate::service::TaskService;

pub struct AssignmentDlqHandler {
	tasks: TaskService,
}

impl AssignmentDlqHandler {
	#[must_use]
	pub fn new(tasks: TaskService) -> Self {
		Self { tasks }
	}

	async fn on_event(&self, env: Envelope<TaskEventV1>) -> Result<()> {
		match env.payload {
			TaskEventV1::AssignmentRequested { task_id } => {
				tracing::info!("compensate assignment: {task_id}");
				self.tasks.compensate_assignment(task_id).await?;
			}
			other => {
				tracing::info!("skip: {other:#?}");
			}
		}
		Ok(())
	}
}

#[async_trait]
impl MessageHandler for AssignmentDlqHandler {
	async fn handle(&self, data: &[u8]) -> Result<()> {
		let env: Envelope<TaskEventV1> = serde_json::from_slice(data)?;

		self.on_event(env).await?;

		Ok(())
	}
}
