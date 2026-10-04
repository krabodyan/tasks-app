use async_trait::async_trait;
use kernel::{ListId, TaskId};
use sqlx::PgPool;

use crate::domain::{DomainError, Result, Task, TaskRepository};

#[derive(Clone)]
pub struct PgTaskRepository {
	pool: PgPool,
}

impl PgTaskRepository {
	#[must_use]
	pub fn new(pool: PgPool) -> Self {
		Self { pool }
	}
}

#[async_trait]
impl TaskRepository for PgTaskRepository {
	async fn insert(&self, task: &Task) -> Result<()> {
		sqlx::query(
			"
			INSERT INTO tasks
			(id, list_id, title, description, status, due_date, assignee_id, assignment_state)
			VALUES
			($1, $2, $3, $4, $5, $6, $7, $8)
			"
		)
		.bind(task.id())
		.bind(task.list_id())
		.bind(task.title())
		.bind(task.description())
		.bind(task.status())
		.bind(task.due_date())
		.bind(task.assignee_id())
		.bind(task.assignment_state())
		.execute(&self.pool)
		.await
		.map_err(|err| match err {
			sqlx::Error::Database(e) if e.is_foreign_key_violation() => {
				DomainError::NotFound
			}
			sqlx::Error::Database(e) if e.is_unique_violation() => {
				DomainError::AlreadyExists
			}
			other => other.into()
		})?;

		Ok(())
	}

	async fn update(&self, task: &Task) -> Result<()> {
		let res = sqlx::query(
			"
			UPDATE tasks SET
			title = $2,
			description = $3,
			status = $4,
			due_date = $5,
			assignee_id = $6,
			assignment_state = $7
		 	WHERE id = $1
		 	",
		)
		.bind(task.id())
		.bind(task.title())
		.bind(task.description())
		.bind(task.status())
		.bind(task.due_date())
		.bind(task.assignee_id())
		.bind(task.assignment_state())
		.execute(&self.pool)
		.await?;

		if res.rows_affected() == 0 {
			return Err(DomainError::NotFound);
		}

		Ok(())
	}

	async fn find_by_id(&self, id: TaskId) -> Result<Option<Task>> {
		sqlx::query_as(
			"
			SELECT * FROM tasks
			WHERE id = $1
			",
		)
		.bind(id)
		.fetch_optional(&self.pool)
		.await
		.map_err(Into::into)
	}

	async fn find_by_list(&self, list_id: ListId) -> Result<Vec<Task>> {
		sqlx::query_as(
			"
			SELECT * FROM tasks
			WHERE list_id = $1
			",
		)
		.bind(list_id)
		.fetch_all(&self.pool)
		.await
		.map_err(Into::into)
	}
}
