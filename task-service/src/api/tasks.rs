use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kernel::{ListId, TaskId};

use super::AppState;
use super::dto::task::TaskResponse;
use crate::domain::{Task, TaskRepository};

pub async fn create_task(
	State(state): State<AppState>,
	Json(task): Json<Task>,
) -> StatusCode {
	if let Err(e) = state.tasks.insert(&task).await {
		tracing::error!(error = %e, "failed to create task");
		StatusCode::INTERNAL_SERVER_ERROR
	} else {
		StatusCode::CREATED
	}
}

pub async fn update_task(
	State(state): State<AppState>,
	Json(task): Json<Task>,
) -> StatusCode {
	if let Err(e) = state.tasks.update(&task).await {
		tracing::error!(error = %e, "failed to update task");
		StatusCode::INTERNAL_SERVER_ERROR
	} else {
		StatusCode::OK
	}
}

pub async fn get_task(
	State(state): State<AppState>,
	Path(id): Path<TaskId>,
) -> Result<Json<TaskResponse>, StatusCode> {
	match state.tasks.find_by_id(id).await {
		Ok(None) => Err(StatusCode::NOT_FOUND),

		Ok(Some(list)) => Ok(Json(TaskResponse::from(&list))),

		Err(e) => {
			tracing::error!(error = %e, "failed to get task by id");
			Err(StatusCode::INTERNAL_SERVER_ERROR)
		}
	}
}

pub async fn find_by_list(
	State(state): State<AppState>,
	Path(id): Path<ListId>,
) -> Result<Json<Vec<TaskResponse>>, StatusCode> {
	match state.tasks.find_by_list(id).await {
		Ok(list) => Ok(Json(list.iter().map(TaskResponse::from).collect())),
		Err(e) => {
			tracing::error!(error = %e, "failed to find task by list id");
			Err(StatusCode::INTERNAL_SERVER_ERROR)
		}
	}
}
