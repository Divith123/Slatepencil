//! Deciding a step of a request: approving it or rejecting it. Saying the same thing again
//! changes nothing; nobody decides a request of their own, nor two steps of the same request.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::js::len;
use persistence::tenant::TenantTx;
use serde_json::Value;
use sqlx::PgConnection;

use crate::workflows::{
    input,
    model::{CaseEnvelope, CaseRow},
    reading::people::{approvers_before, approvers_now, may_decide_now, oversees, team_of},
    steps::actions::{GONE, detail, event, lock, reread},
    steps::notify::{Kind, tell},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::{access::Access, kinds::Staff},
    http::{JsonBody, record_id},
    state::AppState,
};

/// Approve or reject the step a request is at; saying it again changes nothing.
#[utoipa::path(
    post,
    path = "/v1/approvals/{id}/decision",
    tag = "workflows",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "decision: approve or reject; note? (needed to reject); step?: the step the screen saw, from 1"),
    responses(
        (status = 200, body = CaseEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already decided, decided the other way, or the step moved on", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn decide(
    State(state): State<AppState>,
    staff: Staff,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CaseEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::decision_body(&body)?;
    let kind = if body.get("decision").and_then(Value::as_str) == Some("approve") {
        "approved"
    } else {
        "rejected"
    };
    let named_step = body.get("step").and_then(Value::as_i64);
    let note = body.get("note").and_then(Value::as_str).unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    let row = lock(conn, &staff, id).await?;
    // Saying again what was already said is the same move, not a new one.
    if said_before(conn, &staff, &row, kind, named_step).await? {
        return detail(conn, &staff, id).await;
    }
    if row.state != "pending" {
        return Err(ApiError::conflict("already-decided", "It was already decided.").into());
    }
    if named_step.is_some_and(|s| s - 1 != i64::from(row.step)) {
        return Err(ApiError::conflict(
            "step-moved",
            "That step was already decided. Reload to see where it stands.",
        )
        .into());
    }
    let earlier = approvers_before(conn, &[id.to_owned()]).await?;
    let earlier = earlier.get(id).cloned().unwrap_or_default();
    refuse_decider(&staff, &row, &earlier)?;
    if kind == "rejected" && len(note) < 3 {
        return Err(ApiError::invalid("Say why it is rejected.").into());
    }
    record_decision(conn, &staff, &row, kind, note).await?;
    advance(conn, &staff, &row, kind, earlier).await?;
    let case = detail(conn, &staff, id).await?;
    tx.commit().await?;
    Ok(case)
}

/// Whether this person already decided this step: the same way is a repeat to answer as before
/// (`true`), the other way is refused.
async fn said_before(
    conn: &mut PgConnection,
    staff: &Access,
    row: &CaseRow,
    kind: &str,
    named_step: Option<i64>,
) -> Result<bool, AppError> {
    let looked_at = named_step.map_or(i64::from(row.step), |s| s - 1);
    let said: Option<String> = sqlx::query_scalar(
        "select kind from workflow_event
          where case_id = $1 and kind in ('approved', 'rejected') and step = $2 and actor_id = $3 limit 1",
    )
    .bind(&row.id)
    .bind(i32::try_from(looked_at).unwrap_or(-1))
    .bind(&staff.member_id)
    .fetch_optional(conn)
    .await?;
    // A pending case with no step named is being decided for the first time at its step.
    let Some(said) = said.filter(|_| named_step.is_some() || row.state != "pending") else {
        return Ok(false);
    };
    if said == kind {
        return Ok(true);
    }
    Err(ApiError::conflict(
        "decided-other-way",
        "You already decided this step, the other way.",
    )
    .into())
}

/// Nobody decides a request of their own, nor two steps of the same request; and only an approver
/// of the step may decide it.
fn refuse_decider(staff: &Access, row: &CaseRow, earlier: &[String]) -> Result<(), AppError> {
    if may_decide_now(&staff.member_id, &staff.role, row, earlier) {
        return Ok(());
    }
    Err(
        if row.requested_by_id.as_deref() == Some(&staff.member_id) {
            ApiError::Forbidden("You asked for this, so someone else decides it.".to_owned())
        } else if earlier.contains(&staff.member_id) {
            ApiError::Forbidden(
                "You approved an earlier step, so someone else decides this one.".to_owned(),
            )
        } else if oversees(staff) {
            ApiError::Forbidden("You are not one of the approvers for this step.".to_owned())
        } else {
            ApiError::not_found(GONE)
        }
        .into(),
    )
}

/// Writes the decision. The index that keeps a step to one decision catches a decision made at the
/// same moment.
async fn record_decision(
    conn: &mut PgConnection,
    staff: &Access,
    row: &CaseRow,
    kind: &str,
    note: &str,
) -> Result<(), AppError> {
    match event(conn, staff, row, kind, note).await {
        Ok(()) => Ok(()),
        Err(error) if is_unique_violation(&error) => Err(ApiError::conflict(
            "decided-meanwhile",
            "Someone else decided this step a moment ago.",
        )
        .into()),
        Err(error) => Err(error.into()),
    }
}

/// A rejection ends the request; an approval of the last step approves it, and any other moves it
/// to the next step, whose approvers are told.
async fn advance(
    conn: &mut PgConnection,
    staff: &Access,
    row: &CaseRow,
    kind: &str,
    mut earlier: Vec<String>,
) -> Result<(), AppError> {
    let last = usize::try_from(row.step + 1).unwrap_or(usize::MAX) >= row.route.0.steps.len();
    if kind == "rejected" || last {
        let state = if kind == "rejected" {
            "rejected"
        } else {
            "approved"
        };
        sqlx::query(
            "update workflow_case set state = $2, decided_at = now() at time zone 'utc', updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(&row.id)
        .bind(state)
        .execute(&mut *conn)
        .await?;
        let done = reread(conn, &row.id).await?;
        let asker: Vec<&str> = row.requested_by_id.as_deref().into_iter().collect();
        let told = if state == "approved" {
            Kind::Approved
        } else {
            Kind::Rejected
        };
        tell(conn, &staff.workspace_id, told, &done, &asker).await?;
        return Ok(());
    }
    sqlx::query(
        "update workflow_case set step = step + 1, step_started_at = now() at time zone 'utc', escalations = 0,
                stalled = false, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&row.id)
    .execute(&mut *conn)
    .await?;
    let next = reread(conn, &row.id).await?;
    let team = team_of(conn, &staff.workspace_id).await?;
    earlier.push(staff.member_id.clone());
    let waiting = approvers_now(&team, &next, &earlier);
    let ids: Vec<&str> = waiting.iter().map(|m| m.id.as_str()).collect();
    tell(conn, &staff.workspace_id, Kind::Waiting, &next, &ids).await?;
    Ok(())
}
