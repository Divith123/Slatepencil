//! Reading cases. A person sees the requests they made, those they may decide now or decided
//! before, and, if they run the institution, all of them. Looking first moves on anything that has
//! waited too long, which is safe to do as often as it is asked.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde_json::Value;
use sqlx::PgConnection;

use crate::workflows::{
    input,
    model::{CaseDetail, CaseEnvelope, CaseList, CaseQueue, CaseRow, Counts},
    policy::SettingsWorkspace,
    reading::people::{CASE_SELECT, approvers_before, may_decide_now, oversees, team_of},
    reading::present::{present_cases, present_detail},
    steps::escalate,
};
use crate::{
    error::AppError,
    extract::{
        access::{Access, Permitted},
        kinds::Staff,
    },
    http::{Page, PageBounds, Params, like_pattern, query_object, record_id},
    state::AppState,
};

const GONE: &str = "That request was not found.";
/// The most pending cases looked through to find the ones waiting on one person.
const QUEUE_MAX: i64 = 500;
const MINE_MAX: i64 = 100;

/// A case the person may see, or not found: it is theirs, they may decide it, they decided it, or
/// they run the institution.
pub(in crate::workflows) async fn visible(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<CaseRow, AppError> {
    let row: Option<CaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{CASE_SELECT} where c.id = $1 and c.workspace_id = $2"
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let gone = || AppError::from(ApiError::not_found(GONE));
    let row = row.ok_or_else(gone)?;
    if row.requested_by_id.as_deref() == Some(&access.member_id) || oversees(access) {
        return Ok(row);
    }
    let earlier = approvers_before(conn, &[id.to_owned()]).await?;
    let earlier = earlier.get(id).cloned().unwrap_or_default();
    if may_decide_now(&access.member_id, &access.role, &row, &earlier) {
        return Ok(row);
    }
    let acted: Option<String> = sqlx::query_scalar(
        "select id from workflow_event where case_id = $1 and actor_id = $2 limit 1",
    )
    .bind(id)
    .bind(&access.member_id)
    .fetch_optional(&mut *conn)
    .await?;
    acted.map(|_| row).ok_or_else(gone)
}

/// What waits for the caller to decide, or what they asked for.
#[utoipa::path(
    get,
    path = "/v1/approvals",
    tag = "workflows",
    params(("scope" = Option<String>, Query, description = "waiting (default) or mine")),
    responses(
        (status = 200, body = CaseQueue),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn queue(
    State(state): State<AppState>,
    staff: Staff,
    params: Params,
) -> Result<Json<CaseQueue>, AppError> {
    let query = input::queue_query(&query_object(&params))?;
    let mine = query.get("scope").and_then(Value::as_str) == Some("mine");
    escalate::run(&state.pool, &staff.workspace_id).await?;
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    let team = team_of(conn, &staff.workspace_id).await?;
    let rows: Vec<CaseRow> = if mine {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{CASE_SELECT} where c.workspace_id = $1 and c.requested_by_id = $2
              order by c.updated_at desc, c.id limit $3"
        )))
        .bind(&staff.workspace_id)
        .bind(&staff.member_id)
        .bind(MINE_MAX)
        .fetch_all(&mut *conn)
        .await?
    } else {
        let pending: Vec<CaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{CASE_SELECT} where c.workspace_id = $1 and c.state = 'pending'
              order by c.step_started_at, c.id limit $2"
        )))
        .bind(&staff.workspace_id)
        .bind(QUEUE_MAX)
        .fetch_all(&mut *conn)
        .await?;
        let ids: Vec<String> = pending.iter().map(|r| r.id.clone()).collect();
        let earlier = approvers_before(conn, &ids).await?;
        pending
            .into_iter()
            .filter(|row| {
                let before = earlier.get(&row.id).map_or(&[][..], Vec::as_slice);
                may_decide_now(&staff.member_id, &staff.role, row, before)
            })
            .collect()
    };
    let cases = present_cases(conn, &staff, &rows, &team).await?;
    Ok(Json(CaseQueue { cases }))
}

/// One request with its route and everything that happened to it.
#[utoipa::path(
    get,
    path = "/v1/approvals/{id}",
    tag = "workflows",
    params(("id" = String, Path, description = "The request")),
    responses(
        (status = 200, body = CaseEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn one(
    State(state): State<AppState>,
    staff: Staff,
    Path(id): Path<String>,
) -> Result<Json<CaseEnvelope>, AppError> {
    let id = record_id(&id)?;
    escalate::run(&state.pool, &staff.workspace_id).await?;
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    let row = visible(conn, &staff, id).await?;
    let team = team_of(conn, &staff.workspace_id).await?;
    let case: CaseDetail = present_detail(conn, &staff, &row, &team).await?;
    Ok(Json(CaseEnvelope { case }))
}

/// Every request, with those that are stuck first.
#[utoipa::path(
    get,
    path = "/v1/workflows/cases",
    tag = "workflows",
    params(
        ("state" = Option<String>, Query, description = "pending, approved, rejected or cancelled"),
        ("stalled" = Option<String>, Query, description = "1 for the stalled ones"),
        ("flowId" = Option<String>, Query, description = "Requests made on this flow"),
        ("q" = Option<String>, Query, description = "Part of a title or a requester's name"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CaseList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workflows) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    params: Params,
) -> Result<Json<CaseList>, AppError> {
    let query = input::cases_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let words = query
        .get("q")
        .and_then(Value::as_str)
        .map(|q| domain_core::text::cut_utf16(domain_operations::js::trim(q), 80))
        .filter(|q| !q.is_empty())
        .map(|q| like_pattern(&q));
    let state_filter = query.get("state").and_then(Value::as_str);
    let stalled = query.get("stalled").is_some();
    let flow = query.get("flowId").and_then(Value::as_str);
    escalate::run(&state.pool, &access.workspace_id).await?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let filter = "c.workspace_id = $1 and ($2::text is null or c.state = $2)
        and (not $3::bool or (c.stalled and c.state = 'pending')) and ($4::text is null or c.flow_id = $4)
        and ($5::text is null or c.title ilike $5 or c.requested_by_name ilike $5)";
    let rows: Vec<CaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{CASE_SELECT} where {filter} order by c.stalled desc, c.updated_at desc, c.id limit $6 offset $7"
    )))
    .bind(&access.workspace_id)
    .bind(state_filter)
    .bind(stalled)
    .bind(flow)
    .bind(&words)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from workflow_case c where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(state_filter)
    .bind(stalled)
    .bind(flow)
    .bind(&words)
    .fetch_one(&mut *conn)
    .await?;
    let counts: Counts = sqlx::query_as(
        "select count(*) filter (where state = 'pending') as pending,
                count(*) filter (where stalled and state = 'pending') as stalled,
                count(*) filter (where state = 'approved') as approved,
                count(*) filter (where state = 'rejected') as rejected
           from workflow_case where workspace_id = $1",
    )
    .bind(&access.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    let team = team_of(conn, &access.workspace_id).await?;
    let cases = present_cases(conn, &access, &rows, &team).await?;
    Ok(Json(CaseList {
        cases,
        total,
        counts,
    }))
}
