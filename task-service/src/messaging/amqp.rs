use contracts::Envelope;
use contracts::events::TaskEventV1;

use crate::domain::{DomainError, Result, TaskEventPublisher};

#[derive(Clone)]
pub struct AmqpTaskEventPublisher {
	ch: lapin::Channel,
}

impl AmqpTaskEventPublisher {
	#[must_use]
	pub fn new(ch: lapin::Channel) -> Self {
		Self { ch }
	}
}

#[async_trait::async_trait]
impl TaskEventPublisher for AmqpTaskEventPublisher {
	async fn publish(&self, event: TaskEventV1) -> Result<()> {
		let rk = event.routing_key();

		let env = Envelope::new(event.task_id().into(), event);

		infra::amqp::publish(&self.ch, rk, &env)
			.await
			.map_err(|e| DomainError::Publish(e.to_string()))
	}
}
