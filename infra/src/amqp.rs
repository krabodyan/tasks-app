use anyhow::Result;
use lapin::{Connection, ConnectionProperties};

use crate::config::AmqpConfig;

pub async fn connect(config: &AmqpConfig) -> Result<Connection> {
	let props = ConnectionProperties::default().enable_auto_recover();

	let conn = Connection::connect(config.addr(), props).await?;

	Ok(conn)
}

pub async fn close(conn: &Connection) {
	tracing::debug!("shutting down amqp...");

	if let Err(err) = conn.close(200, "shutdown".into()).await {
		tracing::error!("failed to close amqp: {err}");
	}

	tracing::debug!("amqp closed: {}", conn.status().closed());
}
