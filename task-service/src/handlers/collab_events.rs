use anyhow::Result;
use async_trait::async_trait;
use contracts::Envelope;
use contracts::events::CollabEventV1;
use infra::amqp::MessageHandler;

use crate::service::TaskService;

pub struct CollabEventHandler {
	tasks: TaskService,
}

impl CollabEventHandler {
	#[must_use]
	pub fn new(tasks: TaskService) -> Self {
		Self { tasks }
	}
}

#[async_trait]
impl MessageHandler for CollabEventHandler {
	type Event = CollabEventV1;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		match env.payload {
			CollabEventV1::MemberLeft { list_id, user_id } => {
				tracing::info!("member left: {list_id} - {user_id}");
				self.tasks.unassign_member(list_id, user_id).await?;
			}
			other => {
				tracing::info!("skip: {other:#?}");
			}
		}
		Ok(())
	}
}
