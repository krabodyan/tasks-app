use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::TaskList;

#[derive(Debug, Deserialize)]
pub struct ListCreateRequest {
	pub owner: UserId,
	pub name: String,
}

impl From<ListCreateRequest> for TaskList {
	fn from(ListCreateRequest { owner, name }: ListCreateRequest) -> Self {
		Self::new(owner, name)
	}
}

#[derive(Debug, Serialize)]
pub struct ListCreateResponse {
	id: ListId,
}

impl From<&TaskList> for ListCreateResponse {
	fn from(value: &TaskList) -> Self {
		Self { id: value.id() }
	}
}

#[derive(Debug, Serialize)]
pub struct TaskListResponse {
	id: ListId,
	name: String,
	owner_id: UserId,
}

impl From<&TaskList> for TaskListResponse {
	fn from(l: &TaskList) -> Self {
		Self {
			id: l.id(),
			name: l.name().into(),
			owner_id: l.owner_id(),
		}
	}
}
