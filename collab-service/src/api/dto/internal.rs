use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::{MemberRole, Membership};

#[derive(Debug, Deserialize)]
pub struct RegisterListRequest {
	pub list_id: ListId,
	pub owner_id: UserId,
}

#[derive(Debug, Serialize)]
pub struct UserListResponse {
	pub list_id: ListId,
	pub role: MemberRole,
}

impl From<Membership> for UserListResponse {
	fn from(value: Membership) -> Self {
		Self {
			list_id: value.list_id(),
			role: value.role(),
		}
	}
}
