use chrono::prelude::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::{Deserialize, Serialize};

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
pub enum TaskStatus {
	Todo,
	InProgress,
	Done,
}

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
pub enum AssignmentState {
	None,
	Pending,
	Confirmed,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Task {
	id: TaskId,
	list_id: ListId,

	title: String,
	description: Option<String>,

	status: TaskStatus,
	due_date: Option<DateTime<Utc>>,

	assignee: Option<UserId>,
	assignment_state: AssignmentState,
}

impl Task {
	#[must_use]
	pub fn id(&self) -> TaskId {
		self.id
	}

	#[must_use]
	pub fn list_id(&self) -> ListId {
		self.list_id
	}

	#[must_use]
	pub fn title(&self) -> &str {
		&self.title
	}

	#[must_use]
	pub fn description(&self) -> Option<&str> {
		self.description.as_deref()
	}

	#[must_use]
	pub fn status(&self) -> TaskStatus {
		self.status
	}

	#[must_use]
	pub fn due_date(&self) -> Option<DateTime<Utc>> {
		self.due_date
	}

	#[must_use]
	pub fn assignee(&self) -> Option<UserId> {
		self.assignee
	}

	#[must_use]
	pub fn assignment_state(&self) -> AssignmentState {
		self.assignment_state
	}
}
