use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::response::IntoResponse;
use axum::routing::{get, patch};
use infra::auth::JwtVerifier;
use sqlx::PgPool;

mod notifications;

#[derive(Clone, FromRef)]
pub struct AppState {
	auth: Arc<JwtVerifier>,
	pool: PgPool,
}

impl AppState {
	#[must_use]
	pub fn new(auth: JwtVerifier, pool: PgPool) -> Self {
		Self {
			auth: Arc::new(auth),
			pool,
		}
	}
}

pub async fn health() -> impl IntoResponse {
	"ok"
}

pub fn router(state: AppState) -> Router {
	Router::new()
		.route("/health", get(health))
		.route("/notifications", get(notifications::find_by_user))
		.route("/notifications/{id}/read", patch(notifications::mark_read))
		.with_state(state)
}
