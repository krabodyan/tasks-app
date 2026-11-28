use anyhow::Result;
use async_trait::async_trait;
use contracts::Envelope;
use contracts::events::NotifyEventV1;
use infra::amqp::MessageHandler;

use crate::service::TaskService;

pub struct AssignmentResultHandler {
	tasks: TaskService,
}

impl AssignmentResultHandler {
	#[must_use]
	pub fn new(tasks: TaskService) -> Self {
		Self { tasks }
	}
}

#[async_trait]
impl MessageHandler for AssignmentResultHandler {
	type Event = NotifyEventV1;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		match env.payload {
			NotifyEventV1::AssignmentConfirmed { task_id } => {
				tracing::info!("confirm assignment: {task_id}");
				self.tasks.confirm_assignment(task_id).await?;
			}
		}
		Ok(())
	}
}
