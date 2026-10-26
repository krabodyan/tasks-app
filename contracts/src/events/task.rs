use kernel::TaskId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum TaskEventV1 {
	Created { task_id: TaskId },
	Updated { task_id: TaskId },
	Completed { task_id: TaskId },
	AssignmentRequested { task_id: TaskId },
	AssignmentReverted { task_id: TaskId },
}

impl TaskEventV1 {
	#[must_use]
	pub fn is_task(&self) -> bool {
		matches!(
			self,
			Self::Created { .. } |
				Self::Updated { .. } |
				Self::Completed { .. }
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
		}
	}

	#[must_use]
	pub fn task_id(&self) -> TaskId {
		match self {
			Self::Created { task_id } |
			Self::Updated { task_id } |
			Self::Completed { task_id } |
			Self::AssignmentRequested { task_id } |
			Self::AssignmentReverted { task_id } => *task_id,
		}
	}
}
