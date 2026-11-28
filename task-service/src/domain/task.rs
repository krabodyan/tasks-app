use chrono::prelude::{DateTime, Utc};
use contracts::events::TaskEventV1;
use kernel::{ListId, TaskId, UserId};
use serde::{Deserialize, Serialize};

use super::DomainError;
use crate::domain::Result;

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
	assigned_at: Option<DateTime<Utc>>,
	assignment_state: AssignmentState,

	#[sqlx(skip)]
	events: Vec<TaskEventV1>,
}

impl Task {
	#[must_use]
	pub fn new(
		list_id: ListId,
		title: String,
		description: Option<String>,
		due_date: Option<DateTime<Utc>>,
	) -> Self {
		let id = TaskId::new();

		Self {
			id,
			list_id,

			title,
			description,

			status: TaskStatus::Todo,
			due_date,

			assignee_id: None,
			assigned_at: None,
			assignment_state: AssignmentState::None,

			events: vec![TaskEventV1::Created {
				task_id: id,
				list_id,
			}],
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
	pub fn assigned_at(&self) -> Option<DateTime<Utc>> {
		self.assigned_at
	}

	#[must_use]
	pub fn assignment_state(&self) -> AssignmentState {
		self.assignment_state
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
	pub fn assign(&mut self, user_id: UserId) -> Result<()> {
		if self.assignment_state != AssignmentState::None {
			return Err(DomainError::AlreadyExists);
		}

		self.events.push(TaskEventV1::AssignmentRequested {
			task_id: self.id(),
			list_id: self.list_id,
			assignee_id: user_id,
			due_date: self.due_date,
		});

		self.assignee_id = Some(user_id);
		self.assigned_at = Some(Utc::now());
		self.assignment_state = AssignmentState::Pending;

		Ok(())
	}

	pub fn unassign(&mut self) {
		if self.assignment_state == AssignmentState::None {
			return;
		}

		self.events.push(TaskEventV1::AssignmentReverted {
			task_id: self.id(),
			list_id: self.list_id,
		});

		self.assignee_id = None;
		self.assigned_at = None;
		self.assignment_state = AssignmentState::None;
	}

	pub fn confirm_assignment(&mut self) {
		if self.assignment_state == AssignmentState::Pending {
			self.assignment_state = AssignmentState::Confirmed;
		}
	}

	pub fn apply(&mut self, patch: TaskPatch) {
		let completed = patch.status == Some(TaskStatus::Done) &&
			self.status != TaskStatus::Done;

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

		self.events.push(TaskEventV1::Updated {
			task_id: self.id(),
			list_id: self.list_id,
			due_date: self.due_date,
		});

		if completed {
			self.events.push(TaskEventV1::Completed {
				task_id: self.id(),
				list_id: self.list_id,
			});
		}
	}

	#[must_use]
	pub fn take_events(&mut self) -> Vec<TaskEventV1> {
		std::mem::take(&mut self.events)
	}
}
