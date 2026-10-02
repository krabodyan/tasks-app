mod lists;
mod tasks;

pub use lists::PgTaskListRepository;
pub use tasks::PgTaskRepository;

use crate::domain::DomainError;

#[must_use]
pub fn storage(e: sqlx::Error) -> DomainError {
	DomainError::Storage(Box::new(e))
}
