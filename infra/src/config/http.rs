use std::net::{Ipv4Addr, SocketAddrV4};

use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct HttpConfig {
	pub host: Ipv4Addr,
	pub port: u16,
}

impl HttpConfig {
	#[must_use]
	pub fn addr(&self) -> SocketAddrV4 {
		SocketAddrV4::new(self.host, self.port)
	}
}

impl Default for HttpConfig {
	fn default() -> Self {
		Self {
			host: Ipv4Addr::UNSPECIFIED,
			port: 8080,
		}
	}
}

impl figment::Provider for HttpConfig {
	fn metadata(&self) -> figment::Metadata {
		Metadata::named("http config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("http", self).data()
	}
}
