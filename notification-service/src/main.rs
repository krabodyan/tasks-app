use anyhow::{Context, Result};
use infra::signal::exit_signal;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::config::ServiceConfig;

mod config;

#[tokio::main]
async fn main() -> Result<()> {
	infra::tracing::init();

	let ServiceConfig { amqp, pg: _ } = ServiceConfig::extract()?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let ct = CancellationToken::new();

	let mut joinset = JoinSet::new();

	joinset.spawn({
		let ct = ct.clone();

		let ch = infra::amqp::publisher_channel(&amqp).await?;
		infra::amqp::declare_topology(&ch).await?;

		async move {
			if let Err(e) = infra::amqp::run_consumer(&ch, ct).await {
				tracing::error!(error = %e, "consumer error");
			}
		}
	});

	tracing::info!("up");

	tokio::select! {
		() = exit_signal() => {
			ct.cancel();
		}
		() = ct.cancelled() => {}
	}

	joinset.join_all().await;

	infra::amqp::close(&amqp).await;

	tracing::debug!("shutdown");

	Ok(())
}
