use std::time::Duration;

use anyhow::Result;
use contracts::Envelope;
use lapin::Channel;
use serde::Serialize;
use sqlx::PgPool;
use sqlx::types::Json;
use tokio_util::sync::CancellationToken;

use crate::amqp;

type OutboxRecord = (uuid::Uuid, String, serde_json::Value);

pub async fn insert<T>(
	tx: &mut sqlx::PgTransaction<'_>,
	aggregate_id: uuid::Uuid,
	routing_key: &str,
	payload: T,
) -> sqlx::Result<()>
where
	T: Serialize,
{
	let mut env = Envelope::new(aggregate_id, payload);
	env.traceparent = crate::tracing::current_traceparent();

	sqlx::query(
		"
		INSERT INTO outbox (id, routing_key, payload)
		VALUES ($1, $2, $3)
		",
	)
	.bind(env.id())
	.bind(routing_key)
	.bind(Json(&env))
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub struct OutboxRelay {
	pool: PgPool,
	ch: Channel,
	batch: i64,
	poll: Duration,
}

impl OutboxRelay {
	#[must_use]
	pub fn new(pool: PgPool, ch: Channel) -> Self {
		Self {
			pool,
			ch,
			batch: 10,
			poll: Duration::from_secs(1),
		}
	}

	async fn tick(&self) -> Result<usize> {
		let mut tx = self.pool.begin().await?;

		let rows: Vec<OutboxRecord> = sqlx::query_as(
			"
			SELECT id, routing_key, payload FROM outbox
			WHERE published_at IS NULL
			ORDER BY created_at
			LIMIT $1
			FOR UPDATE SKIP LOCKED
			",
		)
		.bind(self.batch)
		.fetch_all(&mut *tx)
		.await?;

		let n = rows.len();

		for (id, rk, json) in rows {
			tracing::info!("{id} - {rk} - {json}");

			let payload = serde_json::to_vec(&json)?;
			amqp::publish_raw(&self.ch, &rk, &payload).await?;

			metrics::counter!("outbox_published_total").increment(1);

			sqlx::query(
				"
				UPDATE outbox
				SET published_at = NOW()
				WHERE id = $1
				",
			)
			.bind(id)
			.execute(&mut *tx)
			.await?;
		}

		tx.commit().await?;

		Ok(n)
	}

	async fn record_lag(&self) -> Result<()> {
		let (pending, lag): (i64, f64) = sqlx::query_as(
			"
			SELECT
				COUNT(*),
				COALESCE(EXTRACT(EPOCH FROM NOW() - MIN(created_at)), 0)::float8
			FROM outbox
			WHERE published_at IS NULL
			",
		)
		.fetch_one(&self.pool)
		.await?;

		metrics::gauge!("outbox_pending").set(pending as f64);
		metrics::gauge!("outbox_publish_lag_seconds").set(lag);

		Ok(())
	}

	pub async fn run(self, ct: CancellationToken) -> Result<()> {
		while !ct.is_cancelled() {
			let idle = match self.tick().await {
				Ok(0) => true,

				Ok(n) => {
					tracing::info!("relay {n} rows");
					false
				}

				Err(e) => {
					tracing::error!(error = %e, "relay error");
					true
				}
			};

			if let Err(e) = self.record_lag().await {
				tracing::error!(error = %e, "outbox lag metric error");
			}

			if idle {
				tokio::select! {
					() = ct.cancelled() => {}
					() = tokio::time::sleep(self.poll) => {}
				}
			}
		}

		Ok(())
	}
}
