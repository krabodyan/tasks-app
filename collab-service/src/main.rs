use std::sync::Arc;

use anyhow::{Context, Result};
use infra::auth::JwtVerifier;
use infra::outbox::OutboxRelay;
use infra::signal::exit_signal;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::config::ServiceConfig;
use crate::domain::CollabRepository;
use crate::handlers::TaskEventHandler;
use crate::persistence::PgCollabRepository;

mod api;
mod config;
mod domain;
mod handlers;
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

	let ch = infra::amqp::publisher_channel(&amqp).await?;
	infra::amqp::declare_topology(&ch).await?;

	let ct = CancellationToken::new();
	let mut joinset = JoinSet::new();

	let collab: Arc<dyn CollabRepository> =
		Arc::new(PgCollabRepository::new(pg.clone()));

	{
		let ct = ct.clone();
		let ch = ch.clone();

		let handler = TaskEventHandler::new(collab.clone());

		joinset.spawn(async move {
			let future = infra::amqp::consume(
				&ch,
				contracts::Q_COLLAB_TASK_EVENTS,
				"collab-service-task",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "task events error");
			}

			tracing::info!("task events shutdown");
		});
	}

	{
		let ct = ct.clone();
		let ch = ch.clone();

		let relay = OutboxRelay::new(pg.clone(), ch);

		joinset.spawn(async move {
			let future = relay.run(ct);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "outbox relay error");
			}

			tracing::info!("outbox relay shutdown");
		});
	}

	{
		let ct = ct.clone();

		let state = api::AppState::new(JwtVerifier::new(&auth).await?, collab);
		let router = api::router(state);

		joinset.spawn(async move {
			let future = infra::http::serve(http, router, ct);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "http error");
			}
		});
	}

	tokio::select! {
		() = ct.cancelled() => {}
		() = exit_signal() => ct.cancel(),
	}

	joinset.join_all().await;

	infra::amqp::channel_close(&ch).await;
	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	tracing::debug!("shutdown");

	Ok(())
}
