use kernel::{ListId, TaskId};

use crate::domain::task::Task;
use crate::domain::task_list::TaskList;

#[derive(Debug, Clone, Copy, thiserror::Error, PartialEq, Eq)]
pub enum DomainError {
	#[error("not found")]
	NotFound,
}

pub type Result<T> = std::result::Result<T, DomainError>;

pub trait TaskRepository {
	async fn insert(&self, task: &Task) -> Result<()>;
	async fn update(&self, task: &Task) -> Result<()>;
	async fn find_by_id(&self, id: TaskId) -> Result<Option<Task>>;
	async fn list_by_id(&self, id: ListId) -> Result<Vec<Task>>;
}

pub trait TaskListRepository {
	async fn insert(&self, list: &TaskList) -> Result<()>;
	async fn find_by_id(&self, id: TaskId) -> Result<Option<TaskList>>;
}
