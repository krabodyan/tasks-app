use async_trait::async_trait;
use kernel::{ListId, TaskId};

use crate::domain::{Result, Task, TaskList};

#[async_trait]
pub trait TaskRepository: Send + Sync {
	async fn insert(&self, task: &mut Task) -> Result<()>;
	async fn delete(&self, task: &mut Task) -> Result<()>;
	async fn update(&self, task: &mut Task) -> Result<()>;
	async fn find_by_id(&self, id: TaskId) -> Result<Option<Task>>;
	async fn find_by_list(&self, list_id: ListId) -> Result<Vec<Task>>;
}

#[async_trait]
pub trait TaskListRepository: Send + Sync {
	async fn insert(&self, list: &TaskList) -> Result<()>;
	async fn find_by_id(&self, id: ListId) -> Result<Option<TaskList>>;
	async fn delete(&self, list: &TaskList) -> Result<()>;
	async fn find_by_ids(&self, ids: &[ListId]) -> Result<Vec<TaskList>>;
}
