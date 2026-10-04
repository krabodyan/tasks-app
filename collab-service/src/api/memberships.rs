use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use kernel::{InviteId, ListId};

use super::dto::membership::{MembersQuery, MembershipResponse};
use super::{CollabRepo, Result};
use crate::domain::Membership;

pub async fn get_members(
	State(collab): CollabRepo,
	Query(q): Query<MembersQuery>,
) -> Result<Json<Vec<MembershipResponse>>> {
	Ok(Json(
		collab
			.members(q.list_id)
			.await?
			.into_iter()
			.map(MembershipResponse::from)
			.collect(),
	))
}
