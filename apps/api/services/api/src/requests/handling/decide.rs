//! Ending a request, and opening it again: approve, decline or resolve it the way its type ends,
//! with the marks an approved leave writes on the register.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::text::escape_braces;
use domain_operations::requests::{Outcome, is_open, status_label, type_info};
use persistence::tenant::TenantTx;

use crate::requests::{
    handling::actions::{finish, handled, note},
    handling::create::timeline,
    handling::leave::{mark_leave, unmark_leave},
    input,
    model::{self, RequestEnvelope},
    policy::RequestsEdit,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// Approve, decline or resolve a request.
#[utoipa::path(
    post,
    path = "/v1/requests/{id}/decision",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "outcome: approved, declined or resolved; note?"),
    responses(
        (status = 200, body = RequestEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Decided by someone else", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn decide(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<RequestEnvelope>, AppError> {
    record_id(&id)?;
    let decision = input::decision_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = handled(conn, &access, &id).await?;
    if !is_open(&row.status) {
        return Err(ApiError::conflict("already-closed", "This request is already closed.").into());
    }
    let info = type_info(&row.r#type);
    let decides = info.is_some_and(|i| i.outcome == Outcome::Decide);
    if decides != (decision.outcome != "resolved") {
        return Err(ApiError::invalid(if decides {
            "Approve or decline this request."
        } else {
            "Mark this request resolved."
        })
        .into());
    }
    if decision.outcome == "declined" && decision.note.is_empty() {
        return Err(ApiError::invalid(
            "Say why it is declined: the person who asked will read it.",
        )
        .into());
    }
    sqlx::query(
        "update service_request set status = $2, decided_at = now() at time zone 'utc',
            decided_by_name = $3, decision_note = $4, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(&decision.outcome)
    .bind(&access.user.name)
    .bind(&decision.note)
    .execute(&mut *conn)
    .await?;
    let label = status_label(&decision.outcome);
    note(
        conn,
        &access,
        &id,
        "status",
        &if decision.note.is_empty() {
            label.to_owned()
        } else {
            format!("{label}: {}", decision.note)
        },
    )
    .await?;
    if decision.outcome == "approved" {
        let updated = model::find(conn, &access, &id).await?;
        mark_leave(conn, &access.workspace_id, &updated, &access.user.name).await?;
    }
    if let (Some(student), Some(info)) = (&row.student_id, info)
        && !info.confidential
    {
        timeline(
            conn,
            &access.workspace_id,
            student,
            "request.closed",
            format!(
                "{} request: {}",
                label.to_lowercase(),
                escape_braces(&row.subject)
            ),
            &id,
            (Some(&access.member_id), &access.user.name),
        )
        .await?;
    }
    finish(&access, tx, &id).await
}

/// Open a decided or resolved request again.
#[utoipa::path(
    post,
    path = "/v1/requests/{id}/reopen",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    responses(
        (status = 200, body = RequestEnvelope),
        (status = 403, description = "Decided by someone else", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is not decided or resolved", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn reopen(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    Path(id): Path<String>,
) -> Result<Json<RequestEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = handled(conn, &access, &id).await?;
    if is_open(&row.status) || row.status == "withdrawn" {
        return Err(ApiError::conflict(
            "not-closed",
            "Only a decided or resolved request can be opened again.",
        )
        .into());
    }
    if row.status == "approved" {
        unmark_leave(conn, &access.workspace_id, &row).await?;
    }
    sqlx::query(
        "update service_request set status = 'in-progress', decided_at = null, decided_by_name = '',
            decision_note = '', updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    note(conn, &access, &id, "status", "Opened again").await?;
    finish(&access, tx, &id).await
}
