use anyhow::ensure;
use contracts::Envelope;
use lapin::options::{
	BasicPublishOptions, ConfirmSelectOptions, ExchangeDeclareOptions,
	QueueBindOptions, QueueDeclareOptions,
};
use lapin::types::FieldTable;
use lapin::{
	BasicProperties, Channel, Connection, ConnectionProperties, ExchangeKind,
};
use serde::Serialize;

use crate::config::AmqpConfig;

mod consumer;
mod producer;

pub use consumer::run_consumer;
pub use producer::run_producer;

pub async fn connect(config: &AmqpConfig) -> lapin::Result<Connection> {
	let props = ConnectionProperties::default()
		.enable_auto_recover()
		.configure_backoff(|builder| builder.with_max_times(3));
	Connection::connect(&config.url, props).await
}

pub async fn publisher_channel(conn: &Connection) -> lapin::Result<Channel> {
	let ch = conn.create_channel().await?;

	ch.confirm_select(ConfirmSelectOptions::default())
		.await?;

	Ok(ch)
}

pub async fn declare_topology(ch: &Channel) -> lapin::Result<()> {
	ch.exchange_declare(
		contracts::EXCHANGE.into(),
		ExchangeKind::Topic,
		ExchangeDeclareOptions {
			durable: true,
			..Default::default()
		},
		FieldTable::default(),
	)
	.await?;

	ch.queue_declare(
		contracts::Q_NOTIFY_EVENTS.into(),
		QueueDeclareOptions {
			durable: true,
			..Default::default()
		},
		FieldTable::default(),
	)
	.await?;

	for rk in [contracts::BK_TASK_LIFECYCLE, contracts::BK_TASK_DATA] {
		ch.queue_bind(
			contracts::Q_NOTIFY_EVENTS.into(),
			contracts::EXCHANGE.into(),
			rk.into(),
			QueueBindOptions::default(),
			FieldTable::default(),
		)
		.await?;
	}

	Ok(())
}

pub async fn close(conn: &Connection) {
	tracing::debug!("shutting down amqp...");

	if let Err(err) = conn.close(200, "shutdown".into()).await {
		tracing::error!("failed to close amqp: {err}");
	} else {
		tracing::debug!("amqp closed");
	}
}

pub async fn publish<T: Serialize>(
	ch: &Channel,
	rk: &str,
	env: &Envelope<T>,
) -> anyhow::Result<()> {
	let payload = serde_json::to_vec(env)?;

	let confirm = ch
		.basic_publish(
			contracts::EXCHANGE.into(),
			rk.into(),
			BasicPublishOptions::default(),
			&payload,
			BasicProperties::default()
				.with_delivery_mode(2)
				.with_content_type("application/json".into()),
		)
		.await?
		.await?;

	ensure!(confirm.is_ack(), "broker did not ack the message");

	Ok(())
}
