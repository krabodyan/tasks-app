use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kernel::ListId;

use super::AppState;
use crate::api::dto::list::TaskListResponse;
use crate::domain::{TaskList, TaskListRepository};

pub async fn create_list(
	State(state): State<AppState>,
	Json(list): Json<TaskList>,
) -> StatusCode {
	if let Err(e) = state.lists.insert(&list).await {
		tracing::error!(error = %e, "failed to get list");
		StatusCode::INTERNAL_SERVER_ERROR
	} else {
		StatusCode::CREATED
	}
}

pub async fn get_list(
	State(state): State<AppState>,
	Path(id): Path<ListId>,
) -> Result<Json<TaskListResponse>, StatusCode> {
	match state.lists.find_by_id(id).await {
		Ok(None) => Err(StatusCode::NOT_FOUND),

		Ok(Some(list)) => Ok(Json(TaskListResponse::from(&list))),

		Err(e) => {
			tracing::error!(error = %e, "failed to get list");
			Err(StatusCode::INTERNAL_SERVER_ERROR)
		}
	}
}
