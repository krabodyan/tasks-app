use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use infra::auth::Auth;
use kernel::{ListId, UserId};

use super::access::ensure_owner;
use super::dto::membership::{MembersQuery, MembershipResponse};
use super::error::ApiError;
use super::{Collab, Result};

pub async fn get_members(
	Auth(user_id): Auth,
	State(collab): Collab,
	Query(q): Query<MembersQuery>,
) -> Result<Json<Vec<MembershipResponse>>> {
	ensure_owner(collab.as_ref(), q.list_id, user_id).await?;
	Ok(Json(
		collab
			.members(q.list_id)
			.await?
			.into_iter()
			.map(MembershipResponse::from)
			.collect(),
	))
}

pub async fn remove_member(
	Auth(user_id): Auth,
	State(collab): Collab,
	Path((list_id, member_id)): Path<(ListId, UserId)>,
) -> Result<StatusCode> {
	if user_id != member_id {
		ensure_owner(collab.as_ref(), list_id, user_id).await?;
	}

	if collab.is_owner(list_id, member_id).await? {
		return Err(ApiError::Forbidden);
	}

	collab.remove_member(list_id, member_id).await?;

	Ok(StatusCode::NO_CONTENT)
}
