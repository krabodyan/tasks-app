use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamConfig {
	pub url: String,
}

impl figment::Provider for UpstreamConfig {
	fn metadata(&self) -> figment::Metadata {
		Metadata::named("upstream config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("upstream", self).data()
	}
}
