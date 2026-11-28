use async_trait::async_trait;
use kernel::{InviteId, ListId, UserId};

use super::{Invite, Membership};

pub type Result<T> = std::result::Result<T, DomainError>;

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
	#[error("not found")]
	NotFound,
	#[error("already exists")]
	AlreadyExists,
	#[error("db error: {0}")]
	Database(#[from] sqlx::Error),
}

#[async_trait]
pub trait CollabRepository: Send + Sync {
	async fn create_invite(&self, invite: &Invite) -> Result<()>;
	async fn accept_invite(
		&self,
		id: InviteId,
		user_id: UserId,
	) -> Result<Membership>;
	async fn decline_invite(&self, id: InviteId, user_id: UserId)
	-> Result<()>;
	async fn find_invite(&self, id: InviteId) -> Result<Option<Invite>>;
	async fn pending_invites(&self, user_id: UserId) -> Result<Vec<Invite>>;

	async fn add_member(&self, membership: &Membership) -> Result<()>;
	async fn is_member(&self, list_id: ListId, user_id: UserId)
	-> Result<bool>;
	async fn is_owner(&self, list_id: ListId, user_id: UserId) -> Result<bool>;

	async fn members(&self, list_id: ListId) -> Result<Vec<Membership>>;
	async fn user_lists(&self, user_id: UserId) -> Result<Vec<Membership>>;
	async fn remove_member(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<()>;
	async fn delete_list(&self, list_id: ListId) -> Result<()>;
}
