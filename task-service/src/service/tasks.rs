use std::sync::Arc;

use kernel::{ListId, TaskId, UserId};

use super::access::ListAccess;
use crate::domain::{
	AssignmentState, DomainError, Result, Task, TaskPatch, TaskRepository,
};

#[derive(Clone)]
pub struct TaskService {
	access: ListAccess,
	tasks: Arc<dyn TaskRepository>,
}

impl TaskService {
	#[must_use]
	pub fn new(access: ListAccess, tasks: Arc<dyn TaskRepository>) -> Self {
		Self { access, tasks }
	}

	pub async fn create(&self, user_id: UserId, task: &mut Task) -> Result<()> {
		self.access
			.ensure_member(user_id, task.list_id())
			.await?;

		self.tasks.insert(task).await?;

		Ok(())
	}

	pub async fn update(
		&self,
		user_id: UserId,
		task_id: TaskId,
		patch: TaskPatch,
	) -> Result<()> {
		let Some(mut task) = self.tasks.find_by_id(task_id).await? else {
			return Err(DomainError::NotFound);
		};

		self.access
			.ensure_member(user_id, task.list_id())
			.await?;

		task.apply(patch);

		self.tasks.update(&mut task).await?;

		Ok(())
	}

	pub async fn delete(&self, user_id: UserId, task_id: TaskId) -> Result<()> {
		let Some(mut task) = self.tasks.find_by_id(task_id).await? else {
			return Err(DomainError::NotFound);
		};

		self.access
			.ensure_member(user_id, task.list_id())
			.await?;

		self.tasks.delete(&mut task).await?;

		Ok(())
	}

	pub async fn get(&self, user_id: UserId, task_id: TaskId) -> Result<Task> {
		let task = self
			.tasks
			.find_by_id(task_id)
			.await?
			.ok_or(DomainError::NotFound)?;

		self.access
			.ensure_member(user_id, task.list_id())
			.await?;

		Ok(task)
	}

	pub async fn find_by_list(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<Vec<Task>> {
		self.access.ensure_member(user_id, list_id).await?;
		self.tasks.find_by_list(list_id).await
	}

	pub async fn assign(
		&self,
		user_id: UserId,
		task_id: TaskId,
		assignee_id: UserId,
	) -> Result<()> {
		let Some(mut task) = self.tasks.find_by_id(task_id).await? else {
			return Err(DomainError::NotFound);
		};

		self.access
			.ensure_owner(task.list_id(), user_id)
			.await?;

		self.access
			.ensure_member(assignee_id, task.list_id())
			.await?;

		task.assign(assignee_id)?;

		self.tasks.update(&mut task).await?;

		tracing::info!(%task_id, %assignee_id, "task assigned");

		Ok(())
	}

	pub async fn unassign(
		&self,
		user_id: UserId,
		task_id: TaskId,
	) -> Result<()> {
		let Some(mut task) = self.tasks.find_by_id(task_id).await? else {
			return Err(DomainError::NotFound);
		};

		self.access
			.ensure_owner(task.list_id(), user_id)
			.await?;

		task.unassign();

		self.tasks.update(&mut task).await?;

		Ok(())
	}

	pub async fn compensate_assignment(&self, id: TaskId) -> Result<()> {
		let Some(mut task) = self.tasks.find_by_id(id).await? else {
			return Err(DomainError::NotFound);
		};

		if task.assignment_state() != AssignmentState::Pending {
			return Ok(());
		}

		task.unassign();

		self.tasks.update(&mut task).await?;

		Ok(())
	}

	pub async fn confirm_assignment(&self, id: TaskId) -> Result<()> {
		let Some(mut task) = self.tasks.find_by_id(id).await? else {
			return Err(DomainError::NotFound);
		};

		if task.assignment_state() == AssignmentState::Pending {
			task.confirm_assignment();
			self.tasks.update(&mut task).await?;
		}

		Ok(())
	}

	pub async fn unassign_member(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<()> {
		for mut task in self.tasks.find_by_list(list_id).await? {
			if task.assignee_id() == Some(user_id) {
				task.unassign();
				self.tasks.update(&mut task).await?;
			}
		}

		Ok(())
	}
}
