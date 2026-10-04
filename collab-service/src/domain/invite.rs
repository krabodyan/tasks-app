use chrono::prelude::{DateTime, Utc};
use kernel::{InviteId, ListId, UserId};
use serde::{Deserialize, Serialize};

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum InviteStatus {
	Pending,
	Accepted,
	Declined,
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct Invite {
	id: InviteId,
	list_id: ListId,
	user_id: UserId,
	status: InviteStatus,
	created_at: DateTime<Utc>,
}

impl Invite {
	#[must_use]
	pub fn new(list_id: ListId, user_id: UserId) -> Self {
		Self {
			id: InviteId::new(),
			list_id,
			user_id,
			status: InviteStatus::Pending,
			created_at: Utc::now(),
		}
	}

	#[must_use]
	pub fn id(&self) -> InviteId {
		self.id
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
	pub fn status(&self) -> InviteStatus {
		self.status
	}

	#[must_use]
	pub fn created_at(&self) -> DateTime<Utc> {
		self.created_at
	}
}
