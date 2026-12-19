//! A phone's native push token. Notifications are hints: they carry opaque ids, never records, and
//! opening one makes the app ask the server again with its own authority.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::{error::AppError, extract::kinds::Member, state::AppState};

/// The longest token either provider issues is well under this.
const TOKEN_MAX: usize = 4096;

/// A token to remember.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PushRegistration {
    /// The app install (8 to 64 of `A-Z a-z 0-9 . _ : -`).
    installation_id: String,
    /// `apns` or `fcm`.
    platform: String,
    /// The token the operating system issued.
    token: String,
}

fn valid_installation(id: &str) -> bool {
    domain_core::idempotency::IdempotencyKey::parse(id).is_ok()
}

/// Remembers the caller's push token for this install, replacing an earlier one.
#[utoipa::path(
    put,
    path = "/v1/devices/push-token",
    tag = "sync",
    request_body = PushRegistration,
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 204, description = "Remembered"),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn register(
    State(state): State<AppState>,
    Member(access): Member,
    Json(body): Json<PushRegistration>,
) -> Result<StatusCode, AppError> {
    if !valid_installation(&body.installation_id)
        || !matches!(body.platform.as_str(), "apns" | "fcm")
        || body.token.is_empty()
        || body.token.len() > TOKEN_MAX
    {
        return Err(ApiError::invalid("That push registration is not usable.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    sqlx::query(
        "insert into push_token (workspace_id, subject_id, installation_id, platform, token)
         values ($1, $2, $3, $4, $5)
         on conflict (workspace_id, installation_id) do update
            set subject_id = excluded.subject_id, platform = excluded.platform,
                token = excluded.token, created_at = now(), revoked_at = null",
    )
    .bind(&access.workspace_id)
    .bind(&access.user.id)
    .bind(&body.installation_id)
    .bind(&body.platform)
    .bind(&body.token)
    .execute(tx.conn())
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Forgets the caller's push token for an install, as on sign-out. Someone else's install is not
/// found, never forbidden.
#[utoipa::path(
    delete,
    path = "/v1/devices/push-token/{installationId}",
    tag = "sync",
    params(("installationId" = String, Path, description = "The app install")),
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 204, description = "Forgotten"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn revoke(
    State(state): State<AppState>,
    Member(access): Member,
    Path(installation_id): Path<String>,
) -> Result<StatusCode, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let done = sqlx::query(
        "update push_token set revoked_at = now()
          where workspace_id = $1 and subject_id = $2 and installation_id = $3 and revoked_at is null",
    )
    .bind(&access.workspace_id)
    .bind(&access.user.id)
    .bind(&installation_id)
    .execute(tx.conn())
    .await?;
    tx.commit().await?;
    if done.rows_affected() == 0 {
        return Err(ApiError::not_found("There is no push token for that install.").into());
    }
    Ok(StatusCode::NO_CONTENT)
}
