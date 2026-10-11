use std::sync::Arc;

use contracts::events::TaskEventV1;
use kernel::{ListId, TaskId, UserId};

use super::access::ListAccess;
use crate::domain::{
	DomainError, Result, Task, TaskEventPublisher, TaskList, TaskPatch,
	TaskRepository,
};

#[derive(Clone)]
pub struct TaskService {
	access: ListAccess,
	tasks: Arc<dyn TaskRepository>,
	events: Arc<dyn TaskEventPublisher>,
}

impl TaskService {
	#[must_use]
	pub fn new(
		access: ListAccess,
		tasks: Arc<dyn TaskRepository>,
		events: Arc<dyn TaskEventPublisher>,
	) -> Self {
		Self {
			access,
			tasks,
			events,
		}
	}

	async fn ensure_access(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<TaskList> {
		self.access.ensure(list_id, user_id).await
	}

	pub async fn create(&self, user_id: UserId, task: &Task) -> Result<()> {
		self.ensure_access(task.list_id(), user_id).await?;

		self.tasks.insert(task).await?;

		let event = TaskEventV1::Created { task_id: task.id() };
		self.events.publish(event).await?;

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

		self.ensure_access(task.list_id(), user_id).await?;

		task.apply(patch);

		self.tasks.update(&task).await?;

		let event = TaskEventV1::Updated { task_id: task.id() };
		self.events.publish(event).await?;

		Ok(())
	}

	pub async fn get(&self, user_id: UserId, task_id: TaskId) -> Result<Task> {
		let task = self
			.tasks
			.find_by_id(task_id)
			.await?
			.ok_or(DomainError::NotFound)?;

		self.ensure_access(task.list_id(), user_id).await?;

		Ok(task)
	}

	pub async fn find_by_list(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<Vec<Task>> {
		self.ensure_access(list_id, user_id).await?;
		self.tasks.find_by_list(list_id).await
	}
}
