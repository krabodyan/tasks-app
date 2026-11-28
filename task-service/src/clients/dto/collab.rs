use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::ListRole;

#[derive(Debug, Serialize)]
pub struct RegisterListRequest {
	pub list_id: ListId,
	pub owner_id: UserId,
}

#[derive(Debug, Deserialize)]
pub struct UserListResponse {
	pub list_id: ListId,
	pub role: ListRole,
}
