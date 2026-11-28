use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kernel::{ListId, UserId};

use super::Collab;
use super::error::{ApiError, Result};
use crate::api::dto::internal::{RegisterListRequest, UserListResponse};
use crate::domain::Membership;

pub async fn check_member(
	State(collab): Collab,
	Path((list_id, user_id)): Path<(ListId, UserId)>,
) -> Result<StatusCode> {
	let member = collab.is_member(list_id, user_id).await?;

	tracing::info!(%list_id, %user_id, member, "membership check");

	if member {
		Ok(StatusCode::OK)
	} else {
		Err(ApiError::NotFound)
	}
}

pub async fn register_list(
	State(collab): Collab,
	Json(req): Json<RegisterListRequest>,
) -> Result<StatusCode> {
	let membership = Membership::owner(req.list_id, req.owner_id);

	collab.add_member(&membership).await?;

	tracing::info!(list_id = %req.list_id, owner_id = %req.owner_id, "list registered");

	Ok(StatusCode::CREATED)
}

pub async fn user_lists(
	State(collab): Collab,
	Path(user_id): Path<UserId>,
) -> Result<Json<Vec<UserListResponse>>> {
	Ok(Json(
		collab
			.user_lists(user_id)
			.await?
			.into_iter()
			.map(UserListResponse::from)
			.collect(),
	))
}
