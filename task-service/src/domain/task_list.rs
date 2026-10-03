use kernel::{ListId, UserId};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TaskList {
	id: ListId,
	owner: UserId,
	name: String,
}

impl TaskList {
	#[must_use]
	pub fn new<T>(owner: UserId, name: T) -> Self
	where
		T: Into<String>,
	{
		Self {
			id: ListId::new(),
			owner,
			name: name.into(),
		}
	}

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
