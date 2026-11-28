use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::{ListRole, TaskList};

#[derive(Debug, Deserialize)]
pub struct ListCreateRequest {
	pub name: String,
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
	name: String,
	owner_id: UserId,
}

impl From<&TaskList> for TaskListResponse {
	fn from(l: &TaskList) -> Self {
		Self {
			name: l.name().into(),
			owner_id: l.owner_id(),
		}
	}
}

#[derive(Debug, Serialize)]
pub struct UserListResponse {
	id: ListId,
	name: String,
	role: ListRole,
}

impl From<(TaskList, ListRole)> for UserListResponse {
	fn from((list, role): (TaskList, ListRole)) -> Self {
		Self {
			id: list.id(),
			name: list.name().into(),
			role,
		}
	}
}
