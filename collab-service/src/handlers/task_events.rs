use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use contracts::Envelope;
use contracts::events::TaskEventV1;
use infra::amqp::MessageHandler;

use crate::domain::CollabRepository;

pub struct TaskEventHandler {
	collab: Arc<dyn CollabRepository>,
}

impl TaskEventHandler {
	#[must_use]
	pub fn new(collab: Arc<dyn CollabRepository>) -> Self {
		Self { collab }
	}
}

#[async_trait]
impl MessageHandler for TaskEventHandler {
	type Event = TaskEventV1;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		match env.payload {
			TaskEventV1::ListDeleted { list_id } => {
				tracing::info!("list deleted: {list_id}");
				self.collab.delete_list(list_id).await?;
			}
			other => {
				tracing::info!("skip: {other:#?}");
			}
		}
		Ok(())
	}
}
