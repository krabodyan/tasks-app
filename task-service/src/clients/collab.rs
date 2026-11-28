use std::time::Duration;

use async_trait::async_trait;
use infra::config::UpstreamConfig;
use kernel::{ListId, UserId};
use reqwest::StatusCode;

use crate::clients::dto::collab::{RegisterListRequest, UserListResponse};
use crate::domain::{ListRole, Memberships, Result};

fn trace_headers() -> reqwest::header::HeaderMap {
	let mut headers = reqwest::header::HeaderMap::new();
	infra::tracing::inject(&mut headers);
	headers
}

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
	#[tracing::instrument(name = "collab.is_member", skip_all, fields(%user_id, %list_id))]
	async fn is_member(
		&self,
		user_id: UserId,
		list_id: ListId,
	) -> Result<bool> {
		let url =
			format!("{}/internal/members/{list_id}/{user_id}", self.base_url);

		let resp = self
			.client
			.get(url)
			.headers(trace_headers())
			.send()
			.await?;

		tracing::debug!(status = %resp.status(), "collab responded");

		if resp.status() == StatusCode::NOT_FOUND {
			return Ok(false);
		}

		resp.error_for_status()?;

		Ok(true)
	}

	#[tracing::instrument(name = "collab.register_list", skip_all, fields(%owner_id, %list_id))]
	async fn register_list(
		&self,
		owner_id: UserId,
		list_id: ListId,
	) -> Result<()> {
		let url = format!("{}/internal/lists", self.base_url);

		let payload = RegisterListRequest { list_id, owner_id };

		let resp = self
			.client
			.post(url)
			.headers(trace_headers())
			.json(&payload)
			.send()
			.await?;

		resp.error_for_status()?;

		Ok(())
	}

	#[tracing::instrument(name = "collab.user_lists", skip_all, fields(%user_id))]
	async fn user_lists(
		&self,
		user_id: UserId,
	) -> Result<Vec<(ListId, ListRole)>> {
		let url = format!("{}/internal/users/{user_id}/lists", self.base_url);

		let lists: Vec<UserListResponse> = self
			.client
			.get(url)
			.headers(trace_headers())
			.send()
			.await?
			.error_for_status()?
			.json()
			.await?;

		Ok(lists
			.into_iter()
			.map(|l| (l.list_id, l.role))
			.collect())
	}
}
