//! What was sent to an endpoint, how it went, and the means to send it again; and the overview and
//! history pages of the integrations screen.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::integrations::rules::{TEST_EVENT, success_rate};
use persistence::tenant::TenantTx;
use serde_json::Value;

use crate::integrations::{
    endpoints::webhooks::{exists, lock},
    env::Settings,
    input,
    model::{
        AuditList, Delivery, DeliveryEnvelope, DeliveryList, DeliveryRow, Overview, delivery_select,
    },
    policy::SettingsSecurity,
    security::audit::{self, Subject},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object, record_id},
    shared::workspace_now,
    state::AppState,
};

const PAGE: i64 = 25;

/// What was sent to a webhook, newest first.
#[utoipa::path(
    get,
    path = "/v1/integrations/webhooks/{id}/deliveries",
    tag = "integrations",
    params(
        ("id" = String, Path, description = "The webhook"),
        ("status" = Option<String>, Query, description = "pending, delivered or failed"),
        ("limit" = Option<i64>, Query, description = "1 to 100, default 25"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = DeliveryList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<DeliveryList>, AppError> {
    let id = record_id(&id)?;
    let query = input::deliveries_query(&query_object(&params))?;
    let status = query.get("status").and_then(Value::as_str);
    let limit = query.get("limit").and_then(Value::as_i64).unwrap_or(PAGE);
    let offset = query.get("offset").and_then(Value::as_i64).unwrap_or(0);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    exists(conn, &access.workspace_id, id).await?;
    let rows: Vec<DeliveryRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where d.webhook_id = $1 and d.workspace_id = $2 and ($3::text is null or d.status = $3)
          order by d.created_at desc, d.id desc offset $4 limit $5",
        delivery_select()
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .bind(status)
    .bind(offset)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(
        "select count(*) from integration_delivery
          where webhook_id = $1 and workspace_id = $2 and ($3::text is null or status = $3)",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(status)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Json(DeliveryList {
        deliveries: rows.into_iter().map(Delivery::from).collect(),
        total,
    }))
}

/// Send a finished delivery again, as a new one that carries the same event id, so a receiver that
/// already handled the event can tell. One still being tried, or one to a stopped webhook, is
/// refused.
#[utoipa::path(
    post,
    path = "/v1/integrations/webhooks/{id}/deliveries/{deliveryId}/resend",
    tag = "integrations",
    params(
        ("id" = String, Path, description = "The webhook"),
        ("deliveryId" = String, Path, description = "The delivery to send again"),
    ),
    responses(
        (status = 200, body = DeliveryEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is still being tried, or the webhook is stopped", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn resend(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path((id, delivery_id)): Path<(String, String)>,
) -> Result<Json<DeliveryEnvelope>, AppError> {
    let (id, delivery_id) = (record_id(&id)?, record_id(&delivery_id)?);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let hook = lock(conn, &access.workspace_id, id).await?;
    let row: Option<(String, String)> = sqlx::query_as(
        "select status, type from integration_delivery
          where id = $1 and webhook_id = $2 and workspace_id = $3",
    )
    .bind(delivery_id)
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((status, kind)) = row else {
        return Err(ApiError::not_found("That delivery was not found.").into());
    };
    if status == "pending" {
        return Err(ApiError::conflict("still-trying", "That one is still being tried.").into());
    }
    if hook.status != "active" {
        return Err(ApiError::conflict(
            "webhook-stopped",
            "Start the webhook again before sending anything to it.",
        )
        .into());
    }
    let copy_id = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "insert into integration_delivery (id, workspace_id, webhook_id, event_id, type, payload, resend_of, next_attempt_at, created_at)
         select $1, workspace_id, webhook_id, event_id, type, payload, id, now() at time zone 'utc', now() at time zone 'utc'
           from integration_delivery where id = $2",
    )
    .bind(&copy_id)
    .bind(delivery_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        &access,
        Subject::Webhook,
        (id, &hook.name),
        "webhook.resent",
        &format!("Sent {kind} again."),
    )
    .await?;
    let copy: DeliveryRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where d.id = $1",
        delivery_select()
    )))
    .bind(&copy_id)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(DeliveryEnvelope {
        delivery: copy.into(),
    }))
}

/// Counts, how much of what was sent got through, and where the API is.
#[utoipa::path(
    get,
    path = "/v1/integrations/overview",
    tag = "integrations",
    responses(
        (status = 200, body = Overview),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn overview(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
) -> Result<Json<Overview>, AppError> {
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, ws).await?;
    let (clients, active_clients): (i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where revoked_at is null and (expires_on is null or expires_on::text >= $2))
           from integration_client where workspace_id = $1",
    )
    .bind(ws)
    .bind(&today)
    .fetch_one(&mut *conn)
    .await?;
    let (endpoints, need_attention): (i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where status = 'attention')
           from integration_webhook where workspace_id = $1",
    )
    .bind(ws)
    .fetch_one(&mut *conn)
    .await?;
    let (delivered, failed): (i64, i64) = sqlx::query_as(
        "select count(*) filter (where status = 'delivered'), count(*) filter (where status = 'failed')
           from integration_delivery
          where workspace_id = $1 and created_at > (now() at time zone 'utc') - interval '7 days' and type <> $2",
    )
    .bind(ws)
    .bind(TEST_EVENT)
    .fetch_one(&mut *conn)
    .await?;
    let settings = Settings::from_env();
    Ok(Json(Overview {
        api_base: settings.roster_base(),
        allow_insecure: !settings.production,
        clients,
        active_clients,
        endpoints,
        need_attention,
        delivered7d: delivered,
        failed7d: failed,
        success_rate: success_rate(delivered, failed),
    }))
}

/// What was done to keys and webhooks, and by whom.
#[utoipa::path(
    get,
    path = "/v1/integrations/audit",
    tag = "integrations",
    responses(
        (status = 200, body = AuditList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn history(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
) -> Result<Json<AuditList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let entries = audit::recent(tx.conn(), &access.workspace_id).await?;
    Ok(Json(AuditList { entries }))
}
