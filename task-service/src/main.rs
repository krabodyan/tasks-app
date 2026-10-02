use anyhow::{Context, Result};

use crate::config::ServiceConfig;
use crate::persistence::pg::{PgTaskListRepository, PgTaskRepository};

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
		.context("postgres connection failed")?;

	let app = {
		let state = api::AppState {
			tasks: PgTaskRepository::new(pg.clone()),
			lists: PgTaskListRepository::new(pg.clone()),
		};
		api::router(state)
	};

	infra::http::serve(http, app).await?;

	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	Ok(())
}
