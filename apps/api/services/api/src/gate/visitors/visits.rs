//! Who is on the premises. A visitor is checked in and checked out by name by whoever is at the
//! gate, and the visit is never deleted: what the gate recorded stays as the record of who was
//! inside and when. A badge is on one person at a time, and the database says so.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::gate::overstayed;
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::gate::{
    clock::{STAMP, here},
    history::log::log_event,
    input,
    model::{self, GateToday, GateVisit, VisitRow, visit_select},
    policy::{GateEdit, GateView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{
        JsonBody, Page, PageBounds, Params, like_pattern, query_object, record_id, search_text,
    },
    state::AppState,
};

pub(in crate::gate) const BADGE_TAKEN: &str = "That badge is already on someone who is inside.";

/// A page of visits.
#[derive(Debug, Serialize, ToSchema)]
pub struct GateVisitList {
    /// The visits on this page, the latest arrival first.
    pub visits: Vec<GateVisit>,
    /// How many match in all.
    pub total: i64,
}

/// The figures of the gate today, for the board the officer opens first.
#[utoipa::path(
    get,
    path = "/v1/gate/today",
    tag = "gate",
    responses(
        (status = 200, body = GateToday),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn today(
    State(state): State<AppState>,
    access: Permitted<GateView>,
) -> Result<Json<GateToday>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let here = here(conn, &access.workspace_id).await?;
    let day = here.now.day;
    let (inside, expected, out, holds, barred): (i64, i64, i64, i64, i64) = sqlx::query_as(
        "select
           (select count(*) from gate_visit where workspace_id = $1 and left_at is null),
           (select count(*) from gate_appointment
             where workspace_id = $1 and expected_on = $2::date and status = 'expected'),
           (select count(*) from gate_release
             where workspace_id = $1 and day = $2::date and outcome = 'released' and returned_at is null),
           (select count(*) from gate_release where workspace_id = $1 and outcome = 'held'),
           (select count(*) from gate_release
             where workspace_id = $1 and day = $2::date and outcome = 'refused' and reason = 'barred')",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_one(&mut *conn)
    .await?;
    let arrived: Vec<String> = sqlx::query_scalar(
        "select (arrived_at at time zone 'utc' at time zone $2)::date::text
           from gate_visit where workspace_id = $1 and left_at is null",
    )
    .bind(&access.workspace_id)
    .bind(&here.zone)
    .fetch_all(conn)
    .await?;
    let late = arrived.iter().filter(|d| overstayed(d, &day)).count();
    Ok(Json(GateToday {
        inside,
        overstayed: i64::try_from(late).unwrap_or(i64::MAX),
        expected_today: expected,
        children_out: out,
        open_holds: holds,
        barred_attempts: barred,
        day,
    }))
}

/// Visitors on the premises, or everyone who came, searched by name, host, organisation or badge.
#[utoipa::path(
    get,
    path = "/v1/gate/visits",
    tag = "gate",
    params(
        ("q" = Option<String>, Query, description = "Part of a name, host, organisation or badge (at most 80 characters)"),
        ("show" = Option<String>, Query, description = "`inside` (the default) or `all`"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = GateVisitList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn list(
    State(state): State<AppState>,
    access: Permitted<GateView>,
    params: Params,
) -> Result<Json<GateVisitList>, AppError> {
    let query = input::visits_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = search_text(query.text("q"));
    let pattern = (!text.is_empty()).then(|| like_pattern(&text));
    let all = query.text("show") == Some("all");
    let filter = "v.workspace_id = $1 and ($2 or v.left_at is null)
        and ($3::text is null or lower(v.visitor_name) like $3 or lower(v.host_name) like $3
             or lower(v.organisation) like $3 or lower(v.badge_no) like $3)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let here = here(conn, &access.workspace_id).await?;
    let rows: Vec<VisitRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where {filter} order by v.arrived_at desc, v.id limit $5 offset $6",
        visit_select("$4")
    )))
    .bind(&access.workspace_id)
    .bind(all)
    .bind(&pattern)
    .bind(&here.zone)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from gate_visit v where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(all)
    .bind(&pattern)
    .fetch_one(conn)
    .await?;
    let visits = rows
        .into_iter()
        .map(|row| row.into_visit(&here.now.day))
        .collect();
    Ok(Json(GateVisitList { visits, total }))
}

/// Sign in a visitor who has no appointment. A badge is on one person at a time.
#[utoipa::path(
    post,
    path = "/v1/gate/visits",
    tag = "gate",
    request_body(content = Value, description = "visitorName, purpose; visitorPhone?, organisation?, hostName?, badgeNo?, idSeen?, notes?"),
    responses(
        (status = 201, body = GateVisit),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The badge is on someone who is inside", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn walk_in(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<GateVisit>), AppError> {
    let kept = input::walk_in_body(&body)?;
    let text = |name: &str| kept.text(name).unwrap_or_default().to_owned();
    let (name, host, badge) = (text("visitorName"), text("hostName"), text("badgeNo"));
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let inserted = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into gate_visit (id, workspace_id, visitor_name, visitor_phone, organisation, purpose,
                host_name, badge_no, id_seen, notes, arrived_at, arrived_by)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, {STAMP}, $11)"
    )))
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&name)
    .bind(text("visitorPhone"))
    .bind(text("organisation"))
    .bind(text("purpose"))
    .bind(&host)
    .bind(&badge)
    .bind(text("idSeen"))
    .bind(text("notes"))
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict("badge-taken", BADGE_TAKEN).into()
        } else {
            error.into()
        });
    }
    let summary = format!(
        "{name} came in{}{}.",
        if host.is_empty() {
            String::new()
        } else {
            format!(" to see {host}")
        },
        if badge.is_empty() {
            String::new()
        } else {
            format!(", badge {badge}")
        },
    );
    log_event(conn, &access, "visit.in", &summary, None).await?;
    let here = here(conn, &access.workspace_id).await?;
    let visit = model::visit(conn, &access.workspace_id, &id, &here.zone, &here.now.day).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(visit)))
}

/// Sign a visitor out. Once.
#[utoipa::path(
    post,
    path = "/v1/gate/visits/{id}/leave",
    tag = "gate",
    params(("id" = String, Path, description = "The visit")),
    request_body(content = Value, description = "notes?"),
    responses(
        (status = 200, body = GateVisit),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They have already been signed out", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn leave(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<GateVisit>, AppError> {
    record_id(&id)?;
    let kept = input::sign_out_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let left: Option<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update gate_visit set left_at = {STAMP}, left_by = $3, notes = coalesce(nullif($4, ''), notes),
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and left_at is null
          returning visitor_name, badge_no"
    )))
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(&access.user.name)
    .bind(kept.text("notes"))
    .fetch_optional(&mut *conn)
    .await?;
    let Some((name, badge)) = left else {
        let known: bool = sqlx::query_scalar(
            "select exists (select 1 from gate_visit where workspace_id = $1 and id = $2)",
        )
        .bind(&access.workspace_id)
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
        return Err(if known {
            ApiError::conflict("already-signed-out", "They have already been signed out.").into()
        } else {
            model::visit_missing()
        });
    };
    let summary = if badge.is_empty() {
        format!("{name} went out.")
    } else {
        format!("{name} went out, badge {badge} handed back.")
    };
    log_event(conn, &access, "visit.out", &summary, None).await?;
    let here = here(conn, &access.workspace_id).await?;
    let visit = model::visit(conn, &access.workspace_id, &id, &here.zone, &here.now.day).await?;
    tx.commit().await?;
    Ok(Json(visit))
}
