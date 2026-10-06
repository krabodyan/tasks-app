use async_trait::async_trait;
use kernel::{ListId, TaskId, UserId};

use crate::domain::{Task, TaskList};

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
	#[error("not found")]
	NotFound,
	#[error("already exists")]
	AlreadyExists,
	#[error("db error: {0}")]
	Database(#[from] sqlx::Error),
	#[error("http client error: {0}")]
	Upstream(#[from] reqwest::Error),
}

pub type Result<T> = std::result::Result<T, DomainError>;

#[async_trait]
pub trait TaskRepository: Send + Sync {
	async fn insert(&self, task: &Task) -> Result<()>;
	async fn update(&self, task: &Task) -> Result<()>;
	async fn find_by_id(&self, id: TaskId) -> Result<Option<Task>>;
	async fn find_by_list(&self, list_id: ListId) -> Result<Vec<Task>>;
}

#[async_trait]
pub trait TaskListRepository: Send + Sync {
	async fn insert(&self, list: &TaskList) -> Result<()>;
	async fn find_by_id(&self, id: ListId) -> Result<Option<TaskList>>;
	async fn find_by_owner(&self, owner: UserId) -> Result<Vec<TaskList>>;
}
