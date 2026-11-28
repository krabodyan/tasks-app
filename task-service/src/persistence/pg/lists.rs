use async_trait::async_trait;
use contracts::events::TaskEventV1;
use kernel::ListId;
use sqlx::PgPool;
use uuid::Uuid;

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

	async fn delete(&self, list: &TaskList) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		let res = sqlx::query(
			"
			DELETE FROM task_lists
			WHERE id = $1
			",
		)
		.bind(list.id())
		.execute(&mut *tx)
		.await?;

		if res.rows_affected() == 0 {
			return Err(DomainError::NotFound);
		}

		let event = TaskEventV1::ListDeleted { list_id: list.id() };

		infra::outbox::insert(
			&mut tx,
			event.aggregate_id(),
			event.routing_key(),
			event,
		)
		.await?;

		tx.commit().await?;

		Ok(())
	}

	async fn find_by_ids(&self, ids: &[ListId]) -> Result<Vec<TaskList>> {
		let ids: Vec<Uuid> = ids.iter().copied().map(Uuid::from).collect();

		sqlx::query_as(
			"
			SELECT *
			FROM task_lists
			WHERE id = ANY($1)
			",
		)
		.bind(ids)
		.fetch_all(&self.pool)
		.await
		.map_err(Into::into)
	}
}
