use async_trait::async_trait;
use kernel::{ListId, UserId};
use sqlx::PgPool;

use crate::domain::{DomainError, Result, TaskList, TaskListRepository};

#[derive(Clone)]
pub struct PgTaskListRepository {
	pool: PgPool,
}

impl PgTaskListRepository {
	#[must_use]
	pub fn new(pool: PgPool) -> Self {
		Self { pool }
	}
}

#[async_trait]
impl TaskListRepository for PgTaskListRepository {
	async fn insert(&self, list: &TaskList) -> Result<()> {
		sqlx::query(
			"
			INSERT INTO task_lists
			(id, name, owner_id)
			VALUES
			($1, $2, $3)
			",
		)
		.bind(list.id())
		.bind(list.name())
		.bind(list.owner_id())
		.execute(&self.pool)
		.await
		.map_err(|err| {
			match err {
				sqlx::Error::Database(e) if e.is_unique_violation() => {
					DomainError::AlreadyExists
				}
				other => DomainError::from(other),
			}
		})?;

		Ok(())
	}

	async fn find_by_id(&self, id: ListId) -> Result<Option<TaskList>> {
		sqlx::query_as(
			"
			SELECT *
			FROM task_lists
			WHERE id = $1
			",
		)
		.bind(id)
		.fetch_optional(&self.pool)
		.await
		.map_err(Into::into)
	}

	async fn find_by_owner(&self, owner: UserId) -> Result<Vec<TaskList>> {
		sqlx::query_as(
			"
			SELECT *
			FROM task_lists
			WHERE owner = $1
			",
		)
		.bind(owner)
		.fetch_all(&self.pool)
		.await
		.map_err(Into::into)
	}
}
