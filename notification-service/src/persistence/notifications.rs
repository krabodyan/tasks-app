use chrono::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
	TaskChanged,
	Assigned,
	Invite,
	Reminder,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Notification {
	pub id: Uuid,
	pub user_id: UserId,
	pub list_id: Option<ListId>,
	pub task_id: Option<TaskId>,
	pub kind: NotificationKind,
	pub created_at: DateTime<Utc>,
	pub read_at: Option<DateTime<Utc>>,
}

pub async fn insert(
	tx: &mut sqlx::PgTransaction<'_>,
	user_id: UserId,
	list_id: Option<ListId>,
	task_id: Option<TaskId>,
	kind: NotificationKind,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		INSERT INTO notifications
		(id, user_id, list_id, task_id, kind)
		VALUES
		($1, $2, $3, $4, $5)
		",
	)
	.bind(Uuid::new_v4())
	.bind(user_id)
	.bind(list_id)
	.bind(task_id)
	.bind(kind)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn insert_for_members(
	tx: &mut sqlx::PgTransaction<'_>,
	list_id: ListId,
	task_id: TaskId,
	kind: NotificationKind,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		INSERT INTO notifications
		(id, user_id, list_id, task_id, kind)
		SELECT gen_random_uuid(), user_id, list_id, $2, $3
		FROM list_members
		WHERE list_id = $1
		",
	)
	.bind(list_id)
	.bind(task_id)
	.bind(kind)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn find_by_user(
	pool: &PgPool,
	user_id: UserId,
	unread: Option<bool>,
) -> sqlx::Result<Vec<Notification>> {
	sqlx::query_as(
		"
		SELECT * FROM notifications
		WHERE user_id = $1 AND ($2::bool IS NULL OR (read_at IS NULL) = $2)
		ORDER BY created_at DESC
		",
	)
	.bind(user_id)
	.bind(unread)
	.fetch_all(pool)
	.await
}

pub async fn mark_read(
	pool: &PgPool,
	id: Uuid,
	user_id: UserId,
) -> sqlx::Result<bool> {
	let res = sqlx::query(
		"
		UPDATE notifications
		SET read_at = COALESCE(read_at, NOW())
		WHERE id = $1 AND user_id = $2
		",
	)
	.bind(id)
	.bind(user_id)
	.execute(pool)
	.await?;

	Ok(res.rows_affected() == 1)
}
