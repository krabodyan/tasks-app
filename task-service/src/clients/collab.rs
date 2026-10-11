use std::time::Duration;

use async_trait::async_trait;
use infra::config::UpstreamConfig;
use kernel::{ListId, UserId};
use reqwest::StatusCode;

use crate::clients::dto::collab::RegisterListRequest;
use crate::domain::{Memberships, Result};

pub struct CollabMemberships {
	base_url: String,
	client: reqwest::Client,
}

impl CollabMemberships {
	pub fn new(config: UpstreamConfig) -> Self {
		Self {
			base_url: config.url,
			client: reqwest::Client::builder()
				.timeout(Duration::from_secs(5))
				.pool_max_idle_per_host(0)
				.build()
				.expect("reqwest client"),
		}
	}
}

#[async_trait]
impl Memberships for CollabMemberships {
	async fn is_member(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<bool> {
		let url =
			format!("{}/internal/members/{list_id}/{user_id}", self.base_url);

		let resp = self.client.get(url).send().await?;

		if resp.status() == StatusCode::NOT_FOUND {
			return Ok(false);
		}

		resp.error_for_status()?;

		Ok(true)
	}

	async fn register_list(
		&self,
		owner_id: UserId,
		list_id: ListId,
	) -> Result<()> {
		let url = format!("{}/internal/lists", self.base_url);

		let payload = RegisterListRequest { list_id, owner_id };

		let resp = self.client.post(url).json(&payload).send().await?;

		resp.error_for_status()?;

		Ok(())
	}
}
