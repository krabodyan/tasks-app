use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use infra::auth::AuthUser;
use kernel::{InviteId, ListId};

use super::dto::invite::{InviteCreateRequest, InviteCreateResponse};
use super::{CollabRepo, Result};
use crate::api::dto::invite::InviteResponse;
use crate::domain::Invite;

pub async fn create_invite(
	AuthUser(user_id): AuthUser,
	State(collab): CollabRepo,
	Json(req): Json<InviteCreateRequest>,
) -> Result<(StatusCode, Json<InviteCreateResponse>)> {
	let invite = Invite::new(req.list_id, user_id);

	collab.create_invite(&invite).await?;

	Ok((
		StatusCode::CREATED,
		Json(InviteCreateResponse::from(&invite)),
	))
}

pub async fn accept_invite(
	AuthUser(user_id): AuthUser,
	State(collab): CollabRepo,
	Path(invite_id): Path<InviteId>,
) -> Result<StatusCode> {
	collab.accept_invite(invite_id, user_id).await?;
	Ok(StatusCode::OK)
}

pub async fn decline_invite(
	AuthUser(user_id): AuthUser,
	State(collab): CollabRepo,
	Path(invite_id): Path<InviteId>,
) -> Result<StatusCode> {
	collab.decline_invite(invite_id, user_id).await?;
	Ok(StatusCode::OK)
}

pub async fn pending_invites(
	AuthUser(user_id): AuthUser,
	State(collab): CollabRepo,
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
