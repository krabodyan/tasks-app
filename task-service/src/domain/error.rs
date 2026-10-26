#[derive(Debug, thiserror::Error)]
pub enum DomainError {
	#[error("not found")]
	NotFound,

	#[error("forbidden")]
	Forbidden,

	#[error("already exists")]
	AlreadyExists,

	#[error("serde error: {0}")]
	Json(#[from] serde_json::Error),

	#[error("db error: {0}")]
	Database(#[from] sqlx::Error),

	#[error("http client error: {0}")]
	Upstream(#[from] reqwest::Error),

	#[error("publish error: {0}")]
	Publish(String),
}

pub type Result<T> = std::result::Result<T, DomainError>;
