use async_trait::async_trait;
use kernel::{ListId, UserId};

use super::Result;

#[async_trait]
pub trait MembershipChecker: Send + Sync {
	async fn is_member(&self, user_id: UserId, list_id: ListId)
	-> Result<bool>;

	async fn register_list(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<()>;
}
