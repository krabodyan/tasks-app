use anyhow::ensure;
use contracts::Envelope;
use lapin::options::{
	BasicPublishOptions, ConfirmSelectOptions, ExchangeDeclareOptions,
	QueueBindOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{
	BasicProperties, Channel, Connection, ConnectionProperties, ExchangeKind,
};
use serde::Serialize;

use crate::config::AmqpConfig;

mod consumer;

pub use consumer::{MessageHandler, consume};

pub async fn connect(config: &AmqpConfig) -> lapin::Result<Connection> {
	let props = ConnectionProperties::default()
		.enable_auto_recover()
		.configure_backoff(|builder| {
			builder
				.with_jitter()
				.without_max_delay()
				.without_max_times()
		});
	Connection::connect(&config.url, props).await
}

pub async fn publisher_channel(conn: &Connection) -> lapin::Result<Channel> {
	let ch = conn.create_channel().await?;

	ch.confirm_select(ConfirmSelectOptions::default())
		.await?;

	Ok(ch)
}

async fn declare_exchange(ch: &Channel) -> lapin::Result<()> {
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

	let mut args = FieldTable::default();
	args.insert(
		"x-dead-letter-exchange".into(),
		AMQPValue::LongString(contracts::EXCHANGE_DLX.into()),
	);

	ch.queue_declare(
		contracts::Q_NOTIFY_EVENTS.into(),
		QueueDeclareOptions {
			durable: true,
			..Default::default()
		},
		args,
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

async fn declare_exchange_dlx(ch: &Channel) -> lapin::Result<()> {
	ch.exchange_declare(
		contracts::EXCHANGE_DLX.into(),
		ExchangeKind::Topic,
		ExchangeDeclareOptions {
			durable: true,
			..Default::default()
		},
		FieldTable::default(),
	)
	.await?;

	ch.queue_declare(
		contracts::Q_NOTIFY_EVENTS_DLQ.into(),
		QueueDeclareOptions {
			durable: true,
			..Default::default()
		},
		FieldTable::default(),
	)
	.await?;

	ch.queue_bind(
		contracts::Q_NOTIFY_EVENTS_DLQ.into(),
		contracts::EXCHANGE_DLX.into(),
		"#".into(),
		QueueBindOptions::default(),
		FieldTable::default(),
	)
	.await?;

	Ok(())
}

pub async fn declare_topology(ch: &Channel) -> lapin::Result<()> {
	declare_exchange(ch).await?;
	declare_exchange_dlx(ch).await?;
	Ok(())
}

pub async fn channel_close(ch: &Channel) {
	tracing::debug!("closing amqp channel...");

	if let Err(err) = ch.close(200, "shutdown".into()).await {
		tracing::error!("failed to close amqp channel: {err}");
	} else {
		tracing::debug!("amqp channel closed");
	}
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

	publish_raw(ch, rk, &payload).await?;

	Ok(())
}

pub async fn publish_raw(
	ch: &Channel,
	rk: &str,
	payload: &[u8],
) -> anyhow::Result<()> {
	let confirm = ch
		.basic_publish(
			contracts::EXCHANGE.into(),
			rk.into(),
			BasicPublishOptions::default(),
			payload,
			BasicProperties::default()
				.with_delivery_mode(2)
				.with_content_type("application/json".into()),
		)
		.await?
		.await?;

	ensure!(confirm.is_ack(), "broker did not ack the message");

	Ok(())
}
