use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use contracts::events::TaskEventV1;
use infra::auth::Auth;
use kernel::{ListId, TaskId};

use super::dto::task::{
	TaskCreateRequest, TaskCreateResponse, TaskResponse, TaskUpdateRequest,
};
use crate::api::AppState;
use crate::api::error::{ApiError, Result};
use crate::domain::Task;

pub async fn create_task(
	Auth(user_id): Auth,
	State(state): State<AppState>,
	Json(req): Json<TaskCreateRequest>,
) -> Result<(StatusCode, Json<TaskCreateResponse>)> {
	let task: Task = req.into();

	state.ensure_access(task.list_id(), user_id).await?;

	state.tasks.insert(&task).await?;

	let event = TaskEventV1::Created { task_id: task.id() };
	state.events.publish(event).await?;

	Ok((StatusCode::CREATED, Json(TaskCreateResponse::from(&task))))
}

pub async fn update_task(
	Auth(user_id): Auth,
	State(state): State<AppState>,
	Path(task_id): Path<TaskId>,
	Json(req): Json<TaskUpdateRequest>,
) -> Result<StatusCode> {
	let Some(mut task) = state.tasks.find_by_id(task_id).await? else {
		return Err(ApiError::NotFound);
	};

	state.ensure_access(task.list_id(), user_id).await?;

	if let Some(title) = req.title {
		task.set_title(title);
	}

	if let Some(description) = req.description {
		task.set_description(description);
	}

	if let Some(due_date) = req.due_date {
		task.set_due_date(due_date);
	}

	state.tasks.update(&task).await?;

	let event = TaskEventV1::Updated { task_id: task.id() };
	state.events.publish(event).await?;

	Ok(StatusCode::OK)
}

pub async fn get_task(
	Auth(user_id): Auth,
	State(state): State<AppState>,
	Path(task_id): Path<TaskId>,
) -> Result<Json<TaskResponse>> {
	let task = state
		.tasks
		.find_by_id(task_id)
		.await?
		.ok_or(ApiError::NotFound)?;

	state.ensure_access(task.list_id(), user_id).await?;

	Ok(Json(TaskResponse::from(&task)))
}

pub async fn find_by_list(
	Auth(user_id): Auth,
	State(state): State<AppState>,
	Path(list_id): Path<ListId>,
) -> Result<Json<Vec<TaskResponse>>> {
	state.ensure_access(list_id, user_id).await?;
	Ok(Json(
		state
			.tasks
			.find_by_list(list_id)
			.await?
			.iter()
			.map(TaskResponse::from)
			.collect(),
	))
}
