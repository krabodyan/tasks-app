use chrono::prelude::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::{Deserialize, Serialize};

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
	Todo,
	InProgress,
	Done,
}

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AssignmentState {
	None,
	Pending,
	Confirmed,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Task {
	id: TaskId,
	list_id: ListId,

	title: String,
	description: Option<String>,

	status: TaskStatus,
	due_date: Option<DateTime<Utc>>,

	assignee_id: Option<UserId>,
	assignment_state: AssignmentState,
}

impl Task {
	#[must_use]
	pub fn new(
		list_id: ListId,
		title: String,
		description: Option<String>,
		due_date: Option<DateTime<Utc>>,
	) -> Self {
		Self {
			id: TaskId::new(),
			list_id,
			title,
			description,
			status: TaskStatus::Todo,
			due_date,
			assignee_id: None,
			assignment_state: AssignmentState::None,
		}
	}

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
	pub fn assignee_id(&self) -> Option<UserId> {
		self.assignee_id
	}

	#[must_use]
	pub fn assignment_state(&self) -> AssignmentState {
		self.assignment_state
	}

	pub fn set_title(&mut self, title: String) {
		self.title = title;
	}

	pub fn set_description(&mut self, description: Option<String>) {
		self.description = description;
	}

	pub fn set_due_date(&mut self, due_date: Option<DateTime<Utc>>) {
		self.due_date = due_date;
	}
}

#[derive(Debug)]
pub enum Change<T> {
	Keep,
	Clear,
	Set(T),
}

impl<T> From<Option<Option<T>>> for Change<T> {
	fn from(v: Option<Option<T>>) -> Self {
		match v {
			None => Change::Keep,
			Some(None) => Change::Clear,
			Some(Some(x)) => Change::Set(x),
		}
	}
}

#[derive(Debug)]
pub struct TaskPatch {
	pub title: Option<String>,
	pub status: Option<TaskStatus>,
	pub description: Change<String>,
	pub due_date: Change<DateTime<Utc>>,
}

impl Task {
	pub fn apply(&mut self, patch: TaskPatch) {
		if let Some(title) = patch.title {
			self.title = title;
		}

		if let Some(status) = patch.status {
			self.status = status;
		}

		match patch.description {
			Change::Keep => {}
			Change::Clear => self.description = None,
			Change::Set(d) => self.description = Some(d),
		}

		match patch.due_date {
			Change::Keep => {}
			Change::Clear => self.due_date = None,
			Change::Set(d) => self.due_date = Some(d),
		}
	}
}
