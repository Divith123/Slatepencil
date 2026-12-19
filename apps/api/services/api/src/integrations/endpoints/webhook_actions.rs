//! What can be done to a webhook besides editing it: replace its secret, stop and restart it,
//! delete it.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_operations::webhooks::signing::{hint_of, secret_from_bytes};
use persistence::tenant::TenantTx;

use crate::integrations::{
    endpoints::webhooks::{lock, view},
    model::{IssuedSecret, WebhookEnvelope},
    policy::SettingsSecurity,
    security::audit::{self, Subject},
    security::secrets::{bytes32, seal},
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};
use api_contract::ApiError;

const ROTATION_GRACE_HOURS: i32 = 24;

/// Replace the signing secret; the old one signs for a day more.
#[utoipa::path(
    post,
    path = "/v1/integrations/webhooks/{id}/rotate-secret",
    tag = "integrations",
    params(("id" = String, Path, description = "The webhook")),
    responses(
        (status = 200, body = IssuedSecret),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn rotate_secret(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<Json<IssuedSecret>, AppError> {
    let id = record_id(&id)?;
    let secret = secret_from_bytes(&bytes32());
    let sealed = seal(&secret, &state.auth_secret).map_err(|_| ApiError::Internal)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    sqlx::query(
        "update integration_webhook
            set secret = $3, secret_hint = $4, previous_secret = $5,
                previous_secret_until = (now() at time zone 'utc') + make_interval(hours => $6),
                secret_rotated_at = now() at time zone 'utc', updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(&sealed)
    .bind(hint_of(&secret))
    .bind(current.sealed_secret())
    .bind(ROTATION_GRACE_HOURS)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        &access,
        Subject::Webhook,
        (id, &current.name),
        "webhook.secret_rotated",
        &format!("The old secret signs for {ROTATION_GRACE_HOURS} more hours."),
    )
    .await?;
    let webhook = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(IssuedSecret { webhook, secret }))
}

/// Stop sending to a webhook. Events that happen while it is stopped are not kept.
#[utoipa::path(
    post,
    path = "/v1/integrations/webhooks/{id}/pause",
    tag = "integrations",
    params(("id" = String, Path, description = "The webhook")),
    responses(
        (status = 200, body = WebhookEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn pause(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<Json<WebhookEnvelope>, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    if current.status == "active" {
        sqlx::query(
            "update integration_webhook
                set status = 'paused', paused_reason = $3, updated_at = now() at time zone 'utc'
              where id = $1 and workspace_id = $2 and status = 'active'",
        )
        .bind(id)
        .bind(&access.workspace_id)
        .bind(format!("Paused by {}.", access.user.name))
        .execute(&mut *conn)
        .await?;
        audit::record(
            conn,
            &access,
            Subject::Webhook,
            (id, &current.name),
            "webhook.paused",
            "",
        )
        .await?;
    }
    let webhook = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(WebhookEnvelope { webhook }))
}

/// Start sending to a webhook again, with the count of failures cleared.
#[utoipa::path(
    post,
    path = "/v1/integrations/webhooks/{id}/resume",
    tag = "integrations",
    params(("id" = String, Path, description = "The webhook")),
    responses(
        (status = 200, body = WebhookEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn resume(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<Json<WebhookEnvelope>, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    if current.status != "active" {
        sqlx::query(
            "update integration_webhook
                set status = 'active', paused_reason = '', consecutive_failures = 0,
                    updated_at = now() at time zone 'utc'
              where id = $1 and workspace_id = $2 and status <> 'active'",
        )
        .bind(id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            conn,
            &access,
            Subject::Webhook,
            (id, &current.name),
            "webhook.resumed",
            "",
        )
        .await?;
    }
    let webhook = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(WebhookEnvelope { webhook }))
}

/// Delete a webhook and its record of deliveries.
#[utoipa::path(
    delete,
    path = "/v1/integrations/webhooks/{id}",
    tag = "integrations",
    params(("id" = String, Path, description = "The webhook")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn remove(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    sqlx::query("delete from integration_webhook where id = $1 and workspace_id = $2")
        .bind(id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    audit::record(
        conn,
        &access,
        Subject::Webhook,
        (id, &current.name),
        "webhook.deleted",
        "",
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
