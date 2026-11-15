use figment::providers::Env;
use figment::{Error, Figment};
use infra::config::{
	AmqpConfig, AuthConfig, HttpConfig, OtelConfig, PgConfig, UpstreamConfig,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ServiceConfig {
	pub http: HttpConfig,
	pub auth: AuthConfig,
	pub amqp: AmqpConfig,
	pub otel: OtelConfig,
	pub pg: PgConfig,
	pub collab: UpstreamConfig,
}

impl ServiceConfig {
	pub fn extract() -> Result<Self, Box<Error>> {
		Figment::new()
			.merge(HttpConfig::default())
			.merge(Env::prefixed("TASKFLOW_").split("__"))
			.extract()
			.map_err(Box::new)
	}
}
