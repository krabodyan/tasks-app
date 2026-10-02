use chrono::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::Serialize;

use crate::domain::{AssignmentState, Task, TaskList, TaskStatus};

#[derive(Debug, Serialize)]
pub struct TaskListResponse {
	id: ListId,
	owner: UserId,
	name: String,
}

impl From<&TaskList> for TaskListResponse {
	fn from(l: &TaskList) -> Self {
		Self {
			id: l.id(),
			owner: l.owner(),
			name: l.name().to_owned(),
		}
	}
}
