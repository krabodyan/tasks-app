use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TaskEventV1 {
	Created {
		task_id: Uuid,
		list_id: Uuid,
		title: String,
	},

	Assigned {
		task_id: Uuid,
		assignee_id: Uuid,
	},

	Completed {
		task_id: Uuid,
		by: Uuid,
	},

	Reopened {
		task_id: Uuid,
	},
}
