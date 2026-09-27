use anyhow::{Context, Result};
use axum::Router;
use axum::response::IntoResponse;
use axum::routing::get;

use crate::config::ServiceConfig;

mod api;
mod config;
mod domain;

async fn health_path() -> impl IntoResponse {
	"hello world"
}

#[tokio::main]
async fn main() -> Result<()> {
	infra::tracing::init();

	let app = Router::new().route("/health", get(health_path));

	let ServiceConfig { http, amqp, pg } = ServiceConfig::extract()?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let pg = infra::pg::connect(&pg)
		.await
		.context("postgres connection failed")?;

	infra::listener::serve(http, app).await?;

	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	Ok(())
}
