use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use infra::auth::Auth;
use kernel::ListId;

use super::AppState;
use super::dto::list::{
	ListCreateRequest, ListCreateResponse, TaskListResponse,
};
use super::error::Result;
use crate::domain::TaskList;

pub async fn create_list(
	Auth(user_id): Auth,
	State(state): State<AppState>,
	Json(req): Json<ListCreateRequest>,
) -> Result<(StatusCode, Json<ListCreateResponse>)> {
	let list = TaskList::new(user_id, req.name);

	state.collab.register_list(user_id, list.id()).await?;

	state.lists.insert(&list).await?;

	Ok((StatusCode::CREATED, Json(ListCreateResponse::from(&list))))
}

pub async fn get_list(
	Auth(user_id): Auth,
	State(state): State<AppState>,
	Path(list_id): Path<ListId>,
) -> Result<Json<TaskListResponse>> {
	let list = state.ensure_access(list_id, user_id).await?;
	Ok(Json(TaskListResponse::from(&list)))
}
