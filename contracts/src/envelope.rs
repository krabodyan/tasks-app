use chrono::{DateTime, Utc};
use serde::de::DeserializeOwned;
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

impl<T> Envelope<T> {
	#[must_use]
	pub fn new(task_id: Uuid, payload: T) -> Self {
		Self {
			event_id: Uuid::new_v4(),
			occurred_at: Utc::now(),
			aggregate_id: task_id,
			traceparent: None,
			payload,
		}
	}

	#[must_use]
	pub fn with_traceparent(mut self, traceparent: String) -> Self {
		self.traceparent = Some(traceparent);
		self
	}
}

impl<T> Envelope<T>
where
	T: Serialize,
{
	#[must_use]
	pub fn serialize(&self) -> Vec<u8> {
		serde_json::to_vec(self).expect("serialize failed")
	}
}

impl<T> Envelope<T>
where
	T: DeserializeOwned,
{
	pub fn deserialize(data: &[u8]) -> serde_json::Result<Self> {
		serde_json::from_slice(data)
	}
}
