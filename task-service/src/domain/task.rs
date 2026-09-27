use chrono::prelude::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
	Todo,
	InProgress,
	PendingApproval,
	Done,
	Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentState {
	None,
	Pending,
	Confirmed,
}

#[derive(Debug, Clone)]
pub struct Task {
	id: TaskId,
	list_id: ListId,

	title: String,
	description: Option<String>,

	status: TaskStatus,
	due_date: Option<DateTime<Utc>>,

	assignee: Option<UserId>,
	assignment_state: AssignmentState,
	reviewed_by: Option<UserId>,
}
