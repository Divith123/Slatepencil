//! The queues of requests, one request with its timeline, and the people a request can be handed to.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::requests::request_number;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;

use super::{
    access::routing::{NOT_MINE, Scope, VISIBLE, WAITING_ON},
    input,
    model::{self, JOINS, Request, RequestEnvelope, RequestRow},
    policy::{RequestsEdit, RequestsView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id},
    shared::workspace_now,
    state::AppState,
};

/// A page of requests.
#[derive(Debug, Serialize, ToSchema)]
pub struct RequestList {
    /// The requests on this page.
    pub requests: Vec<Request>,
    /// How many match in all.
    pub total: i64,
    /// What day it is at the institution.
    pub today: String,
}

/// How many requests wait in each queue.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequestCounts {
    /// Waiting on the caller.
    pub needs_me: i64,
    /// Open and past their day.
    pub overdue: i64,
    /// Escalated and open.
    pub escalated: i64,
    /// Open and due today.
    pub due_today: i64,
}

/// A person a request can be handed to.
#[derive(Debug, Serialize, ToSchema)]
pub struct Handler {
    /// The member.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// The people a request can be handed to.
#[derive(Debug, Serialize, ToSchema)]
pub struct Handlers {
    /// Those on the team who act on requests, A to Z.
    pub handlers: Vec<Handler>,
}

/// `$6` the queue, `$7` the type, `$8` the status, `$9` the text, `$10` the number in it.
const FILTER: &str = "service_request.type = coalesce($7, service_request.type)
    and service_request.status = coalesce($8, service_request.status)
    and ($6 = 'all' or ($6 = 'mine' and service_request.raised_by_member_id = $3)
         or ($6 = 'needs-me' and {WAITING_ON} and {NOT_MINE}))
    and ($9::text is null or service_request.subject ilike $9
         or trim(student.first_name || ' ' || student.last_name) ilike $9
         or service_request.number = $10)";

fn filter() -> String {
    FILTER
        .replace("{WAITING_ON}", WAITING_ON)
        .replace("{NOT_MINE}", NOT_MINE)
}

/// A queue of requests: waiting on me, all I may see, or mine.
#[utoipa::path(
    get,
    path = "/v1/requests",
    tag = "requests",
    params(
        ("queue" = Option<String>, Query, description = "needs-me (default), all or mine"),
        ("type" = Option<String>, Query, description = "One type of request"),
        ("status" = Option<String>, Query, description = "One state"),
        ("sort" = Option<String>, Query, description = "due (default) or newest"),
        ("q" = Option<String>, Query, description = "Part of a title or a student's name, or a request number"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = RequestList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<RequestsView>,
    params: Params,
) -> Result<Json<RequestList>, AppError> {
    let query = input::query(&params, input::requests_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = query
        .text("q")
        .unwrap_or_default()
        .trim_matches(domain_core::text::is_js_space);
    let pattern = (!text.is_empty()).then(|| like_pattern(text));
    let number = request_number(text);
    let order = if query.text("sort") == Some("newest") {
        "service_request.created_at desc"
    } else {
        "(service_request.status in ('open', 'in-progress')) desc, service_request.due_on asc,
         service_request.created_at desc"
    };
    let scope = Scope::of(&access);
    let columns = model::columns();
    let where_ = format!("{VISIBLE} and {}", filter());
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let rows: Vec<RequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {columns} {JOINS} where {where_} order by {order}, service_request.id limit $11 offset $12"
    )))
    .bind(&scope.workspace)
    .bind(&scope.readable)
    .bind(&scope.member)
    .bind(&scope.decided)
    .bind(scope.oversees)
    .bind(query.text("queue").unwrap_or("needs-me"))
    .bind(query.text("type"))
    .bind(query.text("status"))
    .bind(&pattern)
    .bind(number)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) {JOINS} where {where_}"
    )))
    .bind(&scope.workspace)
    .bind(&scope.readable)
    .bind(&scope.member)
    .bind(&scope.decided)
    .bind(scope.oversees)
    .bind(query.text("queue").unwrap_or("needs-me"))
    .bind(query.text("type"))
    .bind(query.text("status"))
    .bind(&pattern)
    .bind(number)
    .fetch_one(&mut *conn)
    .await?;
    let requests = rows
        .iter()
        .map(|row| row.present(&access, &today))
        .collect();
    Ok(Json(RequestList {
        requests,
        total,
        today,
    }))
}

/// How many requests wait on me, are overdue, escalated or due today.
#[utoipa::path(
    get,
    path = "/v1/requests/counts",
    tag = "requests",
    responses(
        (status = 200, body = RequestCounts),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn counts(
    State(state): State<AppState>,
    access: Permitted<RequestsView>,
) -> Result<Json<RequestCounts>, AppError> {
    let scope = Scope::of(&access);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let open = "service_request.status in ('open', 'in-progress')";
    let (needs_me, overdue, escalated, due_today): (i64, i64, i64, i64) =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select count(*) filter (where {WAITING_ON} and {NOT_MINE}),
                    count(*) filter (where {open} and service_request.due_on < $6::date),
                    count(*) filter (where {open} and service_request.escalated_at is not null),
                    count(*) filter (where {open} and service_request.due_on = $6::date)
               from service_request where {VISIBLE}"
        )))
        .bind(&scope.workspace)
        .bind(&scope.readable)
        .bind(&scope.member)
        .bind(&scope.decided)
        .bind(scope.oversees)
        .bind(&today)
        .fetch_one(conn)
        .await?;
    Ok(Json(RequestCounts {
        needs_me,
        overdue,
        escalated,
        due_today,
    }))
}

/// The people on the team, A to Z, with their roles.
pub(super) async fn team(
    conn: &mut PgConnection,
    workspace: &str,
    member: Option<&str>,
) -> Result<Vec<(String, String, String)>, sqlx::Error> {
    sqlx::query_as(
        r#"select m.id, u.name, m.role from workspace_member m join "user" u on u.id = m.user_id
            where m.workspace_id = $1 and m.role <> $2 and ($3::text is null or m.id = $3)
            order by u.name"#,
    )
    .bind(workspace)
    .bind(authz::roles::PORTAL_ROLE)
    .bind(member)
    .fetch_all(conn)
    .await
}

/// The people on the team a request can be handed to.
#[utoipa::path(
    get,
    path = "/v1/requests/handlers",
    tag = "requests",
    responses(
        (status = 200, body = Handlers),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn handlers(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
) -> Result<Json<Handlers>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let found = team(tx.conn(), &access.workspace_id, None).await?;
    Ok(Json(Handlers {
        handlers: found
            .into_iter()
            .filter(|(_, _, role)| authz::roles::can(role, "requests.edit"))
            .map(|(id, name, _)| Handler { id, name })
            .collect(),
    }))
}

/// One request with its timeline.
#[utoipa::path(
    get,
    path = "/v1/requests/{id}",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    responses(
        (status = 200, body = RequestEnvelope),
        (status = 404, description = "No such request, or one the caller may not read", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn get(
    State(state): State<AppState>,
    access: Permitted<RequestsView>,
    Path(id): Path<String>,
) -> Result<Json<RequestEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let request = model::detail(conn, &access, &id, &today).await?;
    Ok(Json(RequestEnvelope { request }))
}
