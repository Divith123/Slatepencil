//! A resident's leave: asked for, then approved or turned down by someone with the authority, and an
//! approved one can still be called off. An approved leave is what lets a resident be away on the
//! roll without being counted as missing. Who asked, decided and cancelled stays on the row.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_campus::hostel::{leave_nights, leave_problems};
use domain_core::names::full_name;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::hostel::{
    input,
    model::ISO,
    policy::{HostelEdit, HostelView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Page, PageBounds, Params, query_object},
    shared::workspace_now,
    state::AppState,
};

/// A resident's leave.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostelLeave {
    /// The leave.
    pub id: String,
    /// The resident.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// The day they leave, `YYYY-MM-DD`.
    pub leaves_on: String,
    /// The day they are back.
    pub returns_on: String,
    /// The nights they are away.
    pub nights: i64,
    /// Why, or empty.
    pub reason: String,
    /// Who collects them, or empty.
    pub collected_by: String,
    /// `requested`, `approved`, `rejected` or `cancelled`.
    pub status: String,
    /// When it was decided (ISO 8601, UTC).
    pub decided_at: Option<String>,
    /// The note left with the decision, or empty.
    pub decision_note: String,
    /// When it was asked for (ISO 8601, UTC).
    pub created_at: String,
}

#[derive(FromRow)]
struct LeaveRow {
    id: String,
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    leaves_on: String,
    returns_on: String,
    reason: String,
    collected_by: String,
    status: String,
    decided_at: Option<String>,
    decision_note: String,
    created_at: String,
}

impl LeaveRow {
    fn into_leave(self) -> HostelLeave {
        HostelLeave {
            nights: leave_nights(&self.leaves_on, &self.returns_on),
            student_name: full_name(&self.first_name, Some(&self.last_name)),
            admission_number: self.admission_number.unwrap_or_default(),
            id: self.id,
            student_id: self.student_id,
            leaves_on: self.leaves_on,
            returns_on: self.returns_on,
            reason: self.reason,
            collected_by: self.collected_by,
            status: self.status,
            decided_at: self.decided_at,
            decision_note: self.decision_note,
            created_at: self.created_at,
        }
    }
}

fn leave_select() -> String {
    format!(
        "select l.id, l.student_id, s.first_name, s.last_name, s.admission_number, l.leaves_on::text as leaves_on,
                l.returns_on::text as returns_on, l.reason, l.collected_by, l.status,
                to_char(l.decided_at, {ISO}) as decided_at, l.decision_note, to_char(l.created_at, {ISO}) as created_at
           from hostel_leave l join student s on s.id = l.student_id"
    )
}

pub(in crate::hostel) fn leave_missing() -> AppError {
    ApiError::not_found("That leave is not in the hostel.").into()
}

pub(in crate::hostel) async fn leave(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<HostelLeave, AppError> {
    let row: Option<LeaveRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where l.workspace_id = $1 and l.id = $2",
        leave_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.ok_or_else(leave_missing)?.into_leave())
}

/// A page of leaves.
#[derive(Debug, Serialize, ToSchema)]
pub struct HostelLeaveList {
    /// The leaves on this page: those waiting for a decision first, then the approved ones, then the
    /// rest, each by the day they leave, latest first.
    pub leaves: Vec<HostelLeave>,
    /// How many match in all.
    pub total: i64,
}

/// Leaves asked for, approved or turned down.
#[utoipa::path(
    get,
    path = "/v1/hostel/leaves",
    tag = "hostel",
    params(
        ("status" = Option<String>, Query, description = "requested, approved, rejected or cancelled"),
        ("studentId" = Option<String>, Query, description = "Only this resident"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = HostelLeaveList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn list(
    State(state): State<AppState>,
    access: Permitted<HostelView>,
    params: Params,
) -> Result<Json<HostelLeaveList>, AppError> {
    let query = input::leaves_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let filter = "l.workspace_id = $1 and ($2::text is null or l.status = $2) and ($3::text is null or l.student_id = $3)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // What waits for a decision comes first, then the rest by when they leave, latest first.
    let rows: Vec<LeaveRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where {filter}
          order by case l.status when 'requested' then 0 when 'approved' then 1 else 2 end,
                   l.leaves_on desc, l.created_at desc, l.id
          limit $4 offset $5",
        leave_select()
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .bind(query.text("studentId"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from hostel_leave l where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .bind(query.text("studentId"))
    .fetch_one(conn)
    .await?;
    Ok(Json(HostelLeaveList {
        leaves: rows.into_iter().map(LeaveRow::into_leave).collect(),
        total,
    }))
}

/// Ask for a leave for a resident who is in a bed now.
#[utoipa::path(
    post,
    path = "/v1/hostel/leaves",
    tag = "hostel",
    request_body(content = Value, description = "studentId, leavesOn, returnsOn; reason?, collectedBy?"),
    responses(
        (status = 201, body = HostelLeave),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They already have a leave that covers some of these nights", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn request(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<HostelLeave>), AppError> {
    let kept = input::leave_body(&body)?;
    let text = |name: &str| kept.text(name).unwrap_or_default();
    let (student, leaves_on, returns_on) = (text("studentId"), text("leavesOn"), text("returnsOn"));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let problems = leave_problems(leaves_on, returns_on, &today);
    if !problems.is_empty() {
        return Err(ApiError::invalid(problems.join(" ")).into());
    }
    let living: bool = sqlx::query_scalar(
        "select exists (select 1 from hostel_allocation
                         where workspace_id = $1 and student_id = $2 and ended_on is null)",
    )
    .bind(&access.workspace_id)
    .bind(student)
    .fetch_one(&mut *conn)
    .await?;
    if !living {
        return Err(ApiError::not_found("That person is not living in the hostel.").into());
    }
    // One request per resident at a time, so two desks cannot both pass the overlap check below.
    // The key is the legacy's, so the two APIs take turns while both run.
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(student)
        .execute(&mut *conn)
        .await?;
    let overlap: bool = sqlx::query_scalar(
        "select exists (select 1 from hostel_leave
                         where workspace_id = $1 and student_id = $2 and status in ('requested', 'approved')
                           and leaves_on < $4::date and returns_on > $3::date)",
    )
    .bind(&access.workspace_id)
    .bind(student)
    .bind(leaves_on)
    .bind(returns_on)
    .fetch_one(&mut *conn)
    .await?;
    if overlap {
        return Err(ApiError::conflict(
            "leave-overlap",
            "They already have a leave that covers some of these nights.",
        )
        .into());
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into hostel_leave (id, workspace_id, student_id, leaves_on, returns_on, reason, collected_by,
                status, requested_by)
         values ($1, $2, $3, $4::date, $5::date, $6, $7, 'requested', $8)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(student)
    .bind(leaves_on)
    .bind(returns_on)
    .bind(text("reason"))
    .bind(text("collectedBy"))
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    let made = leave(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}
