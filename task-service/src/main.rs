use anyhow::{Context, Result};
use infra::auth::JwtVerifier;

use crate::clients::HttpCollabClient;
use crate::config::ServiceConfig;
use crate::messaging::AmqpTaskEventPublisher;
use crate::persistence::{PgTaskListRepository, PgTaskRepository};

mod api;
mod clients;
mod config;
mod domain;
mod messaging;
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
		let publish_ch = infra::amqp::publisher_channel(&amqp).await?;
		infra::amqp::declare_topology(&publish_ch).await?;

		let state = api::AppState::new(
			JwtVerifier::new().await?,
			PgTaskRepository::new(pg.clone()),
			PgTaskListRepository::new(pg.clone()),
			HttpCollabClient::new("http://127.0.0.1:5002".into()),
			AmqpTaskEventPublisher::new(publish_ch),
		);

		api::router(state)
	};

	infra::http::serve(http, router).await?;

	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	tracing::debug!("shutdown");

	Ok(())
}
