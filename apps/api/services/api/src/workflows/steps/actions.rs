//! Starting a request and withdrawing it, and what every move of a request shares: the case is
//! locked, then read, and what happened is recorded with who did it. The record is only ever added
//! to.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_operations::workflows::{
    FlowInput, Person, StepInput, case_problems, route_for, simulate_flow,
};
use persistence::tenant::TenantTx;
use serde_json::Value;
use sqlx::{PgConnection, types::Json as SqlJson};
use uuid::Uuid;

use crate::workflows::{
    input,
    model::{CaseEnvelope, CaseRow, Member},
    reading::people::{CASE_SELECT, approvers_now, oversees, team_of},
    reading::present::present_detail,
    steps::notify::{Kind, tell},
};
use crate::{
    error::AppError,
    extract::{access::Access, kinds::Staff},
    http::{JsonBody, record_id},
    state::AppState,
};

pub(in crate::workflows) const GONE: &str = "That request was not found.";

pub(in crate::workflows) fn people(team: &[Member]) -> Vec<Person> {
    team.iter()
        .map(|m| Person {
            id: m.id.clone(),
            name: m.name.clone(),
            role: m.role.clone(),
        })
        .collect()
}

/// Locks the case, then reads it.
pub(in crate::workflows) async fn lock(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<CaseRow, AppError> {
    let locked: Option<String> = sqlx::query_scalar(
        "select id from workflow_case where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    if locked.is_none() {
        return Err(ApiError::not_found(GONE).into());
    }
    reread(conn, id).await
}

pub(in crate::workflows) async fn reread(
    conn: &mut PgConnection,
    id: &str,
) -> Result<CaseRow, AppError> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{CASE_SELECT} where c.id = $1"
    )))
    .bind(id)
    .fetch_one(conn)
    .await?)
}

/// Records what happened to a case.
pub(in crate::workflows) async fn event(
    conn: &mut PgConnection,
    access: &Access,
    row: &CaseRow,
    kind: &str,
    note: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into workflow_event (id, case_id, kind, step, round, actor_id, actor_name, note, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, clock_timestamp() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&row.id)
    .bind(kind)
    .bind(row.step)
    .bind(row.round)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(note)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::workflows) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<Json<CaseEnvelope>, AppError> {
    let row = reread(conn, id).await?;
    let team = team_of(conn, &access.workspace_id).await?;
    Ok(Json(CaseEnvelope {
        case: present_detail(conn, access, &row, &team).await?,
    }))
}

fn flow_input(flow: &StoredFlow) -> FlowInput {
    FlowInput {
        name: flow.name.clone(),
        description: flow.description.clone(),
        ask_amount: flow.ask_amount,
        escalate_after_hours: flow.escalate_after_hours.map(i64::from),
        escalate_role: flow.escalate_role.clone(),
        escalate_member_id: flow.escalate_member_id.clone(),
        steps: flow.steps.0.clone(),
    }
}

#[derive(sqlx::FromRow)]
struct StoredFlow {
    id: String,
    name: String,
    description: String,
    ask_amount: bool,
    escalate_after_hours: Option<i32>,
    escalate_role: Option<String>,
    escalate_member_id: Option<String>,
    steps: SqlJson<Vec<StepInput>>,
    active: bool,
}

/// Start a request on a flow.
#[utoipa::path(
    post,
    path = "/v1/approvals",
    tag = "workflows",
    request_body(content = Value, description = "flowId, title, details?, amount?"),
    responses(
        (status = 201, body = CaseEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The flow is paused, or no one else could approve the request", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn start(
    State(state): State<AppState>,
    staff: Staff,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CaseEnvelope>), AppError> {
    let body = input::start_body(&body)?;
    let flow_id = body
        .get("flowId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let title = body
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let details = body
        .get("details")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let amount = body.get("amount").and_then(Value::as_i64);
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    // Shared, so removing the flow waits for this request and a request cannot start on a flow
    // that is being removed.
    let flow: Option<StoredFlow> = sqlx::query_as(
        "select id, name, description, ask_amount, escalate_after_hours, escalate_role, escalate_member_id, steps, active
           from workflow_flow where id = $1 and workspace_id = $2 for share",
    )
    .bind(flow_id)
    .bind(&staff.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let flow = flow.ok_or_else(|| ApiError::not_found("That flow was not found."))?;
    if !flow.active {
        return Err(ApiError::conflict(
            "flow-paused",
            "That flow is paused. Ask an administrator to switch it on.",
        )
        .into());
    }
    #[allow(clippy::cast_precision_loss)]
    if let Some(first) = case_problems(title, details, amount.map(|a| a as f64), flow.ask_amount)
        .into_iter()
        .next()
    {
        return Err(ApiError::invalid(first).into());
    }
    let team = team_of(conn, &staff.workspace_id).await?;
    let input = flow_input(&flow);
    let trial = simulate_flow(&people(&team), &input, amount, Some(&staff.member_id));
    if let Some(first) = trial.problems.into_iter().next() {
        return Err(ApiError::conflict("no-approver", first).into());
    }
    let id = Uuid::new_v4().to_string();
    let route = route_for(&input, Some(&flow.id), amount);
    sqlx::query(
        "insert into workflow_case (id, workspace_id, flow_id, route, title, details, amount, requested_by_id,
                                    requested_by_name, step_started_at, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now() at time zone 'utc', now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&staff.workspace_id)
    .bind(&flow.id)
    .bind(SqlJson(&route))
    .bind(title)
    .bind(details)
    .bind(if flow.ask_amount { amount } else { None })
    .bind(&staff.member_id)
    .bind(&staff.user.name)
    .execute(&mut *conn)
    .await?;
    let started = reread(conn, &id).await?;
    event(conn, &staff, &started, "started", "").await?;
    let waiting = approvers_now(&team, &started, &[]);
    let ids: Vec<&str> = waiting.iter().map(|m| m.id.as_str()).collect();
    tell(conn, &staff.workspace_id, Kind::Waiting, &started, &ids).await?;
    let case = detail(conn, &staff, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, case))
}

/// Withdraw a request that is still waiting. Its maker may, and so may those who run the institution.
#[utoipa::path(
    post,
    path = "/v1/approvals/{id}/cancel",
    tag = "workflows",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "note?"),
    responses(
        (status = 200, body = CaseEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It was already decided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn cancel(
    State(state): State<AppState>,
    staff: Staff,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CaseEnvelope>, AppError> {
    let id = record_id(&id)?;
    let body = input::note_body(&body)?;
    let note = body.get("note").and_then(Value::as_str).unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    let row = lock(conn, &staff, id).await?;
    if row.requested_by_id.as_deref() != Some(&staff.member_id) && !oversees(&staff) {
        return Err(ApiError::not_found(GONE).into());
    }
    if row.state != "pending" {
        return Err(ApiError::conflict("already-decided", "It was already decided.").into());
    }
    event(conn, &staff, &row, "cancelled", note).await?;
    sqlx::query(
        "update workflow_case set state = 'cancelled', decided_at = now() at time zone 'utc', updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let case = detail(conn, &staff, id).await?;
    tx.commit().await?;
    Ok(case)
}
