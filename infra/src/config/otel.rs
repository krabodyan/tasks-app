use std::net::Ipv4Addr;

use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

fn default_exporter_host() -> Ipv4Addr {
	Ipv4Addr::UNSPECIFIED
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtelConfig {
	pub service: String,
	pub endpoint: String,

	#[serde(default = "default_exporter_host")]
	pub exporter_host: Ipv4Addr,
	pub exporter_port: u16,
}

impl figment::Provider for OtelConfig {
	fn metadata(&self) -> Metadata {
		Metadata::named("otel config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("otel", self).data()
	}
}
