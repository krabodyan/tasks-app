use chrono::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::{Deserialize, Serialize};

use crate::domain::{AssignmentState, Task, TaskPatch, TaskStatus};

#[derive(Debug, Deserialize)]
pub struct TaskCreateRequest {
	pub list_id: ListId,
	pub title: String,
	pub description: Option<String>,
	pub due_date: Option<DateTime<Utc>>,
}

impl From<TaskCreateRequest> for Task {
	fn from(r: TaskCreateRequest) -> Self {
		Self::new(r.list_id, r.title, r.description, r.due_date)
	}
}

#[derive(Debug, Serialize)]
pub struct TaskCreateResponse {
	id: TaskId,
}

impl From<&Task> for TaskCreateResponse {
	fn from(value: &Task) -> Self {
		Self { id: value.id() }
	}
}

#[derive(Debug, Deserialize)]
pub struct TaskUpdateRequest {
	pub title: Option<String>,
	pub status: Option<TaskStatus>,

	#[serde(default, with = "::serde_with::rust::double_option")]
	#[allow(clippy::option_option)]
	pub description: Option<Option<String>>,

	#[serde(default, with = "::serde_with::rust::double_option")]
	#[allow(clippy::option_option)]
	pub due_date: Option<Option<DateTime<Utc>>>,
}

impl From<TaskUpdateRequest> for TaskPatch {
	fn from(r: TaskUpdateRequest) -> Self {
		Self {
			title: r.title,
			status: r.status,
			description: r.description.into(),
			due_date: r.due_date.into(),
		}
	}
}

#[derive(Debug, Serialize)]
pub struct TaskResponse {
	pub id: TaskId,
	pub list_id: ListId,
	pub title: String,
	pub description: Option<String>,
	pub status: TaskStatus,
	pub due_date: Option<DateTime<Utc>>,
	pub assignee_id: Option<UserId>,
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
			assignee_id: t.assignee_id(),
			assignment_state: t.assignment_state(),
		}
	}
}

#[derive(Debug, Deserialize)]
pub struct TaskAssignRequest {
	pub assignee_id: UserId,
}
