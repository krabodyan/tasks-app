use kernel::{ListId, UserId};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TaskList {
	id: ListId,
	name: String,
	owner_id: UserId,
}

impl TaskList {
	#[must_use]
	pub fn new<T>(owner_id: UserId, name: T) -> Self
	where
		T: Into<String>,
	{
		Self {
			id: ListId::new(),
			name: name.into(),
			owner_id,
		}
	}

	#[must_use]
	pub fn id(&self) -> ListId {
		self.id
	}

	#[must_use]
	pub fn name(&self) -> &str {
		&self.name
	}

	#[must_use]
	pub fn owner_id(&self) -> UserId {
		self.owner_id
	}
}
