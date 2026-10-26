use kernel::TaskId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum AssignEventV1 {
	AssignmentRequested { task_id: TaskId },
	AssignmentReverted { task_id: TaskId },
}

impl AssignEventV1 {
	#[must_use]
	pub fn routing_key(&self) -> &'static str {
		match self {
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
			Self::AssignmentRequested { task_id } |
			Self::AssignmentReverted { task_id } => *task_id,
		}
	}
}
