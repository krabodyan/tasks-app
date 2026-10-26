use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::domain::DomainError;

pub type Result<T> = std::result::Result<T, ApiError>;

pub enum ApiError {
	NotFound,
	Conflict,
	Forbidden,
	Upstream(DomainError),
	Internal(DomainError),
}

impl From<DomainError> for ApiError {
	fn from(err: DomainError) -> Self {
		match err {
			DomainError::NotFound => Self::NotFound,
			DomainError::Forbidden => Self::Forbidden,
			DomainError::AlreadyExists => Self::Conflict,

			other @ DomainError::Upstream(_) => Self::Upstream(other),

			other @ (DomainError::Database(_) |
			DomainError::Publish(_) |
			DomainError::Json(_)) => Self::Internal(other),
		}
	}
}

impl IntoResponse for ApiError {
	fn into_response(self) -> Response {
		let code = match self {
			Self::NotFound => StatusCode::NOT_FOUND,
			Self::Conflict => StatusCode::CONFLICT,
			Self::Forbidden => StatusCode::FORBIDDEN,

			Self::Upstream(err) => {
				tracing::error!(error = ?err, "upstream error");
				StatusCode::SERVICE_UNAVAILABLE
			}

			Self::Internal(err) => {
				tracing::error!(error = ?err, "internal error");
				StatusCode::INTERNAL_SERVER_ERROR
			}
		};
		code.into_response()
	}
}
