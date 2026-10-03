use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kernel::{ListId, TaskId};

use super::TaskRepo;
use super::dto::task::{
	TaskCreateRequest, TaskCreateResponse, TaskResponse, TaskUpdateRequest,
};
use crate::api::error::{ApiError, Result};
use crate::domain::Task;

pub async fn create_task(
	State(repo): TaskRepo,
	Json(task): Json<TaskCreateRequest>,
) -> Result<(StatusCode, Json<TaskCreateResponse>)> {
	let task: Task = task.into();

	repo.insert(&task).await?;

	Ok((StatusCode::CREATED, Json(TaskCreateResponse::from(&task))))
}

pub async fn update_task(
	State(repo): TaskRepo,
	Path(id): Path<TaskId>,
	Json(req): Json<TaskUpdateRequest>,
) -> Result<StatusCode> {
	let Some(mut task) = repo.find_by_id(id).await? else {
		return Err(ApiError::NotFound);
	};

	if let Some(title) = req.title {
		task.set_title(title);
	}

	if let Some(description) = req.description {
		task.set_description(description);
	}

	if let Some(due_date) = req.due_date {
		task.set_due_date(due_date);
	}

	repo.update(&task).await?;

	Ok(StatusCode::OK)
}

pub async fn get_task(
	State(repo): TaskRepo,
	Path(id): Path<TaskId>,
) -> Result<Json<TaskResponse>> {
	if let Some(task) = repo.find_by_id(id).await? {
		Ok(Json(TaskResponse::from(&task)))
	} else {
		Err(ApiError::NotFound)
	}
}

pub async fn find_by_list(
	State(repo): TaskRepo,
	Path(id): Path<ListId>,
) -> Result<Json<Vec<TaskResponse>>> {
	Ok(Json(
		repo.find_by_list(id)
			.await?
			.iter()
			.map(TaskResponse::from)
			.collect(),
	))
}
