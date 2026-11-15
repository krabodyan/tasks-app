use async_trait::async_trait;
use contracts::Envelope;
use contracts::events::TaskEventV1;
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

async fn write_outbox(
	tx: &mut sqlx::PgTransaction<'_>,
	events: &[TaskEventV1],
) -> Result<()> {
	for event in events {
		let mut env = Envelope::new(event.task_id().into(), event);
		env.traceparent = infra::tracing::current_traceparent();
		let payload = serde_json::to_value(&env)?;

		sqlx::query(
			"INSERT INTO outbox (id, routing_key, payload) VALUES ($1, $2, $3)",
		)
		.bind(env.id())
		.bind(event.routing_key())
		.bind(payload)
		.execute(&mut **tx)
		.await?;
	}
	Ok(())
}

#[async_trait]
impl TaskRepository for PgTaskRepository {
	async fn insert(&self, task: &mut Task) -> Result<()> {
		let mut tx = self.pool.begin().await?;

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
		.execute(&mut *tx)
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

		write_outbox(&mut tx, &task.take_events()).await?;

		tx.commit().await?;

		Ok(())
	}

	async fn delete(&self, task: &mut Task) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		let res = sqlx::query(
			"
			DELETE from tasks
			WHERE id = $1
			",
		)
		.bind(task.id())
		.execute(&mut *tx)
		.await?;

		if res.rows_affected() == 0 {
			return Err(DomainError::NotFound);
		}

		write_outbox(&mut tx, &task.take_events()).await?;

		tx.commit().await?;

		Ok(())
	}

	async fn update(&self, task: &mut Task) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		let res = sqlx::query(
			"
			UPDATE tasks SET
			title = $2,
			description = $3,
			status = $4,
			due_date = $5,
			assignee_id = $6,
			assigned_at = $7,
			assignment_state = $8
		 	WHERE id = $1
		 	",
		)
		.bind(task.id())
		.bind(task.title())
		.bind(task.description())
		.bind(task.status())
		.bind(task.due_date())
		.bind(task.assignee_id())
		.bind(task.assigned_at())
		.bind(task.assignment_state())
		.execute(&mut *tx)
		.await?;

		if res.rows_affected() == 0 {
			return Err(DomainError::NotFound);
		}

		write_outbox(&mut tx, &task.take_events()).await?;

		tx.commit().await?;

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
