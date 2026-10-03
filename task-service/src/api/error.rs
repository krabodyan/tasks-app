use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::domain::DomainError;

pub type Result<T> = std::result::Result<T, ApiError>;

pub enum ApiError {
	NotFound,
	Internal(DomainError),
}

impl From<DomainError> for ApiError {
	fn from(err: DomainError) -> Self {
		match err {
			DomainError::NotFound => Self::NotFound,
			other @ DomainError::Database(_) => Self::Internal(other),
		}
	}
}

impl IntoResponse for ApiError {
	fn into_response(self) -> Response {
		match self {
			Self::NotFound => StatusCode::NOT_FOUND.into_response(),
			Self::Internal(err) => {
				tracing::error!(error = %err, "internal error");
				StatusCode::INTERNAL_SERVER_ERROR.into_response()
			}
		}
	}
}
