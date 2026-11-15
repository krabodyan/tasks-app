use anyhow::{Context, Result};
use infra::auth::JwtVerifier;
use infra::signal::exit_signal;
use tokio_util::sync::CancellationToken;

use crate::config::ServiceConfig;
use crate::persistence::PgCollabRepository;

mod api;
mod config;
mod domain;
mod persistence;

#[tokio::main]
async fn main() -> Result<()> {
	let ServiceConfig {
		http,
		auth,
		amqp,
		otel,
		pg,
	} = ServiceConfig::extract()?;

	let _tracing = infra::tracing::init(&otel)?;
	infra::metrics::init(&otel)?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let pg = infra::pg::connect_and_migrate(&pg).await?;

	let ct = CancellationToken::new();

	let router = {
		let state = api::AppState::new(
			JwtVerifier::new(&auth).await?,
			PgCollabRepository::new(pg.clone()),
		);
		api::router(state)
	};

	let http_task = tokio::spawn(infra::http::serve(http, router, ct.clone()));

	tokio::select! {
		() = ct.cancelled() => {},
		() = exit_signal() => ct.cancel(),
	}

	if let Err(e) = http_task.await {
		tracing::error!(error = %e, "http task error");
	}

	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	tracing::debug!("shutdown");

	Ok(())
}
