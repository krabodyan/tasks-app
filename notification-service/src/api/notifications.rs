use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use infra::auth::Auth;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::persistence::notifications::{self, Notification};

#[derive(Debug, Deserialize)]
pub struct NotificationsQuery {
	pub unread: Option<bool>,
}

pub async fn find_by_user(
	Auth(user_id): Auth,
	State(pool): State<PgPool>,
	Query(q): Query<NotificationsQuery>,
) -> Result<Json<Vec<Notification>>, StatusCode> {
	notifications::find_by_user(&pool, user_id, q.unread)
		.await
		.map(Json)
		.map_err(|err| {
			tracing::error!(error = %err, "internal error");
			StatusCode::INTERNAL_SERVER_ERROR
		})
}

pub async fn mark_read(
	Auth(user_id): Auth,
	State(pool): State<PgPool>,
	Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
	match notifications::mark_read(&pool, id, user_id).await {
		Ok(true) => Ok(StatusCode::NO_CONTENT),
		Ok(false) => Err(StatusCode::NOT_FOUND),
		Err(err) => {
			tracing::error!(error = %err, "internal error");
			Err(StatusCode::INTERNAL_SERVER_ERROR)
		}
	}
}
