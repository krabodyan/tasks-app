use std::sync::Arc;

use kernel::{ListId, UserId};

use super::access::ListAccess;
use crate::domain::{
	ListRole, Memberships, Result, TaskList, TaskListRepository,
};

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

	pub async fn create(&self, list: &TaskList) -> Result<()> {
		self.memberships
			.register_list(list.owner_id(), list.id())
			.await?;

		self.lists.insert(list).await?;

		Ok(())
	}

	pub async fn get(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<TaskList> {
		self.access.ensure_member(user_id, list_id).await
	}

	pub async fn find_by_user(
		&self,
		user_id: UserId,
	) -> Result<Vec<(TaskList, ListRole)>> {
		let roles = self.memberships.user_lists(user_id).await?;

		let ids: Vec<ListId> = roles.iter().map(|(id, _)| *id).collect();

		let lists = self.lists.find_by_ids(&ids).await?;

		Ok(lists
			.into_iter()
			.filter_map(|list| {
				roles
					.iter()
					.find(|(id, _)| *id == list.id())
					.map(|(_, role)| (list, *role))
			})
			.collect())
	}

	pub async fn delete(&self, user_id: UserId, list_id: ListId) -> Result<()> {
		let list = self.access.ensure_owner(list_id, user_id).await?;
		self.lists.delete(&list).await
	}
}
