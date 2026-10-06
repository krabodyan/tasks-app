use axum::Json;
use axum::extract::{Query, State};
use infra::auth::Auth;

use super::dto::membership::{MembersQuery, MembershipResponse};
use super::error::ApiError;
use super::{CollabRepo, Result};

pub async fn get_members(
	Auth(user_id): Auth,
	State(collab): CollabRepo,
	Query(q): Query<MembersQuery>,
) -> Result<Json<Vec<MembershipResponse>>> {
	if !collab.is_owner(q.list_id, user_id).await? {
		return Err(ApiError::Forbidden);
	}

	Ok(Json(
		collab
			.members(q.list_id)
			.await?
			.into_iter()
			.map(MembershipResponse::from)
			.collect(),
	))
}
