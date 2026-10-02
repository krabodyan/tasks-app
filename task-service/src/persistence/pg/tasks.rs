use kernel::{ListId, TaskId};
use sqlx::PgPool;

use super::storage;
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

impl TaskRepository for PgTaskRepository {
	async fn insert(&self, task: &Task) -> Result<()> {
		sqlx::query(
			"
			INSERT INTO tasks
			(id, list_id, title, description, status, due_date, assignee, assignment_state)
			VALUES
			($1, $2, $3, $4, $5, $6, $7, $8, $9)
			"
		)
		.bind(task.id())
		.bind(task.list_id())
		.bind(task.title())
		.bind(task.description())
		.bind(task.status())
		.bind(task.due_date())
		.bind(task.assignee())
		.bind(task.assignment_state())
		.execute(&self.pool)
		.await
		.map_err(storage)?;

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
		 	assignee = $6,
		 	assignment_state = $7,
		 	reviewed_by = $8
		 	WHERE id = $1
		 	",
		)
		.bind(task.id())
		.bind(task.title())
		.bind(task.description())
		.bind(task.status())
		.bind(task.due_date())
		.bind(task.assignee())
		.bind(task.assignment_state())
		.execute(&self.pool)
		.await
		.map_err(storage)?;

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
		.map_err(storage)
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
		.map_err(storage)
	}
}
