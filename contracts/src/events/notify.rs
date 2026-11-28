use kernel::TaskId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum NotifyEventV1 {
	AssignmentConfirmed { task_id: TaskId },
}

impl NotifyEventV1 {
	#[must_use]
	pub fn routing_key(&self) -> &'static str {
		match self {
			Self::AssignmentConfirmed { .. } => {
				crate::RK_NOTIFY_ASSIGNMENT_CONFIRMED
			}
		}
	}

	#[must_use]
	pub fn task_id(&self) -> TaskId {
		match self {
			Self::AssignmentConfirmed { task_id } => *task_id,
		}
	}
}
