//! Sending a test event to one webhook now and reporting how it went. It works on a stopped
//! webhook too, does not count toward its health, and is tried once: the answer is the result,
//! whatever it is.
//!
//! The delivery machinery of `crates/integration` sends what is due in the background; this is the
//! one send a request waits for. It is written in three steps so that nothing external happens
//! inside a transaction: the test delivery is recorded, the receiver is called, the outcome is
//! recorded with the audit entry.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::{
    integrations::rules::TEST_EVENT,
    webhooks::{secret_box::open, signing::signature_header},
};
use integration::webhooks::Sender;
use persistence::tenant::TenantTx;
use serde_json::Value;
use sqlx::{FromRow, types::Json as SqlJson};
use uuid::Uuid;

use crate::integrations::{
    env::Settings,
    model::{Delivery, DeliveryEnvelope, DeliveryRow, ISO, delivery_select, webhook_missing},
    policy::SettingsSecurity,
    security::audit::{self, Subject},
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

#[derive(FromRow)]
struct Target {
    name: String,
    url: String,
    secret: String,
    previous_secret: Option<String>,
    previous_valid: bool,
}

/// How the attempt came out.
struct Outcome {
    status: Option<u16>,
    ms: u64,
    error: String,
}

async fn attempt(state: &AppState, target: &Target, event_id: &str, body: &str) -> Outcome {
    let unreadable = || Outcome {
        status: None,
        ms: 0,
        error: "The signing secret could not be read.".to_owned(),
    };
    let mut secrets = Vec::new();
    for sealed in std::iter::once(&target.secret).chain(
        target
            .previous_secret
            .iter()
            .filter(|_| target.previous_valid),
    ) {
        match open(sealed, &state.auth_secret) {
            Ok(plain) => secrets.push(plain),
            Err(_) => return unreadable(),
        }
    }
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let refs: Vec<&str> = secrets.iter().map(String::as_str).collect();
    let headers = [
        ("content-type", "application/json".to_owned()),
        ("user-agent", "Slatepencil-Webhooks/1".to_owned()),
        ("webhook-id", event_id.to_owned()),
        ("webhook-timestamp", seconds.to_string()),
        (
            "webhook-signature",
            signature_header(&refs, event_id, seconds, body),
        ),
    ];
    let sender = match Sender::new(!Settings::from_env().production) {
        Ok(sender) => sender,
        Err(failure) => {
            return Outcome {
                status: None,
                ms: 0,
                error: failure.0,
            };
        }
    };
    match sender.post(&target.url, &headers, body.to_owned()).await {
        Ok(result) if (200..=299).contains(&result.status) => Outcome {
            status: Some(result.status),
            ms: result.ms,
            error: String::new(),
        },
        Ok(result) => Outcome {
            status: Some(result.status),
            ms: result.ms,
            error: format!("The receiver answered {}.", result.status),
        },
        Err(failure) => Outcome {
            status: None,
            ms: 0,
            error: failure.0,
        },
    }
}

/// Send a test event now and report how it went.
#[utoipa::path(
    post,
    path = "/v1/integrations/webhooks/{id}/test",
    tag = "integrations",
    params(("id" = String, Path, description = "The webhook")),
    responses(
        (status = 200, body = DeliveryEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::integrations) async fn test(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
    Path(id): Path<String>,
) -> Result<Json<DeliveryEnvelope>, AppError> {
    let id = record_id(&id)?;
    let ws = &access.workspace_id;
    let (delivery_id, event_id) = (
        Uuid::new_v4().to_string(),
        format!("evt_{}", Uuid::new_v4()),
    );

    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let target: Target = sqlx::query_as(
        "select name, url, secret, previous_secret,
                coalesce(previous_secret_until > (now() at time zone 'utc'), false) as previous_valid
           from integration_webhook where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(ws)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(webhook_missing)?;
    // Not due: the background sender takes only what is due, and this one is sent here.
    let payload: SqlJson<Value> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "insert into integration_delivery (id, workspace_id, webhook_id, event_id, type, payload, next_attempt_at, created_at)
         values ($1, $2, $3, $4, $5,
                 jsonb_build_object('type', $5::text, 'timestamp', to_char(now() at time zone 'UTC', {ISO}),
                                    'data', jsonb_build_object('message', 'This is a test from Slatepencil.', 'webhookId', $3::text)),
                 null, now() at time zone 'utc')
         returning payload"
    )))
    .bind(&delivery_id)
    .bind(ws)
    .bind(id)
    .bind(&event_id)
    .bind(TEST_EVENT)
    .fetch_one(tx.conn())
    .await?;
    tx.commit().await?;

    let outcome = attempt(&state, &target, &event_id, &payload.0.to_string()).await;

    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let delivered = outcome.error.is_empty();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update integration_delivery
            set status = $2, attempts = 1, response_status = $3, error = $4, next_attempt_at = null,
                log = jsonb_build_array(jsonb_build_object('at', to_char(now() at time zone 'UTC', {ISO}),
                                                           'status', $3::int, 'ms', $5::bigint, 'error', $4::text)),
                delivered_at = case when $2 = 'delivered' then now() at time zone 'utc' end
          where id = $1"
    )))
    .bind(&delivery_id)
    .bind(if delivered { "delivered" } else { "failed" })
    .bind(outcome.status.map(i32::from))
    .bind(&outcome.error)
    .bind(i64::try_from(outcome.ms).unwrap_or(i64::MAX))
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        &access,
        Subject::Webhook,
        (id, &target.name),
        "webhook.tested",
        &if delivered {
            "The receiver accepted it.".to_owned()
        } else {
            outcome.error.clone()
        },
    )
    .await?;
    let row: DeliveryRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where d.id = $1",
        delivery_select()
    )))
    .bind(&delivery_id)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(DeliveryEnvelope {
        delivery: Delivery::from(row),
    }))
}
