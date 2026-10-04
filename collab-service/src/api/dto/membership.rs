use chrono::prelude::{DateTime, Utc};
use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::{MemberRole, Membership};

#[derive(Debug, Serialize)]
pub struct MembershipResponse {
	pub list_id: ListId,
	pub user_id: UserId,
	pub role: MemberRole,
	pub joined_at: DateTime<Utc>,
}

impl From<Membership> for MembershipResponse {
	fn from(value: Membership) -> Self {
		Self {
			list_id: value.list_id(),
			user_id: value.user_id(),
			role: value.role(),
			joined_at: value.joined_at(),
		}
	}
}

#[derive(Debug, Deserialize)]
pub struct MembersQuery {
	pub list_id: ListId,
}
