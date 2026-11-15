use std::sync::Arc;

use kernel::{ListId, UserId};

use crate::domain::{DomainError, Memberships, TaskList, TaskListRepository};

#[derive(Clone)]
pub struct ListAccess {
	lists: Arc<dyn TaskListRepository>,
	memberships: Arc<dyn Memberships>,
}

impl ListAccess {
	pub fn new(
		lists: Arc<dyn TaskListRepository>,
		memberships: Arc<dyn Memberships>,
	) -> Self {
		Self { lists, memberships }
	}

	#[tracing::instrument(skip_all, fields(%user_id, %list_id))]
	pub async fn ensure_member(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<TaskList, DomainError> {
		let list = self
			.lists
			.find_by_id(list_id)
			.await?
			.ok_or(DomainError::NotFound)?;

		if self.memberships.is_member(user_id, list_id).await? {
			Ok(list)
		} else {
			tracing::warn!("access denied: not a list member");
			Err(DomainError::Forbidden)
		}
	}

	pub async fn ensure_owner(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<TaskList, DomainError> {
		let list = self
			.lists
			.find_by_id(list_id)
			.await?
			.ok_or(DomainError::NotFound)?;

		if list.owner_id() == user_id {
			Ok(list)
		} else {
			Err(DomainError::Forbidden)
		}
	}
}
