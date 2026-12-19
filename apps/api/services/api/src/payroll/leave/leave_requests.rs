//! Asks for time away: listed, made, decided and taken back.

use std::fmt::Write as _;

use api_contract::ApiError;
use authz::roles::can;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::clean_text;
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::payroll::{
    leave::leave_read,
    leave::leave_rules,
    model::{LeaveRequest, LeaveRequestOne, LeaveRequests},
    policy::{PayrollEdit, PayrollView},
    request::input::{self, Body},
    shared::{currency, real_day, staff_row},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Page, PageBounds, Params, query_object, record_id},
    shared::activity::{self, Entry},
    state::AppState,
};

const PAGE: PageBounds = PageBounds {
    size: 200,
    max: 200,
};
const NOTE_MAX: usize = 300;

/// The filter a list asks for: a clause built from constant pieces, and its parameters.
fn filter(query: &Body, workspace: &str) -> (String, Vec<String>) {
    let mut clause = String::from("r.workspace_id = $1");
    let mut binds = vec![workspace.to_owned()];
    if let Some(status) = query.opt_text("status").filter(|s| *s != "all") {
        binds.push(status.to_owned());
        let _ = write!(clause, " and r.status = ${}", binds.len());
    }
    if let Some(year) = query.whole("year").filter(|y| *y != 0) {
        binds.push(format!("{year:04}"));
        let n = binds.len();
        let _ = write!(
            clause,
            " and r.from_date >= (${n} || '-01-01')::date and r.from_date <= (${n} || '-12-31')::date"
        );
    }
    if let Some(staff) = query.opt_text("staffId").filter(|s| !s.is_empty()) {
        binds.push(staff.to_owned());
        let _ = write!(clause, " and r.staff_id = ${}", binds.len());
    }
    (clause, binds)
}

/// A page of leave asks, newest first.
#[utoipa::path(
    get,
    path = "/v1/payroll/leave/requests",
    tag = "payroll",
    params(
        ("status" = Option<String>, Query, description = "pending, approved, rejected, paid or all"),
        ("year" = Option<i64>, Query, description = "2000 to 2100: asks that start in it"),
        ("staffId" = Option<String>, Query, description = "One person"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 200"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = LeaveRequests),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn list(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
    params: Params,
) -> Result<Json<LeaveRequests>, AppError> {
    let query = input::list_query(&query_object(&params))?;
    let page = Page::read(params.get("limit"), params.get("offset"), PAGE);
    let (clause, binds) = filter(&query, &access.workspace_id);
    let clause = clause.as_str();
    let refs: Vec<&str> = binds.iter().map(String::as_str).collect();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let currency = currency(conn, &access.workspace_id).await?;
    let mut count = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
        "select count(*) from leave_request r where {clause}"
    )));
    for bind in &refs {
        count = count.bind(*bind);
    }
    let total = count.fetch_one(&mut *conn).await?;
    let requests = leave_read::requests(conn, clause, &refs, page.limit, page.offset).await?;
    Ok(Json(LeaveRequests {
        currency,
        total,
        requests,
    }))
}

/// What a new ask needs: who it is for, the kind, the stretch and the reason.
pub(in crate::payroll) struct NewRequest<'a> {
    pub(in crate::payroll) staff_id: &'a str,
    pub(in crate::payroll) type_id: &'a str,
    pub(in crate::payroll) from: &'a str,
    pub(in crate::payroll) to: &'a str,
    pub(in crate::payroll) reason: &'a str,
}

impl<'a> NewRequest<'a> {
    pub(in crate::payroll) fn of(body: &'a Body, staff_id: &'a str) -> Self {
        Self {
            staff_id,
            type_id: body.text("typeId"),
            from: body.text("from"),
            to: body.text("to"),
            reason: body.text("reason"),
        }
    }
}

/// Writes a pending ask for `ask.staff_id` and returns it. The days are the working days inside
/// the stretch, so a weekend never spends a balance.
pub(in crate::payroll) async fn file(
    conn: &mut PgConnection,
    access: &Access,
    ask: &NewRequest<'_>,
) -> Result<LeaveRequest, AppError> {
    let workspace = &access.workspace_id;
    let kind = leave_read::one_type(conn, workspace, ask.type_id)
        .await?
        .ok_or_else(|| ApiError::not_found("That kind of leave is not on file."))?;
    let person = staff_row(conn, workspace, ask.staff_id).await?;
    real_day(ask.from)?;
    real_day(ask.to)?;
    let days = leave_rules::count_days(conn, workspace, ask.from, ask.to).await?;
    leave_rules::refuse_overlap(conn, workspace, &person.id, (ask.from, ask.to), None).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into leave_request (id, workspace_id, staff_id, type_id, from_date, to_date, days, reason, status, requested_by_id, requested_by_name)
         values ($1, $2, $3, $4, $5::date, $6::date, $7, $8, 'pending', $9, $10)",
    )
    .bind(&id)
    .bind(workspace)
    .bind(&person.id)
    .bind(&kind.id)
    .bind(ask.from)
    .bind(ask.to)
    .bind(days)
    .bind(clean_text(ask.reason, NOTE_MAX))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    Ok(leave_read::request(conn, workspace, &id)
        .await?
        .ok_or(ApiError::Internal)?)
}

/// Ask for time away on a member of staff's behalf.
#[utoipa::path(
    post,
    path = "/v1/payroll/leave/requests",
    tag = "payroll",
    request_body(content = Value, description = "staffId, typeId, from, to; reason?"),
    responses(
        (status = 201, body = LeaveRequestOne),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person or kind of leave", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "An approved leave already covers a day of it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn create(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<LeaveRequestOne>), AppError> {
    let body = input::leave_request_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let request = file(conn, &access, &NewRequest::of(&body, body.text("staffId"))).await?;
    let currency = currency(conn, &access.workspace_id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(LeaveRequestOne { currency, request }),
    ))
}

#[derive(sqlx::FromRow)]
struct Held {
    staff_id: String,
    type_id: String,
    from_date: String,
    to_date: String,
    days: i32,
    status: String,
    requested_by_id: Option<String>,
}

/// The ask, held for this request, still pending.
async fn held(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<Held, AppError> {
    let missing = || ApiError::not_found("That leave request is not on file.");
    sqlx::query("select 1 from leave_request where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(missing)?;
    let row: Held = sqlx::query_as(
        "select staff_id, type_id, from_date::text as from_date, to_date::text as to_date, days, status, requested_by_id
           from leave_request where id = $1",
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if row.status != "pending" {
        return Err(ApiError::conflict(
            "already-decided",
            "That leave request has already been decided.",
        )
        .into());
    }
    Ok(row)
}

/// Approve or decline a leave ask; never one's own.
#[utoipa::path(
    post,
    path = "/v1/payroll/leave/requests/{id}/decision",
    tag = "payroll",
    params(("id" = String, Path, description = "The ask")),
    request_body(content = Value, description = "decision: approved or rejected; note?"),
    responses(
        (status = 200, body = LeaveRequestOne),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The person who asked decides it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Decided already, over the balance, or another leave covers a day of it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn decide(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<LeaveRequestOne>, AppError> {
    record_id(&id)?;
    let body = input::leave_decision_body(&body)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let row = held(conn, workspace, &id).await?;
    if row.requested_by_id.as_deref() == Some(access.member_id.as_str()) {
        return Err(ApiError::Forbidden(
            "Nobody decides their own leave. Ask someone else to review it.".to_owned(),
        )
        .into());
    }
    let approved = body.text("decision") == "approved";
    if approved {
        let kind = leave_read::one_type(conn, workspace, &row.type_id)
            .await?
            .ok_or_else(|| ApiError::not_found("That kind of leave is not on file."))?;
        // One decision at a time per person, so two overlapping asks cannot both be approved.
        sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
            .bind(format!("leave:{workspace}:{}", row.staff_id))
            .execute(&mut *conn)
            .await?;
        leave_rules::refuse_overlap(
            conn,
            workspace,
            &row.staff_id,
            (&row.from_date, &row.to_date),
            Some(&id),
        )
        .await?;
        leave_rules::refuse_over_balance(
            conn,
            workspace,
            (&row.staff_id, &row.from_date, row.days),
            &kind,
        )
        .await?;
    }
    sqlx::query(
        "update leave_request set status = $2, decided_by_id = $3, decided_by_name = $4,
                decided_at = now() at time zone 'utc', decision_note = $5, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(body.text("decision"))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(clean_text(body.text("note"), NOTE_MAX))
    .execute(&mut *conn)
    .await?;
    let verb = if approved { "approved" } else { "declined" };
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "staff",
            target_id: &row.staff_id,
            kind: "leave.decided",
            summary: format!("{verb} {} days of leave from {}", row.days, row.from_date),
            details: json!({"to": row.to_date, "type": row.type_id, "note": body.text("note")}),
        },
    )
    .await?;
    let request = leave_read::request(conn, workspace, &id)
        .await?
        .ok_or(ApiError::Internal)?;
    let currency = currency(conn, workspace).await?;
    tx.commit().await?;
    Ok(Json(LeaveRequestOne { currency, request }))
}

/// Takes a pending ask back: the person who asked may, and so may payroll.
pub(in crate::payroll) async fn take_back(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<LeaveRequest, AppError> {
    let workspace = &access.workspace_id;
    let row = held(conn, workspace, id).await?;
    let own = row.requested_by_id.as_deref() == Some(access.member_id.as_str());
    if !own && !can(&access.role, "payroll.edit") {
        return Err(ApiError::Forbidden(
            "Only the person who asked, or payroll, can take a leave back.".to_owned(),
        )
        .into());
    }
    sqlx::query(
        "update leave_request set status = 'cancelled', decided_by_id = $2, decided_by_name = $3,
                decided_at = now() at time zone 'utc', decision_note = 'Taken back before a decision.',
                updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    Ok(leave_read::request(conn, workspace, id)
        .await?
        .ok_or(ApiError::Internal)?)
}

/// Take a pending leave ask back.
#[utoipa::path(
    post,
    path = "/v1/payroll/leave/requests/{id}/cancel",
    tag = "payroll",
    params(("id" = String, Path, description = "The ask")),
    responses(
        (status = 200, body = LeaveRequestOne),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has been decided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path(id): Path<String>,
) -> Result<Json<LeaveRequestOne>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let request = take_back(conn, &access, &id).await?;
    let currency = currency(conn, &access.workspace_id).await?;
    tx.commit().await?;
    Ok(Json(LeaveRequestOne { currency, request }))
}
