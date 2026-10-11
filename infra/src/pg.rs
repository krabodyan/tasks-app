use std::time::Duration;

use anyhow::Context;
use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;

use crate::config::PgConfig;

pub async fn connect_and_migrate(
	config: &PgConfig,
) -> anyhow::Result<sqlx::PgPool> {
	let pg = PgPoolOptions::new()
		.max_connections(10)
		.min_connections(1)
		.acquire_timeout(Duration::from_secs(5))
		.idle_timeout(Duration::from_mins(5))
		.max_lifetime(Duration::from_mins(30))
		.test_before_acquire(true)
		.connect(&config.url)
		.await
		.context("connection failed")?;

	let path = config.migrations_dir.canonicalize().with_context(|| {
		format!("canonicalize error: {}", config.migrations_dir.display())
	})?;

	let migrator = Migrator::new(path).await?;

	migrator.run(&pg).await.context("migration failed")?;

	Ok(pg)
}

pub async fn close(pg: &PgPool) {
	tracing::debug!("shutting down pgpool...");

	pg.close().await;

	tracing::debug!("pgpool closed");
}
