//! The person making the request and the session they are making it with.

use authz::cookie::session_token;
use axum::{extract::FromRequestParts, http::request::Parts};

use crate::{
    error::AppError,
    extract::access::{SessionUser, session_user},
    state::AppState,
};

/// A signed-in person and the token of the session in use.
pub(super) struct Current {
    pub user: SessionUser,
    pub token: Option<String>,
}

impl FromRequestParts<AppState> for Current {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = session_user(state, parts).await?;
        let cookie = parts
            .headers
            .get(axum::http::header::COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        let token = session_token(cookie, &state.auth_secret, state.secure_cookies);
        Ok(Self { user, token })
    }
}
