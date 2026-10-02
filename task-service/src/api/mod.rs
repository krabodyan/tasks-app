use axum::Router;
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};

mod dto;
mod lists;
mod tasks;

use crate::persistence::pg::{PgTaskListRepository, PgTaskRepository};

#[derive(Clone)]
pub struct AppState {
	pub tasks: PgTaskRepository,
	pub lists: PgTaskListRepository,
}

pub async fn health() -> impl IntoResponse {
	"ok"
}

pub fn router(state: AppState) -> Router {
	Router::new()
		.route("/health", get(health))
		.route("/lists", post(lists::create_list))
		.route("/lists/{id}", get(lists::get_list))
		.route("/lists/{id}/tasks", get(tasks::find_by_list))
		.route("/tasks/", post(tasks::create_task))
		.route("/tasks/{id}", get(tasks::get_task))
		.route("/tasks/{id}/update", patch(tasks::update_task))
		.with_state(state)
}
