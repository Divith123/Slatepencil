//! The keys other systems read with. A key is shown once, when it is made or replaced, and never
//! again; after that only its start and its hash exist. Everything done to a key is recorded with
//! who did it, and a revoked key stops working the moment it is revoked, grace or not.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::calendar::is_day;
use domain_operations::integrations::{
    api_keys::key_from_bytes,
    rules::{CLIENTS_MAX, ClientInput, client_problems},
};
use persistence::tenant::TenantTx;
use serde_json::{Map, Value};
use sqlx::{FromRow, PgConnection, types::Json as SqlJson};

use crate::integrations::{
    fields::{present as given, strings, text},
    input,
    model::{Client, ClientEnvelope, ClientList, ClientRow, IssuedKey, client_select, key_missing},
    policy::SettingsSecurity,
    security::audit::{self, Subject},
    security::people::read_owner,
    security::secrets::bytes32,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// A key as it is stored, locked for the change being made to it.
#[derive(FromRow)]
pub(in crate::integrations) struct Stored {
    pub(in crate::integrations) name: String,
    description: String,
    scopes: SqlJson<Vec<String>>,
    pub(in crate::integrations) expires_on: Option<String>,
    owner_id: Option<String>,
    pub(in crate::integrations) key_hash: String,
    pub(in crate::integrations) revoked: bool,
}

impl Stored {
    pub(in crate::integrations) fn input(&self) -> ClientInput {
        ClientInput {
            name: self.name.clone(),
            description: self.description.clone(),
            scopes: self.scopes.0.clone(),
            expires_on: self.expires_on.clone(),
        }
    }
}

pub(in crate::integrations) async fn lock(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Stored, AppError> {
    sqlx::query_as(
        "select name, description, scopes, expires_on::text as expires_on, owner_id, key_hash,
                revoked_at is not null as revoked
           from integration_client where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(key_missing)
}

pub(in crate::integrations) async fn view(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Client, AppError> {
    let today = workspace_now::today(conn, workspace).await?;
    let row: Option<ClientRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where c.workspace_id = $1 and c.id = $2",
        client_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.ok_or_else(key_missing)?.into_client(&today))
}

/// The first thing wrong with a key, as a 400.
pub(in crate::integrations) fn refuse(input: &ClientInput, today: &str) -> Result<(), AppError> {
    if let Some(first) = client_problems(input, today).into_iter().next() {
        return Err(ApiError::invalid(first).into());
    }
    if input.expires_on.as_deref().is_some_and(|day| !is_day(day)) {
        return Err(ApiError::invalid("Choose the last day the key works.").into());
    }
    Ok(())
}

/// What a body says laid over a stored key (`?? base`: a field sent as `null` keeps the stored one,
/// except the last day and the owner, which `null` clears).
fn laid_over(base: Option<&Stored>, body: &Map<String, Value>) -> ClientInput {
    let own = |name: &str, stored: Option<String>| {
        text(body, name)
            .map(str::to_owned)
            .or(stored)
            .unwrap_or_default()
    };
    ClientInput {
        name: own("name", base.map(|b| b.name.clone())),
        description: own("description", base.map(|b| b.description.clone())),
        scopes: strings(body, "scopes")
            .or_else(|| base.map(|b| b.scopes.0.clone()))
            .unwrap_or_default(),
        expires_on: if body.contains_key("expiresOn") {
            text(body, "expiresOn").map(str::to_owned)
        } else {
            base.and_then(|b| b.expires_on.clone())
        },
    }
}

/// The keys, with when each was last used.
#[utoipa::path(
    get,
    path = "/v1/integrations/clients",
    tag = "integrations",
    responses(
        (status = 200, body = ClientList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
) -> Result<Json<ClientList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let rows: Vec<ClientRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where c.workspace_id = $1 order by (c.revoked_at is not null), c.name",
        client_select()
    )))
    .bind(&access.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(Json(ClientList {
        clients: rows.into_iter().map(|r| r.into_client(&today)).collect(),
    }))
}

/// Make a key; it is shown once, in this answer.
#[utoipa::path(
    post,
    path = "/v1/integrations/clients",
    tag = "integrations",
    request_body(content = Value, description = "name, description?, scopes, expiresOn?, ownerId?"),
    responses(
        (status = 201, body = IssuedKey),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There are already as many keys as an institution may have", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<IssuedKey>), AppError> {
    let body = input::client_body(&body)?;
    let keep = laid_over(None, &body);
    let made = key_from_bytes(&bytes32());
    let id = uuid::Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    refuse(&keep, &today)?;
    let asked = given(&body, "ownerId").and_then(Value::as_str);
    let owner = read_owner(conn, &access.workspace_id, asked)
        .await?
        .unwrap_or_else(|| access.member_id.clone());
    // Two requests made together must not both take the last place.
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("integration_client:{}", access.workspace_id))
        .execute(&mut *conn)
        .await?;
    let open: i64 = sqlx::query_scalar(
        "select count(*) from integration_client where workspace_id = $1 and revoked_at is null",
    )
    .bind(&access.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    if open >= CLIENTS_MAX {
        return Err(ApiError::conflict(
            "limit-reached",
            format!("There are already {CLIENTS_MAX} keys. Revoke one that is no longer used."),
        )
        .into());
    }
    sqlx::query(
        "insert into integration_client (id, workspace_id, name, description, scopes, key_prefix, key_hash, owner_id, expires_on, created_by_id, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10, $11, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&keep.name)
    .bind(&keep.description)
    .bind(SqlJson(&keep.scopes))
    .bind(&made.prefix)
    .bind(&made.hash)
    .bind(&owner)
    .bind(&keep.expires_on)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        &access,
        Subject::Key,
        (&id, &keep.name),
        "key.created",
        &format!("Can read: {}.", keep.scopes.join(", ")),
    )
    .await?;
    let client = view(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(IssuedKey {
            client,
            key: made.key,
        }),
    ))
}

/// Change what a key may read, when it ends, or who owns it.
#[utoipa::path(
    patch,
    path = "/v1/integrations/clients/{id}",
    tag = "integrations",
    params(("id" = String, Path, description = "The key")),
    request_body(content = Value, description = "name?, description?, scopes?, expiresOn?, ownerId?"),
    responses(
        (status = 200, body = ClientEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The key was revoked", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ClientEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::client_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    if current.revoked {
        return Err(
            ApiError::conflict("revoked", "That key was revoked, so it cannot change.").into(),
        );
    }
    let keep = laid_over(Some(&current), &body);
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    // A key that is already past its last day may keep it while something else changes.
    let mut judged = keep.clone();
    if keep.expires_on == current.expires_on {
        judged.expires_on = None;
    }
    refuse(&judged, &today)?;
    let asked = if body.contains_key("ownerId") {
        given(&body, "ownerId").and_then(Value::as_str)
    } else {
        current.owner_id.as_deref()
    };
    let owner = read_owner(conn, &access.workspace_id, asked)
        .await?
        .or_else(|| current.owner_id.clone());
    let before = current.input();
    let changed: Vec<&str> = [
        (keep.name != before.name).then_some("name"),
        (keep.description != before.description).then_some("description"),
        (keep.scopes.join(",") != before.scopes.join(",")).then_some("what it may read"),
        (keep.expires_on != before.expires_on).then_some("last day"),
        (owner != current.owner_id).then_some("owner"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !changed.is_empty() {
        sqlx::query(
            "update integration_client
                set name = $3, description = $4, scopes = $5, expires_on = $6::date, owner_id = $7,
                    updated_at = now() at time zone 'utc'
              where id = $1 and workspace_id = $2",
        )
        .bind(id)
        .bind(&access.workspace_id)
        .bind(&keep.name)
        .bind(&keep.description)
        .bind(SqlJson(&keep.scopes))
        .bind(&keep.expires_on)
        .bind(&owner)
        .execute(&mut *conn)
        .await?;
        audit::record(
            conn,
            &access,
            Subject::Key,
            (id, &keep.name),
            "key.updated",
            &format!("Changed {}.", changed.join(", ")),
        )
        .await?;
    }
    let client = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(ClientEnvelope { client }))
}
