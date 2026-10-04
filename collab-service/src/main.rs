use anyhow::{Context, Result};
use infra::auth::JwtVerifier;

use crate::config::ServiceConfig;
use crate::persistence::PgCollabRepository;

mod api;
mod config;
mod domain;
mod persistence;

#[tokio::main]
async fn main() -> Result<()> {
	infra::tracing::init();

	let ServiceConfig { http, amqp, pg } = ServiceConfig::extract()?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let pg = infra::pg::connect(&pg)
		.await
		.context("pg connection failed")?;

	sqlx::migrate!("./migrations/")
		.run(&pg)
		.await
		.context("pg migrate failed")?;

	let router = {
		let state = api::AppState::new(
			JwtVerifier::new("http://auth.taskflow.local/realms/taskflow").await?,
			PgCollabRepository::new(pg.clone()),
		);
		api::router(state)
	};

	infra::http::serve(http, router).await?;

	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	tracing::debug!("shutdown");

	Ok(())
}
