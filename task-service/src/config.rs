use figment::providers::Env;
use figment::{Error, Figment};
use infra::config::{AmqpConfig, HttpConfig, PgConfig};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ServiceConfig {
	pub http: HttpConfig,
	pub amqp: AmqpConfig,
	pub pg: PgConfig,
}

impl ServiceConfig {
	pub fn extract() -> Result<Self, Box<Error>> {
		Figment::new()
			.merge(HttpConfig::default())
			.merge(AmqpConfig::default())
			.merge(PgConfig::default())
			.merge(Env::prefixed("TASKFLOW_").split("_"))
			.extract()
			.map_err(Box::new)
	}
}
