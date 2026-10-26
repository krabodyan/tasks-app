use std::time::Duration;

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
				.with_factor(1.1)
				.without_max_times()
				.with_min_delay(Duration::from_secs(5))
				.with_max_delay(Duration::from_secs(30))
		});
	Connection::connect(&config.url, props).await
}

pub async fn publisher_channel(conn: &Connection) -> lapin::Result<Channel> {
	let ch = conn.create_channel().await?;

	ch.confirm_select(ConfirmSelectOptions::default())
		.await?;

	Ok(ch)
}

fn dead_letter_args() -> FieldTable {
	let mut args = FieldTable::default();
	args.insert(
		"x-dead-letter-exchange".into(),
		AMQPValue::LongString(contracts::EXCHANGE_DLX.into()),
	);
	args
}

async fn declare_queue(
	ch: &Channel,
	queue: &str,
	args: FieldTable,
) -> lapin::Result<()> {
	ch.queue_declare(
		queue.into(),
		QueueDeclareOptions {
			durable: true,
			..Default::default()
		},
		args,
	)
	.await
	.map(|_| ())
}

async fn bind(
	ch: &Channel,
	queue: &str,
	exchange: &str,
	key: &str,
) -> lapin::Result<()> {
	ch.queue_bind(
		queue.into(),
		exchange.into(),
		key.into(),
		QueueBindOptions::default(),
		FieldTable::default(),
	)
	.await
}

async fn declare_exchange(
	ch: &Channel,
	name: &str,
	kind: ExchangeKind,
) -> lapin::Result<()> {
	ch.exchange_declare(
		name.into(),
		kind,
		ExchangeDeclareOptions {
			durable: true,
			..Default::default()
		},
		FieldTable::default(),
	)
	.await
}

async fn declare_main(ch: &Channel) -> lapin::Result<()> {
	declare_exchange(ch, contracts::EXCHANGE, ExchangeKind::Topic).await?;

	declare_queue(ch, contracts::Q_NOTIFY_EVENTS, dead_letter_args()).await?;

	for key in [contracts::BK_TASK_LIFECYCLE, contracts::BK_TASK_DATA] {
		bind(ch, contracts::Q_NOTIFY_EVENTS, contracts::EXCHANGE, key).await?;
	}

	declare_queue(ch, contracts::Q_ASSIGNMENT_REQUESTS, dead_letter_args())
		.await?;

	bind(
		ch,
		contracts::Q_ASSIGNMENT_REQUESTS,
		contracts::EXCHANGE,
		contracts::BK_TASK_ASSIGNMENT,
	)
	.await?;

	Ok(())
}

async fn declare_dead_letter(ch: &Channel) -> lapin::Result<()> {
	declare_exchange(ch, contracts::EXCHANGE_DLX, ExchangeKind::Topic).await?;

	declare_queue(ch, contracts::Q_NOTIFY_EVENTS_DLQ, FieldTable::default())
		.await?;

	for key in [contracts::BK_TASK_LIFECYCLE, contracts::BK_TASK_DATA] {
		bind(
			ch,
			contracts::Q_NOTIFY_EVENTS_DLQ,
			contracts::EXCHANGE_DLX,
			key,
		)
		.await?;
	}

	declare_queue(
		ch,
		contracts::Q_ASSIGNMENT_REQUESTS_DLQ,
		FieldTable::default(),
	)
	.await?;

	bind(
		ch,
		contracts::Q_ASSIGNMENT_REQUESTS_DLQ,
		contracts::EXCHANGE_DLX,
		contracts::BK_TASK_ASSIGNMENT,
	)
	.await?;

	Ok(())
}

pub async fn declare_topology(ch: &Channel) -> lapin::Result<()> {
	declare_main(ch).await?;
	declare_dead_letter(ch).await?;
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
