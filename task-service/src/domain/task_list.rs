use kernel::{ListId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TaskList {
	id: ListId,
	owner: UserId,
	name: String,
}

impl TaskList {
	#[must_use]
	pub fn id(&self) -> ListId {
		self.id
	}

	#[must_use]
	pub fn owner(&self) -> UserId {
		self.owner
	}

	#[must_use]
	pub fn name(&self) -> &str {
		&self.name
	}
}
