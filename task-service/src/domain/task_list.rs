use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskList {
	id: ListId,
	owner: UserId,
	name: String,
}
