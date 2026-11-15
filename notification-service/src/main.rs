use anyhow::{Context, Result};
use infra::signal::exit_signal;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::config::ServiceConfig;

mod config;
mod handlers;

#[tokio::main]
async fn main() -> Result<()> {
	let ServiceConfig { amqp, otel } = ServiceConfig::extract()?;

	let _tracing = infra::tracing::init(&otel)?;
	infra::metrics::init(&otel)?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let ct = CancellationToken::new();
	let mut joinset = JoinSet::new();

	let ch = amqp.create_channel().await?;
	infra::amqp::declare_topology(&ch).await?;

	joinset.spawn({
		let ct = ct.clone();
		let ch = ch.clone();

		async move {
			let handler = handlers::TaskEventHandler::default();

			let future = infra::amqp::consume(
				&ch,
				contracts::Q_NOTIFY_EVENTS,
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

		async move {
			let handler = handlers::AssignEventHandler::default();

			let future = infra::amqp::consume(
				&ch,
				contracts::Q_ASSIGNMENT_REQUESTS,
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

	tracing::info!("up");

	tokio::select! {
		() = ct.cancelled() => {}
		() = exit_signal() => ct.cancel(),
	}

	joinset.join_all().await;

	infra::amqp::channel_close(&ch).await;
	infra::amqp::close(&amqp).await;

	tracing::debug!("shutdown");

	Ok(())
}
