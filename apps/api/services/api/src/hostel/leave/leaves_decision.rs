//! Deciding a leave, and calling one off.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;

use crate::hostel::{
    input,
    leave::leaves::{HostelLeave, leave},
    policy::HostelEdit,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// Approve or turn down a leave that is waiting, once.
#[utoipa::path(
    post,
    path = "/v1/hostel/leaves/{id}/decision",
    tag = "hostel",
    params(("id" = String, Path, description = "The leave")),
    request_body(content = Value, description = "decision (approve or reject); note?"),
    responses(
        (status = 200, body = HostelLeave),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The days have passed, or it was already decided or called off", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn decide(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<HostelLeave>, AppError> {
    record_id(&id)?;
    let kept = input::leave_decision_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let before = leave(conn, &access.workspace_id, &id).await?;
    if before.returns_on.as_str() <= today.as_str() {
        return Err(ApiError::conflict(
            "leave-passed",
            "The days of that leave have already passed.",
        )
        .into());
    }
    let status = if kept.text("decision") == Some("approve") {
        "approved"
    } else {
        "rejected"
    };
    let decided = sqlx::query(
        "update hostel_leave set status = $3, decided_by = $4, decided_at = clock_timestamp() at time zone 'utc',
                decision_note = $5, updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and status = 'requested'",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(status)
    .bind(&access.member_id)
    .bind(kept.text("note").unwrap_or_default())
    .execute(&mut *conn)
    .await?;
    if decided.rows_affected() == 0 {
        return Err(ApiError::conflict(
            "leave-decided",
            "That leave has already been decided or called off.",
        )
        .into());
    }
    let after = leave(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Call off a leave that is waiting or approved and not yet over.
#[utoipa::path(
    post,
    path = "/v1/hostel/leaves/{id}/cancel",
    tag = "hostel",
    params(("id" = String, Path, description = "The leave")),
    responses(
        (status = 200, body = HostelLeave),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is over, or cannot be called off any more", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    Path(id): Path<String>,
) -> Result<Json<HostelLeave>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let before = leave(conn, &access.workspace_id, &id).await?;
    if before.returns_on.as_str() <= today.as_str() {
        return Err(ApiError::conflict("leave-over", "That leave is already over.").into());
    }
    let cancelled = sqlx::query(
        "update hostel_leave set status = 'cancelled', cancelled_by = $3,
                cancelled_at = clock_timestamp() at time zone 'utc', updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and status in ('requested', 'approved')",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    if cancelled.rows_affected() == 0 {
        return Err(ApiError::conflict(
            "leave-closed",
            "That leave cannot be called off any more.",
        )
        .into());
    }
    let after = leave(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(after))
}
