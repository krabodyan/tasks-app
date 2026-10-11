use std::sync::Arc;

use kernel::{ListId, UserId};

use super::access::ListAccess;
use crate::domain::{Memberships, Result, TaskList, TaskListRepository};

#[derive(Clone)]
pub struct TaskListService {
	access: ListAccess,
	lists: Arc<dyn TaskListRepository>,
	memberships: Arc<dyn Memberships>,
}

impl TaskListService {
	#[must_use]
	pub fn new(
		access: ListAccess,
		lists: Arc<dyn TaskListRepository>,
		memberships: Arc<dyn Memberships>,
	) -> Self {
		Self {
			access,
			lists,
			memberships,
		}
	}

	pub async fn ensure_access(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<TaskList> {
		self.access.ensure(list_id, user_id).await
	}

	pub async fn create(&self, list: &TaskList) -> Result<()> {
		self.memberships
			.register_list(list.owner_id(), list.id())
			.await?;

		self.lists.insert(list).await?;

		Ok(())
	}
}
