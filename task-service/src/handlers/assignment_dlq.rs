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
}

#[async_trait]
impl MessageHandler for AssignmentDlqHandler {
	type Event = TaskEventV1;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		match env.payload {
			TaskEventV1::AssignmentRequested { task_id, .. } => {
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
