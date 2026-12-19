//! `GET /v1/profile`: the signed-in person's own profile.

use api_contract::ApiError;
use axum::{Json, extract::State};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::{error::AppError, extract::kinds::SignedIn, state::AppState};

/// A person's own account.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OwnProfile {
    /// The account.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their address.
    pub email: String,
    /// Their picture.
    pub image: Option<String>,
    /// `system`, `light` or `dark`.
    pub theme: String,
    /// Whether a second step is asked at sign-in.
    pub two_factor_enabled: bool,
    /// Whether the account has a password to change; one that signs in some other way has none.
    pub has_password: bool,
}

/// The signed-in person's own profile.
#[utoipa::path(
    get,
    path = "/v1/profile",
    tag = "profile",
    responses(
        (status = 200, body = OwnProfile),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn profile(
    State(state): State<AppState>,
    user: SignedIn,
) -> Result<Json<OwnProfile>, AppError> {
    let found: Option<OwnProfile> = sqlx::query_as(
        r#"select u.id, u.name, u.email, u.image, u.theme,
                  coalesce(u.two_factor_enabled, false) as two_factor_enabled,
                  exists (select 1 from account a
                           where a.user_id = u.id and a.provider_id = 'credential'
                             and coalesce(a.password, '') <> '') as has_password
             from "user" u where u.id = $1"#,
    )
    .bind(&user.id)
    .fetch_optional(&state.pool)
    .await?;
    Ok(Json(found.ok_or_else(|| {
        ApiError::not_found("That account was not found.")
    })?))
}
