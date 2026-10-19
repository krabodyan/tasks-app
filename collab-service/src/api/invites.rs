use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use infra::auth::Auth;
use kernel::InviteId;

use super::access::ensure_owner;
use super::dto::invite::{
	InviteCreateRequest, InviteCreateResponse, InviteResponse,
};
use super::dto::membership::MembershipResponse;
use super::{Collab, Result};
use crate::domain::Invite;

pub async fn create_invite(
	Auth(user_id): Auth,
	State(collab): Collab,
	Json(req): Json<InviteCreateRequest>,
) -> Result<(StatusCode, Json<InviteCreateResponse>)> {
	ensure_owner(collab.as_ref(), req.list_id, user_id).await?;

	let invite = Invite::new(req.list_id, req.user_id);

	collab.create_invite(&invite).await?;

	Ok((
		StatusCode::CREATED,
		Json(InviteCreateResponse::from(&invite)),
	))
}

pub async fn accept_invite(
	Auth(user_id): Auth,
	State(collab): Collab,
	Path(invite_id): Path<InviteId>,
) -> Result<Json<MembershipResponse>> {
	Ok(Json(collab.accept_invite(invite_id, user_id).await?.into()))
}

pub async fn decline_invite(
	Auth(user_id): Auth,
	State(collab): Collab,
	Path(invite_id): Path<InviteId>,
) -> Result<StatusCode> {
	collab.decline_invite(invite_id, user_id).await?;
	Ok(StatusCode::NO_CONTENT)
}

pub async fn pending_invites(
	Auth(user_id): Auth,
	State(collab): Collab,
) -> Result<Json<Vec<InviteResponse>>> {
	Ok(Json(
		collab
			.pending_invites(user_id)
			.await?
			.into_iter()
			.map(InviteResponse::from)
			.collect(),
	))
}
