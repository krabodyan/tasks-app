use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRef, State};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use infra::auth::JwtVerifier;

use crate::domain::CollabRepository;

mod access;
mod dto;
mod error;
mod internal;
mod invites;
mod memberships;

pub use error::Result;

pub type Collab = State<Arc<dyn CollabRepository>>;

#[derive(Clone)]
pub struct AppState {
	auth: Arc<JwtVerifier>,
	collab: Arc<dyn CollabRepository>,
}

impl FromRef<AppState> for Arc<JwtVerifier> {
	fn from_ref(input: &AppState) -> Self {
		Arc::clone(&input.auth)
	}
}

impl FromRef<AppState> for Arc<dyn CollabRepository> {
	fn from_ref(input: &AppState) -> Self {
		Arc::clone(&input.collab)
	}
}

impl AppState {
	#[must_use]
	pub fn new(auth: JwtVerifier, collab: Arc<dyn CollabRepository>) -> Self {
		Self {
			auth: Arc::new(auth),
			collab,
		}
	}
}

pub async fn health() -> impl IntoResponse {
	"ok"
}

fn internal_router() -> Router<AppState> {
	Router::new()
		.route("/lists", post(internal::register_list))
		.route("/members/{list_id}/{user_id}", get(internal::check_member))
		.route("/users/{user_id}/lists", get(internal::user_lists))
}

pub fn router(state: AppState) -> Router {
	Router::new()
		.route("/health", get(health))
		.route("/invites", post(invites::create_invite))
		.route("/invites", get(invites::pending_invites))
		.route("/invites/{id}/accept", post(invites::accept_invite))
		.route("/invites/{id}/decline", post(invites::decline_invite))
		.route("/members", get(memberships::get_members))
		.route(
			"/members/{list_id}/{user_id}",
			delete(memberships::remove_member),
		)
		.nest("/internal", internal_router())
		.with_state(state)
}
