use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::config::PgConfig;

pub fn connect(config: &PgConfig) -> sqlx::Result<sqlx::PgPool> {
	PgPoolOptions::new()
		.max_connections(10)
		.min_connections(1)
		.acquire_timeout(Duration::from_secs(5))
		.idle_timeout(Duration::from_mins(5))
		.max_lifetime(Duration::from_mins(30))
		.test_before_acquire(true)
		.connect_lazy(&config.url)
}

pub async fn close(pg: &PgPool) {
	tracing::debug!("shutting down pgpool...");

	pg.close().await;

	tracing::debug!("pgpool closed");
}
