use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
	pub issuer: String,
	pub jwks: String,
	#[serde(default)]
	pub scope: String,
}

impl figment::Provider for AuthConfig {
	fn metadata(&self) -> Metadata {
		Metadata::named("auth config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("auth", self).data()
	}
}
