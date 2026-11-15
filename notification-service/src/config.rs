use figment::providers::Env;
use figment::{Error, Figment};
use infra::config::{AmqpConfig, OtelConfig};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ServiceConfig {
	pub amqp: AmqpConfig,
	pub otel: OtelConfig,
}

impl ServiceConfig {
	pub fn extract() -> Result<Self, Box<Error>> {
		Figment::new()
			.merge(Env::prefixed("TASKFLOW_").split("__"))
			.extract()
			.map_err(Box::new)
	}
}
