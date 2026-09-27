use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::config::PgConfig;

pub async fn connect(config: &PgConfig) -> sqlx::Result<sqlx::PgPool> {
	PgPoolOptions::new()
		.acquire_timeout(Duration::from_secs(5))
		.connect(config.addr())
		.await
}

pub async fn close(pg: &PgPool) {
	tracing::debug!("shutting down pgpool...");

	pg.close().await;

	tracing::debug!("pgpool closed: {}", pg.is_closed());
}
