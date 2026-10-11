use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmqpConfig {
	pub url: String,
}

impl figment::Provider for AmqpConfig {
	fn metadata(&self) -> figment::Metadata {
		Metadata::named("amqp config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("amqp", self).data()
	}
}
