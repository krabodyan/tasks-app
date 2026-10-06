use chrono::prelude::{DateTime, Utc};
use kernel::{InviteId, ListId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::{Invite, InviteStatus};

#[derive(Debug, Deserialize)]
pub struct InviteCreateRequest {
	pub list_id: ListId,
	pub user_id: UserId,
}

#[derive(Debug, Serialize)]
pub struct InviteCreateResponse {
	pub id: InviteId,
}

impl From<&Invite> for InviteCreateResponse {
	fn from(value: &Invite) -> Self {
		Self { id: value.id() }
	}
}

#[derive(Debug, Serialize)]
pub struct InviteResponse {
	pub id: InviteId,
	pub list_id: ListId,
	pub user_id: UserId,
	pub status: InviteStatus,
	pub created_at: DateTime<Utc>,
}

impl From<Invite> for InviteResponse {
	fn from(value: Invite) -> Self {
		Self {
			id: value.id(),
			list_id: value.list_id(),
			user_id: value.user_id(),
			status: value.status(),
			created_at: value.created_at(),
		}
	}
}
