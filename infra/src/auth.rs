use std::sync::Arc;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::StatusCode;
use axum::http::request::Parts;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use kernel::UserId;
use serde::Deserialize;

const ISSUER: &str = "http://auth.taskflow.local/realms/taskflow";

pub struct JwtVerifier {
	jwks: JwkSet,
	validation: Validation,
}

impl JwtVerifier {
	pub async fn new() -> anyhow::Result<Self> {
		let url = format!("{ISSUER}/protocol/openid-connect/certs");
		let jwks = reqwest::get(url).await?.json::<JwkSet>().await?;

		let mut validation = Validation::new(Algorithm::RS256);

		validation.set_issuer(&[ISSUER]);
		validation.validate_aud = false;

		Ok(Self { jwks, validation })
	}
}

#[derive(Deserialize)]
struct Claims {
	sub: UserId,
}

pub struct Auth(pub UserId);

impl<S> FromRequestParts<S> for Auth
where
	Arc<JwtVerifier>: FromRef<S>,
	S: Send + Sync,
{
	type Rejection = StatusCode;

	#[allow(clippy::unused_async_trait_impl)]
	async fn from_request_parts(
		parts: &mut Parts,
		state: &S,
	) -> Result<Self, Self::Rejection> {
		let verifier = Arc::<JwtVerifier>::from_ref(state);

		let token = parts
			.headers
			.get("authorization")
			.and_then(|v| v.to_str().ok())
			.and_then(|v| v.strip_prefix("Bearer "))
			.ok_or_else(|| {
				tracing::debug!("auth error: no bearer prefix");
				StatusCode::UNAUTHORIZED
			})?;

		let kid = decode_header(token)
			.ok()
			.and_then(|h| h.kid)
			.ok_or_else(|| {
				tracing::debug!("auth error: no key id in header");
				StatusCode::UNAUTHORIZED
			})?;

		let jwk = verifier.jwks.find(&kid).ok_or_else(|| {
			tracing::debug!("auth error: key id not found in verifier");
			StatusCode::UNAUTHORIZED
		})?;

		let key = DecodingKey::from_jwk(jwk).map_err(|err| {
			tracing::debug!("auth error: {err}");
			StatusCode::UNAUTHORIZED
		})?;

		let data = decode::<Claims>(token, &key, &verifier.validation)
			.map_err(|err| {
				tracing::debug!("auth error: {err}");
				StatusCode::UNAUTHORIZED
			})?;

		Ok(Auth(data.claims.sub))
	}
}
