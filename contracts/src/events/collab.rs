use kernel::{InviteId, ListId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum CollabEventV1 {
	InviteCreated {
		invite_id: InviteId,
		list_id: ListId,
		user_id: UserId,
	},
	MemberJoined {
		list_id: ListId,
		user_id: UserId,
	},
	MemberLeft {
		list_id: ListId,
		user_id: UserId,
	},
}

impl CollabEventV1 {
	#[must_use]
	pub fn routing_key(&self) -> &'static str {
		match self {
			Self::InviteCreated { .. } => crate::RK_COLLAB_INVITE_CREATED,
			Self::MemberJoined { .. } => crate::RK_COLLAB_MEMBER_JOINED,
			Self::MemberLeft { .. } => crate::RK_COLLAB_MEMBER_LEFT,
		}
	}

	#[must_use]
	pub fn list_id(&self) -> ListId {
		match self {
			Self::InviteCreated { list_id, .. } |
			Self::MemberJoined { list_id, .. } |
			Self::MemberLeft { list_id, .. } => *list_id,
		}
	}
}
