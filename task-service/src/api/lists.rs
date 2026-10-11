use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use infra::auth::Auth;
use kernel::ListId;

use super::dto::list::{
	ListCreateRequest, ListCreateResponse, TaskListResponse,
};
use super::error::Result;
use crate::domain::TaskList;
use crate::service::TaskListService;

pub async fn create_list(
	Auth(user_id): Auth,
	State(lists): State<TaskListService>,
	Json(req): Json<ListCreateRequest>,
) -> Result<(StatusCode, Json<ListCreateResponse>)> {
	let list = TaskList::new(user_id, req.name);

	lists.create(&list).await?;

	Ok((StatusCode::CREATED, Json(ListCreateResponse::from(&list))))
}

pub async fn get_list(
	Auth(user_id): Auth,
	State(lists): State<TaskListService>,
	Path(list_id): Path<ListId>,
) -> Result<Json<TaskListResponse>> {
	let list = lists.ensure_access(list_id, user_id).await?;
	Ok(Json(TaskListResponse::from(&list)))
}
