use contracts::events::TaskEventV1;

use crate::domain::Result;

#[async_trait::async_trait]
pub trait TaskEventPublisher: Send + Sync {
	async fn publish(&self, event: TaskEventV1) -> Result<()>;
}
