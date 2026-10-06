use kernel::{ListId, UserId};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct RegisterListRequest {
	pub list_id: ListId,
	pub owner_id: UserId,
}
