use anyhow::Result;
use axum::Router;
use axum::response::IntoResponse;
use axum::routing::get;

use crate::config::ServiceConfig;

mod config;

async fn hello_path() -> impl IntoResponse {
	"hello world"
}

#[tokio::main]
async fn main() -> Result<()> {
	infra::tracing::init();

	let app = Router::new().route("/health", get(hello_path));

	let ServiceConfig { http, amqp } = ServiceConfig::extract()?;

	let amqp = infra::amqp::connect(&amqp).await?;

	infra::listener::serve(http, app).await?;

	infra::amqp::close(&amqp).await;

	Ok(())
}
