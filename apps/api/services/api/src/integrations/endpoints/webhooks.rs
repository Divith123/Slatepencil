//! The addresses events are sent to. The signing secret is shown once, when the webhook is made or
//! its secret replaced, and is kept sealed; a replaced secret keeps signing beside the new one for
//! a day so the receiver can be switched over. Each webhook has an owner who is told if it is
//! stopped.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_operations::{
    integrations::rules::{
        WEBHOOKS_MAX, WebhookInput, webhook_host, webhook_hostname, webhook_problems,
    },
    webhooks::{
        signing::{hint_of, secret_from_bytes},
        ssrf::is_internal,
    },
};
use persistence::tenant::TenantTx;
use serde_json::{Map, Value};
use sqlx::{FromRow, PgConnection, types::Json as SqlJson};

use crate::integrations::{
    env::Settings,
    fields::{present as given, strings, text},
    input,
    model::{
        IssuedSecret, Stats, Webhook, WebhookEnvelope, WebhookList, WebhookRow, stats_by_webhook,
        webhook_missing, webhook_select,
    },
    policy::SettingsSecurity,
    security::audit::{self, Subject},
    security::people::read_owner,
    security::secrets::{bytes32, seal},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// A webhook as it is stored, locked for the change being made to it.
#[derive(FromRow)]
pub(in crate::integrations) struct Stored {
    pub(in crate::integrations) name: String,
    pub(in crate::integrations) url: String,
    events: SqlJson<Vec<String>>,
    owner_id: Option<String>,
    pub(in crate::integrations) status: String,
    secret: String,
}

pub(in crate::integrations) async fn lock(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Stored, AppError> {
    sqlx::query_as(
        "select name, url, events, owner_id, status, secret
           from integration_webhook where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(webhook_missing)
}

/// Whether the webhook exists in this institution, without locking it.
pub(in crate::integrations) async fn exists(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<(), AppError> {
    let found: Option<String> = sqlx::query_scalar(
        "select id from integration_webhook where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?;
    found.map(drop).ok_or_else(webhook_missing)
}

pub(in crate::integrations) async fn view(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Webhook, AppError> {
    let row: Option<WebhookRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where w.workspace_id = $1 and w.id = $2",
        webhook_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let row = row.ok_or_else(webhook_missing)?;
    let mut stats = stats_by_webhook(conn, workspace).await?;
    let own: Stats = stats.remove(row.id()).unwrap_or_default();
    Ok(row.into_webhook(own))
}

/// What a body says laid over a stored webhook (`?? base`).
fn laid_over(base: Option<&Stored>, body: &Map<String, Value>) -> WebhookInput {
    let own = |name: &str, stored: Option<&String>| {
        text(body, name)
            .map(str::to_owned)
            .or_else(|| stored.cloned())
            .unwrap_or_default()
    };
    WebhookInput {
        name: own("name", base.map(|b| &b.name)),
        url: own("url", base.map(|b| &b.url)),
        events: strings(body, "events")
            .or_else(|| base.map(|b| b.events.0.clone()))
            .unwrap_or_default(),
    }
}

/// The first thing wrong with a webhook, as a 400: the shared rules, an address that is not one
/// the sender could use, and, in production, an address that names a private network.
fn refuse(input: &WebhookInput, settings: &Settings) -> Result<String, AppError> {
    if let Some(first) = webhook_problems(input, !settings.production)
        .into_iter()
        .next()
    {
        return Err(ApiError::invalid(first).into());
    }
    let host = webhook_host(&input.url).ok_or_else(|| {
        ApiError::invalid("Enter a full address, such as https://example.com/hooks.")
    })?;
    if settings.production {
        let bare = webhook_hostname(&input.url).unwrap_or_default();
        let literal = bare.parse::<std::net::IpAddr>().is_ok();
        if (literal && is_internal(&bare)) || bare == "localhost" || bare.ends_with(".localhost") {
            return Err(ApiError::invalid(
                "That address points to a private network, which is not allowed.",
            )
            .into());
        }
    }
    Ok(host)
}

/// A write that may collide with another webhook's name.
pub(in crate::integrations) fn named(
    done: Result<sqlx::postgres::PgQueryResult, sqlx::Error>,
) -> Result<(), AppError> {
    match done {
        Ok(_) => Ok(()),
        Err(error) if is_unique_violation(&error) => {
            Err(ApiError::conflict("already-exists", "Another webhook has that name.").into())
        }
        Err(error) => Err(error.into()),
    }
}

/// The webhooks, with how their last week went.
#[utoipa::path(
    get,
    path = "/v1/integrations/webhooks",
    tag = "integrations",
    responses(
        (status = 200, body = WebhookList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
) -> Result<Json<WebhookList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<WebhookRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where w.workspace_id = $1 order by w.name",
        webhook_select()
    )))
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut week = stats_by_webhook(conn, &access.workspace_id).await?;
    let webhooks = rows
        .into_iter()
        .map(|row| {
            let own = week.remove(row.id()).unwrap_or_default();
            row.into_webhook(own)
        })
        .collect();
    Ok(Json(WebhookList { webhooks }))
}

/// One webhook.
#[utoipa::path(
    get,
    path = "/v1/integrations/webhooks/{id}",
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
pub(in crate::integrations) async fn one(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<Json<WebhookEnvelope>, AppError> {
    let id = record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let webhook = view(tx.conn(), &access.workspace_id, id).await?;
    Ok(Json(WebhookEnvelope { webhook }))
}

/// Add a webhook; its signing secret is shown once, in this answer.
#[utoipa::path(
    post,
    path = "/v1/integrations/webhooks",
    tag = "integrations",
    request_body(content = Value, description = "name, url, events, ownerId?"),
    responses(
        (status = 201, body = IssuedSecret),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another webhook has that name, or there are already as many as an institution may have", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<IssuedSecret>), AppError> {
    let body = input::webhook_body(&body)?;
    let keep = laid_over(None, &body);
    let host = refuse(&keep, &Settings::from_env())?;
    let secret = secret_from_bytes(&bytes32());
    let sealed = seal(&secret, &state.auth_secret).map_err(|_| ApiError::Internal)?;
    let id = uuid::Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let asked = given(&body, "ownerId").and_then(Value::as_str);
    let owner = read_owner(conn, &access.workspace_id, asked)
        .await?
        .unwrap_or_else(|| access.member_id.clone());
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("integration_webhook:{}", access.workspace_id))
        .execute(&mut *conn)
        .await?;
    let have: i64 =
        sqlx::query_scalar("select count(*) from integration_webhook where workspace_id = $1")
            .bind(&access.workspace_id)
            .fetch_one(&mut *conn)
            .await?;
    if have >= WEBHOOKS_MAX {
        return Err(ApiError::conflict(
            "limit-reached",
            format!(
                "There are already {WEBHOOKS_MAX} webhooks. Delete one that is no longer used."
            ),
        )
        .into());
    }
    let inserted = sqlx::query(
        "insert into integration_webhook (id, workspace_id, name, url, events, secret, secret_hint, owner_id, created_by_id, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&keep.name)
    .bind(&keep.url)
    .bind(SqlJson(&keep.events))
    .bind(&sealed)
    .bind(hint_of(&secret))
    .bind(&owner)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    named(inserted)?;
    audit::record(
        conn,
        &access,
        Subject::Webhook,
        (&id, &keep.name),
        "webhook.created",
        &format!("Sent to {host}: {}.", keep.events.join(", ")),
    )
    .await?;
    let webhook = view(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(IssuedSecret { webhook, secret })))
}

/// Change a webhook's name, address, events or owner.
#[utoipa::path(
    patch,
    path = "/v1/integrations/webhooks/{id}",
    tag = "integrations",
    params(("id" = String, Path, description = "The webhook")),
    request_body(content = Value, description = "name?, url?, events?, ownerId?"),
    responses(
        (status = 200, body = WebhookEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another webhook has that name", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<WebhookEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::webhook_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = lock(conn, &access.workspace_id, id).await?;
    let keep = laid_over(Some(&current), &body);
    refuse(&keep, &Settings::from_env())?;
    let asked = if body.contains_key("ownerId") {
        given(&body, "ownerId").and_then(Value::as_str)
    } else {
        current.owner_id.as_deref()
    };
    let owner = read_owner(conn, &access.workspace_id, asked)
        .await?
        .or_else(|| current.owner_id.clone());
    let changed: Vec<&str> = [
        (keep.name != current.name).then_some("name"),
        (keep.url != current.url).then_some("address"),
        (keep.events.join(",") != current.events.0.join(",")).then_some("events"),
        (owner != current.owner_id).then_some("owner"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !changed.is_empty() {
        let done = sqlx::query(
            "update integration_webhook
                set name = $3, url = $4, events = $5, owner_id = $6, updated_at = now() at time zone 'utc'
              where id = $1 and workspace_id = $2",
        )
        .bind(id)
        .bind(&access.workspace_id)
        .bind(&keep.name)
        .bind(&keep.url)
        .bind(SqlJson(&keep.events))
        .bind(&owner)
        .execute(&mut *conn)
        .await;
        named(done)?;
        audit::record(
            conn,
            &access,
            Subject::Webhook,
            (id, &keep.name),
            "webhook.updated",
            &format!("Changed {}.", changed.join(", ")),
        )
        .await?;
    }
    let webhook = view(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(WebhookEnvelope { webhook }))
}

impl Stored {
    /// The sealed signing secret in force.
    pub(in crate::integrations) fn sealed_secret(&self) -> &str {
        &self.secret
    }
}
