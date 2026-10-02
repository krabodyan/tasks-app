use kernel::{ListId, TaskId, UserId};

use crate::domain::{Task, TaskList};

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
	#[error("not found")]
	NotFound,
	#[error("storage error: {0}")]
	Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}

pub type Result<T> = std::result::Result<T, DomainError>;

pub trait TaskRepository {
	async fn insert(&self, task: &Task) -> Result<()>;
	async fn update(&self, task: &Task) -> Result<()>;
	async fn find_by_id(&self, id: TaskId) -> Result<Option<Task>>;
	async fn find_by_list(&self, list_id: ListId) -> Result<Vec<Task>>;
}

pub trait TaskListRepository {
	async fn insert(&self, list: &TaskList) -> Result<()>;
	async fn find_by_id(&self, id: ListId) -> Result<Option<TaskList>>;
	async fn find_by_owner(&self, owner: UserId) -> Result<Vec<TaskList>>;
}
