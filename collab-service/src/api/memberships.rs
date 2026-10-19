use axum::Json;
use axum::extract::{Query, State};
use infra::auth::Auth;

use super::access::ensure_owner;
use super::dto::membership::{MembersQuery, MembershipResponse};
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
