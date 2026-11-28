use chrono::{DateTime, Duration, Utc};
use kernel::{ListId, TaskId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

const REMIND_BEFORE: Duration = Duration::hours(1);

pub async fn schedule(
	tx: &mut sqlx::PgTransaction<'_>,
	task_id: TaskId,
	user_id: UserId,
	due_date: DateTime<Utc>,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		INSERT INTO reminders
		(id, task_id, user_id, remind_at, state)
		VALUES
		($1, $2, $3, $4, 'scheduled')
		ON CONFLICT (task_id, user_id) WHERE state = 'scheduled' DO NOTHING
		",
	)
	.bind(Uuid::new_v4())
	.bind(task_id)
	.bind(user_id)
	.bind(due_date - REMIND_BEFORE)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn reschedule(
	tx: &mut sqlx::PgTransaction<'_>,
	task_id: TaskId,
	due_date: Option<DateTime<Utc>>,
) -> sqlx::Result<()> {
	let Some(due_date) = due_date else {
		return cancel_task(tx, task_id).await;
	};

	sqlx::query(
		"
		UPDATE reminders
		SET remind_at = $2
		WHERE task_id = $1 AND state = 'scheduled'
		",
	)
	.bind(task_id)
	.bind(due_date - REMIND_BEFORE)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn cancel_task(
	tx: &mut sqlx::PgTransaction<'_>,
	task_id: TaskId,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		UPDATE reminders
		SET state = 'cancelled'
		WHERE task_id = $1 AND state = 'scheduled'
		",
	)
	.bind(task_id)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn cancel_list(
	tx: &mut sqlx::PgTransaction<'_>,
	list_id: ListId,
	user_id: Option<UserId>,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		UPDATE reminders
		SET state = 'cancelled'
		WHERE state = 'scheduled'
		AND ($2::uuid IS NULL OR user_id = $2)
		AND task_id IN (
			SELECT task_id FROM notifications
			WHERE list_id = $1 AND task_id IS NOT NULL
		)
		",
	)
	.bind(list_id)
	.bind(user_id)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn send_due(pool: &PgPool) -> sqlx::Result<u64> {
	let res = sqlx::query(
		"
		WITH due AS (
			UPDATE reminders
			SET state = 'sent'
			WHERE id IN (
				SELECT id FROM reminders
				WHERE state = 'scheduled' AND remind_at <= NOW()
				FOR UPDATE SKIP LOCKED
			)
			RETURNING task_id, user_id
		)
		INSERT INTO notifications (id, user_id, task_id, kind)
		SELECT gen_random_uuid(), user_id, task_id, 'reminder'
		FROM due
		",
	)
	.execute(pool)
	.await?;

	Ok(res.rows_affected())
}
