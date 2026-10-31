use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use infra::auth::Auth;
use kernel::{ListId, TaskId};

use super::dto::task::{
	TaskCreateRequest, TaskCreateResponse, TaskResponse, TaskUpdateRequest,
};
use crate::api::dto::task::TaskAssignRequest;
use crate::api::error::Result;
use crate::service::TaskService;

pub async fn create_task(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Json(req): Json<TaskCreateRequest>,
) -> Result<(StatusCode, Json<TaskCreateResponse>)> {
	let mut task = req.into();

	tasks.create(user_id, &mut task).await?;

	Ok((StatusCode::CREATED, Json(TaskCreateResponse::from(&task))))
}

pub async fn update_task(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Path(task_id): Path<TaskId>,
	Json(req): Json<TaskUpdateRequest>,
) -> Result<StatusCode> {
	let patch = req.into();

	tasks.update(user_id, task_id, patch).await?;

	Ok(StatusCode::OK)
}

pub async fn delete_task(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Path(task_id): Path<TaskId>,
) -> Result<StatusCode> {
	tasks.delete(user_id, task_id).await?;
	Ok(StatusCode::OK)
}

pub async fn get_task(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Path(task_id): Path<TaskId>,
) -> Result<Json<TaskResponse>> {
	let task = tasks.get(user_id, task_id).await?;
	Ok(Json(TaskResponse::from(&task)))
}

pub async fn find_by_list(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Path(list_id): Path<ListId>,
) -> Result<Json<Vec<TaskResponse>>> {
	Ok(Json(
		tasks
			.find_by_list(user_id, list_id)
			.await?
			.iter()
			.map(TaskResponse::from)
			.collect(),
	))
}

pub async fn assign_task(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Path(task_id): Path<TaskId>,
	Json(req): Json<TaskAssignRequest>,
) -> Result<StatusCode> {
	tasks.assign(user_id, task_id, req.assignee_id).await?;
	Ok(StatusCode::OK)
}

pub async fn unassign_task(
	Auth(user_id): Auth,
	State(tasks): State<TaskService>,
	Path(task_id): Path<TaskId>,
) -> Result<StatusCode> {
	tasks.unassign(user_id, task_id).await?;
	Ok(StatusCode::OK)
}
