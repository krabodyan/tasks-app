use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};
use infra::auth::JwtVerifier;
use kernel::{ListId, UserId};

mod dto;
mod error;
mod lists;
mod tasks;

use crate::api::error::{ApiError, Result};
use crate::domain::{
	MembershipChecker, TaskEventPublisher, TaskList, TaskListRepository,
	TaskRepository,
};

#[derive(Clone)]
pub struct AppState {
	auth: Arc<JwtVerifier>,
	tasks: Arc<dyn TaskRepository>,
	lists: Arc<dyn TaskListRepository>,
	collab: Arc<dyn MembershipChecker>,
	events: Arc<dyn TaskEventPublisher>,
}

impl AppState {
	pub async fn ensure_access(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<TaskList> {
		let list = self
			.lists
			.find_by_id(list_id)
			.await?
			.ok_or(ApiError::NotFound)?;

		if list.owner_id() == user_id ||
			self.collab.is_member(user_id, list_id).await?
		{
			Ok(list)
		} else {
			Err(ApiError::Forbidden)
		}
	}
}

impl FromRef<AppState> for Arc<JwtVerifier> {
	fn from_ref(input: &AppState) -> Self {
		Arc::clone(&input.auth)
	}
}

impl AppState {
	#[must_use]
	pub fn new(
		auth: JwtVerifier,
		tasks: impl TaskRepository + 'static,
		lists: impl TaskListRepository + 'static,
		collab: impl MembershipChecker + 'static,
		events: impl TaskEventPublisher + 'static,
	) -> Self {
		Self {
			auth: Arc::new(auth),
			tasks: Arc::new(tasks),
			lists: Arc::new(lists),
			collab: Arc::new(collab),
			events: Arc::new(events),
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
		.route("/tasks", post(tasks::create_task))
		.route("/tasks/{id}", get(tasks::get_task))
		.route("/tasks/{id}", patch(tasks::update_task))
		.with_state(state)
}
