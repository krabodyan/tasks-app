use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kernel::{ListId, UserId};

use super::CollabRepo;
use super::error::{ApiError, Result};
use crate::api::dto::internal::RegisterListRequest;
use crate::domain::Membership;

pub async fn check_member(
	State(collab): CollabRepo,
	Path((list_id, user_id)): Path<(ListId, UserId)>,
) -> Result<StatusCode> {
	if collab.is_member(list_id, user_id).await? {
		Ok(StatusCode::OK)
	} else {
		Err(ApiError::NotFound)
	}
}

pub async fn register_list(
	State(collab): CollabRepo,
	Json(req): Json<RegisterListRequest>,
) -> Result<StatusCode> {
	let membership = Membership::owner(req.list_id, req.owner_id);

	collab.add_member(&membership).await?;

	Ok(StatusCode::CREATED)
}
