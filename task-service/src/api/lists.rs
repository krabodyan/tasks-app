use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kernel::ListId;

use super::ListRepo;
use super::dto::list::{ListCreateRequest, TaskListResponse};
use crate::api::dto::list::ListCreateResponse;
use crate::api::error::{ApiError, Result};
use crate::domain::TaskList;

pub async fn create_list(
	State(repo): ListRepo,
	Json(list): Json<ListCreateRequest>,
) -> Result<(StatusCode, Json<ListCreateResponse>)> {
	let list: TaskList = list.into();

	repo.insert(&list).await?;

	Ok((StatusCode::CREATED, Json(ListCreateResponse::from(&list))))
}

pub async fn get_list(
	State(repo): ListRepo,
	Path(id): Path<ListId>,
) -> Result<Json<TaskListResponse>> {
	if let Some(list) = repo.find_by_id(id).await? {
		Ok(Json(TaskListResponse::from(&list)))
	} else {
		Err(ApiError::NotFound)
	}
}
