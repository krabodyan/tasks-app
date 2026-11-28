use anyhow::{Context, Result};
use infra::auth::JwtVerifier;
use infra::outbox::OutboxRelay;
use infra::signal::exit_signal;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::config::ServiceConfig;

mod api;
mod config;
mod handlers;
mod persistence;
mod scheduler;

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
	let mut joinset = JoinSet::new();

	let ch = infra::amqp::publisher_channel(&amqp).await?;
	infra::amqp::declare_topology(&ch).await?;

	joinset.spawn({
		let ct = ct.clone();
		let ch = ch.clone();
		let handler = handlers::NotifyEventHandler::new(pg.clone());

		async move {
			let future = infra::amqp::consume_with_retry(
				&ch,
				contracts::Q_NOTIFY_EVENTS,
				Some(contracts::Q_NOTIFY_EVENTS_RETRY),
				"notification-service-task",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "task consumer error");
			}

			tracing::info!("task consumer finished");
		}
	});

	joinset.spawn({
		let ct = ct.clone();
		let ch = ch.clone();

		async move {
			let handler = handlers::TaskEventDlqHandler::default();

			let future = infra::amqp::consume(
				&ch,
				contracts::Q_NOTIFY_EVENTS_DLQ,
				"notification-service-task-dlq",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "dlq consumer error");
			}

			tracing::info!("dlq consumer finished");
		}
	});

	joinset.spawn({
		let ct = ct.clone();
		let ch = ch.clone();
		let handler = handlers::AssignEventHandler::new(pg.clone());

		async move {
			let future = infra::amqp::consume_with_retry(
				&ch,
				contracts::Q_ASSIGNMENT_REQUESTS,
				Some(contracts::Q_ASSIGNMENT_REQUESTS_RETRY),
				"notification-service-assign",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "assign consumer error");
			}

			tracing::info!("assign consumer finished");
		}
	});

	joinset.spawn({
		let ct = ct.clone();
		let relay = OutboxRelay::new(pg.clone(), ch.clone());

		async move {
			if let Err(e) = relay.run(ct).await {
				tracing::error!(error = %e, "outbox relay error");
			}

			tracing::info!("outbox relay shutdown");
		}
	});

	joinset.spawn({
		let ct = ct.clone();
		let pg = pg.clone();

		async move {
			if let Err(e) = scheduler::run(pg, ct).await {
				tracing::error!(error = %e, "scheduler error");
			}

			tracing::info!("scheduler shutdown");
		}
	});

	{
		let ct = ct.clone();

		let state =
			api::AppState::new(JwtVerifier::new(&auth).await?, pg.clone());
		let router = api::router(state);

		joinset.spawn(async move {
			let future = infra::http::serve(http, router, ct);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "http error");
			}
		});
	}

	tracing::info!("up");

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
