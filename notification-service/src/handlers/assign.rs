use anyhow::Result;
use contracts::Envelope;
use contracts::events::{NotifyEventV1, TaskEventV1};
use infra::amqp::MessageHandler;
use sqlx::PgPool;

use crate::persistence::notifications::NotificationKind;
use crate::persistence::{notifications, processed_events, reminders};

pub struct AssignEventHandler {
	pool: PgPool,
}

impl AssignEventHandler {
	#[must_use]
	pub fn new(pool: PgPool) -> Self {
		Self { pool }
	}
}

#[async_trait::async_trait]
impl MessageHandler for AssignEventHandler {
	type Event = TaskEventV1;

	async fn handle(&self, env: Envelope<Self::Event>) -> Result<()> {
		if !env.payload.is_assign() {
			return Ok(());
		}

		tracing::info!(
			"assign event at {} - {}: {}",
			env.occurred_at.time(),
			env.payload.routing_key(),
			env.event_id,
		);

		let mut tx = self.pool.begin().await?;

		if !processed_events::insert(&mut tx, env.event_id).await? {
			return Ok(());
		}

		match env.payload {
			TaskEventV1::AssignmentRequested {
				task_id,
				list_id,
				assignee_id,
				due_date,
			} => {
				tracing::info!("task {task_id} assign requested");

				notifications::insert(
					&mut tx,
					assignee_id,
					Some(list_id),
					Some(task_id),
					NotificationKind::Assigned,
				)
				.await?;

				if let Some(due_date) = due_date {
					reminders::schedule(
						&mut tx,
						task_id,
						assignee_id,
						due_date,
					)
					.await?;
				}

				let confirmed = NotifyEventV1::AssignmentConfirmed { task_id };

				infra::outbox::insert(
					&mut tx,
					task_id.into(),
					confirmed.routing_key(),
					confirmed,
				)
				.await?;
			}

			TaskEventV1::AssignmentReverted { task_id, .. } => {
				tracing::info!("task {task_id} assign reverted");
				reminders::cancel_task(&mut tx, task_id).await?;
			}

			_ => {}
		}

		tx.commit().await?;

		Ok(())
	}
}
