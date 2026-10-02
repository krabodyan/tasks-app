use chrono::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::Serialize;

use crate::domain::{AssignmentState, Task, TaskStatus};

#[derive(Debug, Serialize)]
pub struct TaskResponse {
	pub id: TaskId,
	pub list_id: ListId,
	pub title: String,
	pub description: Option<String>,
	pub status: TaskStatus,
	pub due_date: Option<DateTime<Utc>>,
	pub assignee: Option<UserId>,
	pub assignment_state: AssignmentState,
}

impl From<&Task> for TaskResponse {
	fn from(t: &Task) -> Self {
		Self {
			id: t.id(),
			list_id: t.list_id(),
			title: t.title().to_owned(),
			description: t.description().map(str::to_owned),
			status: t.status(),
			due_date: t.due_date(),
			assignee: t.assignee(),
			assignment_state: t.assignment_state(),
		}
	}
}
