use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post};
use infra::auth::JwtVerifier;

mod dto;
mod error;
mod lists;
mod tasks;

use crate::service::{TaskListService, TaskService};

#[derive(Clone, FromRef)]
pub struct AppState {
	auth: Arc<JwtVerifier>,
	tasks: TaskService,
	lists: TaskListService,
}

impl AppState {
	#[must_use]
	pub fn new(
		auth: JwtVerifier,
		tasks: TaskService,
		lists: TaskListService,
	) -> Self {
		Self {
			auth: Arc::new(auth),
			tasks,
			lists,
		}
	}
}

pub async fn health() -> impl IntoResponse {
	"ok"
}

pub fn router(state: AppState) -> Router {
	Router::new()
		.route("/health", get(health))
		.route("/lists", post(lists::create_list))
		.route("/lists", get(lists::user_lists))
		.route("/lists/{id}", get(lists::get_list))
		.route("/lists/{id}", delete(lists::delete_list))
		.route("/lists/{id}/tasks", get(tasks::find_by_list))
		.route("/tasks", post(tasks::create_task))
		.route("/tasks/{id}", get(tasks::get_task))
		.route("/tasks/{id}", patch(tasks::update_task))
		.route("/tasks/{id}", delete(tasks::delete_task))
		.route("/tasks/{id}/assign", patch(tasks::assign_task))
		.route("/tasks/{id}/assign", delete(tasks::unassign_task))
		.with_state(state)
}
