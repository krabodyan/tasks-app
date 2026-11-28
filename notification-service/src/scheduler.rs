use std::time::Duration;

use anyhow::Result;
use sqlx::PgPool;
use tokio_util::sync::CancellationToken;

use crate::persistence::reminders;

const POLL: Duration = Duration::from_secs(10);

pub async fn run(pool: PgPool, ct: CancellationToken) -> Result<()> {
	while !ct.is_cancelled() {
		match reminders::send_due(&pool).await {
			Ok(0) => {}
			Ok(n) => tracing::info!("sent {n} reminders"),
			Err(e) => tracing::error!(error = %e, "reminder scheduler error"),
		}

		tokio::select! {
			() = ct.cancelled() => {}
			() = tokio::time::sleep(POLL) => {}
		}
	}

	Ok(())
}
