use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<T> {
	pub event_id: Uuid,
	pub occurred_at: DateTime<Utc>,
	pub aggregate_id: Uuid,
	pub traceparent: Option<String>,
	pub payload: T,
}
