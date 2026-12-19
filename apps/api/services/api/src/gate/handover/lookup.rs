//! What the officer reads before handing a child over: who they are and who may collect them.

use std::collections::HashMap;

use axum::{Json, extract::State};
use domain_campus::gate::{GATE_LIMITS, authorised_now, bars_now};
use domain_core::calendar::Moment;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::gate::{
    clock::{ISO, here},
    custody::grants::{GrantRow, permissions_of},
    handover::release_model::{GateAuthorised, GateLookup, GateOut, GateRelease, releases},
    handover::students::{Found, find_active},
    input,
    policy::{GateEdit, GateView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object, search_text},
    state::AppState,
};

/// The children a search found.
#[derive(Debug, Serialize, ToSchema)]
pub struct GateLookupList {
    /// At most eight children, with who may collect each now.
    pub children: Vec<GateLookup>,
}

/// The holds waiting for a supervisor, or what was handed over today.
#[derive(Debug, Serialize, ToSchema)]
pub struct GateReleaseList {
    /// At most 200, oldest hold first or latest handover first.
    pub releases: Vec<GateRelease>,
}

#[derive(FromRow)]
struct TodayRow {
    student_id: String,
    outcome: String,
    released_to: String,
    at: String,
    back: bool,
}

/// What the officer reads for one child: who has them out, whether a hold waits, and who may and
/// may not collect them now.
fn lookup_of(child: &Found, rows: &[GrantRow], mine: &[&TodayRow], now: &Moment) -> GateLookup {
    let grants: Vec<_> = rows.iter().map(GrantRow::grant).collect();
    let mut barred: Vec<String> = Vec::new();
    for bar in bars_now(&grants, now) {
        if !barred.contains(&bar.person_name) {
            barred.push(bar.person_name.clone());
        }
    }
    GateLookup {
        student_id: child.id.clone(),
        name: child.name(),
        admission_number: child.admission_number.clone().unwrap_or_default(),
        class_name: child.class_name.clone().unwrap_or_default(),
        out: mine
            .iter()
            .find(|r| r.outcome == "released" && !r.back)
            .map(|r| GateOut {
                to: r.released_to.clone(),
                at: r.at.clone(),
            }),
        hold_open: mine.iter().any(|r| r.outcome == "held"),
        authorised_now: authorised_now(&grants, now)
            .into_iter()
            .map(|grant| {
                let row = rows.iter().find(|r| r.id == grant.id);
                GateAuthorised {
                    grant_id: grant.id.clone(),
                    name: grant.person_name.clone(),
                    relation: row.map_or_default(|r| r.relation.clone()),
                    phone: row.map_or_default(|r| r.phone.clone()),
                    id_hint: row.map_or_default(|r| r.id_hint.clone()),
                    until_time: grant.window.until_time.clone(),
                }
            })
            .collect(),
        barred_now: barred,
    }
}

/// Find a child and see who may collect them now. A search must have a few letters, and answers
/// with a handful of children at most, so the gate cannot be used to browse the register. It reads
/// nothing about a child but what a handover needs: a name, a number to tell two of the same name
/// apart, and a class.
#[utoipa::path(
    get,
    path = "/v1/gate/pickup/lookup",
    tag = "gate",
    params(("q" = String, Query, description = "A name or admission number (at least two letters, at most 80 characters)")),
    responses(
        (status = 200, body = GateLookupList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn lookup(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    params: Params,
) -> Result<Json<GateLookupList>, AppError> {
    let query = input::lookup_query(&query_object(&params))?;
    let text = search_text(query.text("q"));
    if text.encode_utf16().count() < GATE_LIMITS.lookup_min {
        return Ok(Json(GateLookupList {
            children: Vec::new(),
        }));
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let now = here(conn, &access.workspace_id).await?.now;
    let found = find_active(conn, &access.workspace_id, &text, GATE_LIMITS.lookup_max).await?;
    if found.is_empty() {
        return Ok(Json(GateLookupList {
            children: Vec::new(),
        }));
    }
    let ids: Vec<String> = found.iter().map(|c| c.id.clone()).collect();
    let permissions = permissions_of(conn, &access.workspace_id, &ids).await?;
    let today: Vec<TodayRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select student_id, outcome, released_to, to_char(at, {ISO}) as at, returned_at is not null as back
           from gate_release
          where workspace_id = $1 and day = $2::date and student_id = any($3)
          order by seq"
    )))
    .bind(&access.workspace_id)
    .bind(&now.day)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mut by_child: HashMap<&str, Vec<&TodayRow>> = HashMap::new();
    for row in &today {
        by_child.entry(&row.student_id).or_default().push(row);
    }
    let children = found
        .iter()
        .map(|child| {
            let rows = permissions.get(&child.id).map_or(&[][..], Vec::as_slice);
            let mine = by_child
                .get(child.id.as_str())
                .map_or(&[][..], Vec::as_slice);
            lookup_of(child, rows, mine, &now)
        })
        .collect();
    Ok(Json(GateLookupList { children }))
}

/// The holds waiting for a supervisor, or what was handed over today.
#[utoipa::path(
    get,
    path = "/v1/gate/releases",
    tag = "gate",
    params(("show" = Option<String>, Query, description = "`today` for everything that happened today; anything else for the open holds")),
    responses(
        (status = 200, body = GateReleaseList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn releases_list(
    State(state): State<AppState>,
    access: Permitted<GateView>,
    params: Params,
) -> Result<Json<GateReleaseList>, AppError> {
    let open = params.get("show") != Some("today");
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = here(conn, &access.workspace_id).await?.now.day;
    let releases = releases(conn, &access.workspace_id, open, &day).await?;
    Ok(Json(GateReleaseList { releases }))
}
