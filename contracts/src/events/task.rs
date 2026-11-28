use chrono::{DateTime, Utc};
use kernel::{ListId, TaskId, UserId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum TaskEventV1 {
	Created {
		task_id: TaskId,
		list_id: ListId,
	},
	Updated {
		task_id: TaskId,
		list_id: ListId,
		due_date: Option<DateTime<Utc>>,
	},
	Completed {
		task_id: TaskId,
		list_id: ListId,
	},
	AssignmentRequested {
		task_id: TaskId,
		list_id: ListId,
		assignee_id: UserId,
		due_date: Option<DateTime<Utc>>,
	},
	AssignmentReverted {
		task_id: TaskId,
		list_id: ListId,
	},
	ListDeleted {
		list_id: ListId,
	},
}

impl TaskEventV1 {
	#[must_use]
	pub fn is_task(&self) -> bool {
		matches!(
			self,
			Self::Created { .. } |
				Self::Updated { .. } |
				Self::Completed { .. } |
				Self::ListDeleted { .. }
		)
	}

	#[must_use]
	pub fn is_assign(&self) -> bool {
		matches!(
			self,
			Self::AssignmentRequested { .. } | Self::AssignmentReverted { .. }
		)
	}

	#[must_use]
	pub fn routing_key(&self) -> &'static str {
		match self {
			Self::Created { .. } => crate::RK_TASK_CREATED,

			Self::Updated { .. } => crate::RK_TASK_UPDATED,

			Self::Completed { .. } => crate::RK_TASK_COMPLETED,

			Self::AssignmentRequested { .. } => {
				crate::RK_TASK_ASSIGNMENT_REQUESTED
			}

			Self::AssignmentReverted { .. } => {
				crate::RK_TASK_ASSIGNMENT_REVERTED
			}

			Self::ListDeleted { .. } => crate::RK_TASK_LIST_DELETED,
		}
	}

	#[must_use]
	pub fn list_id(&self) -> ListId {
		match self {
			Self::Created { list_id, .. } |
			Self::Updated { list_id, .. } |
			Self::Completed { list_id, .. } |
			Self::AssignmentRequested { list_id, .. } |
			Self::AssignmentReverted { list_id, .. } |
			Self::ListDeleted { list_id } => *list_id,
		}
	}

	#[must_use]
	pub fn aggregate_id(&self) -> Uuid {
		match self {
			Self::Created { task_id, .. } |
			Self::Updated { task_id, .. } |
			Self::Completed { task_id, .. } |
			Self::AssignmentRequested { task_id, .. } |
			Self::AssignmentReverted { task_id, .. } => (*task_id).into(),
			Self::ListDeleted { list_id } => (*list_id).into(),
		}
	}
}
