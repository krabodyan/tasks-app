use async_trait::async_trait;
use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

use super::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListRole {
	Owner,
	Member,
}

#[async_trait]
pub trait Memberships: Send + Sync {
	async fn is_member(&self, user_id: UserId, list_id: ListId)
	-> Result<bool>;

	async fn register_list(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<()>;

	async fn user_lists(
		&self,
		user_id: UserId,
	) -> Result<Vec<(ListId, ListRole)>>;
}
