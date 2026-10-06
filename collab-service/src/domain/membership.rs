use chrono::prelude::{DateTime, Utc};
use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
	Owner,
	Member,
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct Membership {
	list_id: ListId,
	user_id: UserId,
	role: MemberRole,
	joined_at: DateTime<Utc>,
}

impl Membership {
	#[must_use]
	pub fn member(list_id: ListId, user_id: UserId) -> Self {
		Self {
			list_id,
			user_id,
			role: MemberRole::Member,
			joined_at: Utc::now(),
		}
	}

	#[must_use]
	pub fn owner(list_id: ListId, user_id: UserId) -> Self {
		Self {
			list_id,
			user_id,
			role: MemberRole::Owner,
			joined_at: Utc::now(),
		}
	}

	#[must_use]
	pub fn list_id(&self) -> ListId {
		self.list_id
	}

	#[must_use]
	pub fn user_id(&self) -> UserId {
		self.user_id
	}

	#[must_use]
	pub fn role(&self) -> MemberRole {
		self.role
	}

	#[must_use]
	pub fn joined_at(&self) -> DateTime<Utc> {
		self.joined_at
	}
}
