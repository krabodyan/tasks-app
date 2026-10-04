use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRef, State};
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};

mod dto;
mod error;
mod lists;
mod tasks;

use crate::domain::{TaskListRepository, TaskRepository};

pub type ListRepo = State<Arc<dyn TaskListRepository>>;
pub type TaskRepo = State<Arc<dyn TaskRepository>>;

#[derive(Clone)]
pub struct AppState {
	tasks: Arc<dyn TaskRepository>,
	lists: Arc<dyn TaskListRepository>,
}

impl FromRef<AppState> for Arc<dyn TaskRepository> {
	fn from_ref(input: &AppState) -> Self {
		Arc::clone(&input.tasks)
	}
}

impl FromRef<AppState> for Arc<dyn TaskListRepository> {
	fn from_ref(input: &AppState) -> Self {
		Arc::clone(&input.lists)
	}
}

impl AppState {
	#[must_use]
	pub fn new(
		tasks: impl TaskRepository + 'static,
		lists: impl TaskListRepository + 'static,
	) -> Self {
		Self {
			tasks: Arc::new(tasks),
			lists: Arc::new(lists),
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
		.route("/lists/{id}", get(lists::get_list))
		.route("/lists/{id}/tasks", get(tasks::find_by_list))
		.route("/tasks/", post(tasks::create_task))
		.route("/tasks/{id}", get(tasks::get_task))
		.route("/tasks/{id}/update", patch(tasks::update_task))
		.with_state(state)
}
