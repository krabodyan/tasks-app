use kernel::TaskId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum TaskEventV1 {
	Created { task_id: TaskId },
	Completed { task_id: TaskId },
	Updated { task_id: TaskId },
}

impl TaskEventV1 {
	#[must_use]
	pub fn routing_key(&self) -> &'static str {
		match self {
			Self::Created { .. } => crate::RK_TASK_CREATED,
			Self::Completed { .. } => crate::RK_TASK_COMPLETED,
			Self::Updated { .. } => crate::RK_TASK_UPDATED,
		}
	}

	#[must_use]
	pub fn task_id(&self) -> TaskId {
		match self {
			Self::Created { task_id } |
			Self::Completed { task_id } |
			Self::Updated { task_id } => *task_id,
		}
	}
}
