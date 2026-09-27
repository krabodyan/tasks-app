use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmqpConfig {
	addr: String,
}

impl AmqpConfig {
	#[must_use]
	pub fn addr(&self) -> &str {
		self.addr.as_str()
	}
}

impl Default for AmqpConfig {
	fn default() -> Self {
		Self {
			addr: String::from("amqp://taskflow:taskflow@127.0.0.1:5672/%2f"),
		}
	}
}

impl figment::Provider for AmqpConfig {
	fn metadata(&self) -> figment::Metadata {
		Metadata::named("amqp config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("amqp", self).data()
	}
}
