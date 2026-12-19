//! Publishing an event and calling it off.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::events::{can_cancel, can_publish, check_reason};
use persistence::tenant::TenantTx;
use serde_json::{Value, json};

use super::{EventsEdit, input::refuse, list::get, model::SchoolEventEnvelope, stored::lock};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::{
        activity::{self, Entry, esc},
        workspace_now,
    },
    state::AppState,
};

/// Publish a draft. From then on people can register for it.
#[utoipa::path(
    post,
    path = "/v1/events/{id}/publish",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    responses(
        (status = 200, body = SchoolEventEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already published, cancelled, or its last day has passed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn publish(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path(id): Path<String>,
) -> Result<Json<SchoolEventEnvelope>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    let today = workspace_now::today(conn, workspace).await?;
    can_publish(stored.phase(&today), &stored.ends_on, &today).map_err(|e| refuse(&e))?;
    sqlx::query(
        "update event set status = 'published', published_at = now(), revision = revision + 1,
                updated_at = now()
          where id = $1",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "event",
            target_id: &id,
            kind: "event.published",
            summary: format!("Published the event {}", esc(&stored.title)),
            details: json!({"eventId": id}),
        },
    )
    .await?;
    let event = get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SchoolEventEnvelope { event }))
}

/// Call off a published event that has not ended. The reason is kept with it, and everyone who
/// registered stays on the record.
#[utoipa::path(
    post,
    path = "/v1/events/{id}/cancel",
    tag = "events",
    params(("id" = String, Path, description = "The event")),
    request_body(content = Value, description = "reason (at most 300 characters)"),
    responses(
        (status = 200, body = SchoolEventEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A draft, an event that is over, or one already cancelled", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<SchoolEventEnvelope>, AppError> {
    record_id(&id)?;
    let reason = match body.get("reason") {
        None | Some(Value::Null) => "",
        Some(Value::String(text)) => text.as_str(),
        Some(_) => return Err(ApiError::invalid("The reason must be text.").into()),
    };
    let reason = check_reason(reason).map_err(|e| refuse(&e))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let stored = lock(conn, workspace, &id).await?;
    let today = workspace_now::today(conn, workspace).await?;
    can_cancel(stored.phase(&today)).map_err(|e| refuse(&e))?;
    sqlx::query(
        "update event set status = 'cancelled', cancelled_at = now(), cancel_reason = $2,
                revision = revision + 1, updated_at = now()
          where id = $1",
    )
    .bind(&id)
    .bind(&reason)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "event",
            target_id: &id,
            kind: "event.cancelled",
            summary: format!(
                "Cancelled the event {}: {}",
                esc(&stored.title),
                esc(&reason)
            ),
            details: json!({"eventId": id}),
        },
    )
    .await?;
    let event = get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SchoolEventEnvelope { event }))
}
