use kernel::{ListId, UserId};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct RegisterListRequest {
	pub list_id: ListId,
	pub owner_id: UserId,
}
