//! Replacing a key and ending it.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::integrations::{api_keys::key_from_bytes, rules::ClientInput};
use persistence::tenant::TenantTx;

use crate::integrations::{
    fields::text,
    input,
    keys::clients::{lock, refuse, view},
    model::{ClientEnvelope, IssuedKey},
    policy::SettingsSecurity,
    security::audit::{self, Subject},
    security::secrets::bytes32,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

const ROTATION_GRACE_HOURS: i32 = 24;

/// Replace a key; the old one works for a day more.
#[utoipa::path(
    post,
    path = "/v1/integrations/clients/{id}/rotate",
    tag = "integrations",
    params(("id" = String, Path, description = "The key")),
    request_body(content = Value, description = "expiresOn?: a new last day, or null for none"),
    responses(
        (status = 200, body = IssuedKey),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The key was revoked", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn rotate(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<IssuedKey>, AppError> {
    let id = record_id(&id)?;
    let body = input::rotate_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    if current.revoked {
        return Err(ApiError::conflict("revoked", "That key was revoked. Make a new one.").into());
    }
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let said = body.contains_key("expiresOn");
    let expires_on = if said {
        text(&body, "expiresOn").map(str::to_owned)
    } else {
        current.expires_on.clone()
    };
    if !said
        && expires_on
            .as_deref()
            .is_some_and(|day| day < today.as_str())
    {
        return Err(
            ApiError::invalid("That key is past its last day. Choose a new last day.").into(),
        );
    }
    if said {
        refuse(
            &ClientInput {
                expires_on: expires_on.clone(),
                ..current.input()
            },
            &today,
        )?;
    }
    let made = key_from_bytes(&bytes32());
    sqlx::query(
        "update integration_client
            set key_prefix = $3, key_hash = $4, previous_key_hash = $5,
                previous_key_until = (now() at time zone 'utc') + make_interval(hours => $6),
                rotated_at = now() at time zone 'utc', expires_on = $7::date, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(&made.prefix)
    .bind(&made.hash)
    .bind(&current.key_hash)
    .bind(ROTATION_GRACE_HOURS)
    .bind(&expires_on)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        &access,
        Subject::Key,
        (id, &current.name),
        "key.rotated",
        &format!("The old key works for {ROTATION_GRACE_HOURS} more hours."),
    )
    .await?;
    let client = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(IssuedKey {
        client,
        key: made.key,
    }))
}

/// End a key at once, and the grace of any key it replaced.
#[utoipa::path(
    post,
    path = "/v1/integrations/clients/{id}/revoke",
    tag = "integrations",
    params(("id" = String, Path, description = "The key")),
    responses(
        (status = 200, body = ClientEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn revoke(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<Json<ClientEnvelope>, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    if !current.revoked {
        sqlx::query(
            "update integration_client
                set revoked_at = now() at time zone 'utc', previous_key_hash = null, previous_key_until = null,
                    updated_at = now() at time zone 'utc'
              where id = $1 and workspace_id = $2 and revoked_at is null",
        )
        .bind(id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            conn,
            &access,
            Subject::Key,
            (id, &current.name),
            "key.revoked",
            "",
        )
        .await?;
    }
    let client = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(ClientEnvelope { client }))
}
