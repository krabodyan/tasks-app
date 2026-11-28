use anyhow::Result;
use contracts::Envelope;
use contracts::events::{CollabEventV1, TaskEventV1};
use infra::amqp::MessageHandler;
use serde::Deserialize;
use sqlx::PgPool;

use crate::persistence::notifications::NotificationKind;
use crate::persistence::{
	list_members, notifications, processed_events, reminders,
};

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum IncomingEvent {
	Task(TaskEventV1),
	Collab(CollabEventV1),
}

pub struct NotifyEventHandler {
	pool: PgPool,
}

impl NotifyEventHandler {
	#[must_use]
	pub fn new(pool: PgPool) -> Self {
		Self { pool }
	}
}

async fn handle_task(
	tx: &mut sqlx::PgTransaction<'_>,
	event: TaskEventV1,
) -> Result<()> {
	match event {
		TaskEventV1::Created { task_id, list_id } => {
			notifications::insert_for_members(
				tx,
				list_id,
				task_id,
				NotificationKind::TaskChanged,
			)
			.await?;
		}

		TaskEventV1::Updated {
			task_id,
			list_id,
			due_date,
		} => {
			notifications::insert_for_members(
				tx,
				list_id,
				task_id,
				NotificationKind::TaskChanged,
			)
			.await?;

			reminders::reschedule(tx, task_id, due_date).await?;
		}

		TaskEventV1::Completed { task_id, list_id } => {
			notifications::insert_for_members(
				tx,
				list_id,
				task_id,
				NotificationKind::TaskChanged,
			)
			.await?;

			reminders::cancel_task(tx, task_id).await?;
		}

		TaskEventV1::ListDeleted { list_id } => {
			reminders::cancel_list(tx, list_id, None).await?;
			list_members::delete_list(tx, list_id).await?;
		}

		_ => {}
	}

	Ok(())
}

async fn handle_collab(
	tx: &mut sqlx::PgTransaction<'_>,
	event: CollabEventV1,
) -> Result<()> {
	match event {
		CollabEventV1::InviteCreated {
			list_id, user_id, ..
		} => {
			notifications::insert(
				tx,
				user_id,
				Some(list_id),
				None,
				NotificationKind::Invite,
			)
			.await?;
		}

		CollabEventV1::MemberJoined { list_id, user_id } => {
			list_members::insert(tx, list_id, user_id).await?;
		}

		CollabEventV1::MemberLeft { list_id, user_id } => {
			list_members::delete(tx, list_id, user_id).await?;
			reminders::cancel_list(tx, list_id, Some(user_id)).await?;
		}
	}

	Ok(())
}

#[async_trait::async_trait]
impl MessageHandler for NotifyEventHandler {
	type Event = IncomingEvent;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		tracing::info!(
			"event at {} - {:?}: {}",
			env.occurred_at.time(),
			env.payload,
			env.event_id,
		);

		let mut tx = self.pool.begin().await?;

		if !processed_events::insert(&mut tx, env.event_id).await? {
			return Ok(());
		}

		match env.payload {
			IncomingEvent::Task(event) => handle_task(&mut tx, event).await?,
			IncomingEvent::Collab(event) => {
				handle_collab(&mut tx, event).await?;
			}
		}

		tx.commit().await?;

		Ok(())
	}
}
