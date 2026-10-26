use std::time::Duration;

use anyhow::Result;
use lapin::Channel;
use sqlx::PgPool;
use tokio_util::sync::CancellationToken;

use crate::amqp;

type OutboxRecord = (uuid::Uuid, String, serde_json::Value);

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
