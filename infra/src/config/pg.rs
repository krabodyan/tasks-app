use figment::{Error, Metadata, Profile, value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PgConfig {
	addr: String,
}

impl PgConfig {
	#[must_use]
	pub fn addr(&self) -> &str {
		self.addr.as_str()
	}
}

impl Default for PgConfig {
	fn default() -> Self {
		Self {
			addr: String::from(
				"postgres://taskflow:taskflow@127.0.0.1:5432/taskflow",
			),
		}
	}
}

impl figment::Provider for PgConfig {
	fn metadata(&self) -> figment::Metadata {
		Metadata::named("pg config")
	}

	fn data(&self) -> Result<value::Map<Profile, value::Dict>, Error> {
		figment::providers::Serialized::default("pg", self).data()
	}
}
