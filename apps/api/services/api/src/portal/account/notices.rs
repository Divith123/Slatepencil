//! The notices addressed to guardians that are on show, for one parent.

use std::collections::HashMap;

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};

use crate::portal::model::{PortalNotice, PortalNoticeList};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    http::{Page, PageBounds, Params},
    notices::{TO_PARENT, classes_of},
    state::AppState,
};

#[derive(FromRow)]
struct Row {
    id: String,
    title: String,
    body: String,
    pinned: bool,
    published_on: Option<String>,
    expires_on: Option<String>,
    created_by_name: String,
    require_acknowledgement: bool,
    revision: i32,
}

/// The notices addressed to this parent that are on show, pinned first and newest first.
///
/// A family whose children have all left stops getting the institution's notices.
pub(in crate::portal) async fn page_of(
    conn: &mut PgConnection,
    parent: &Parent,
    page: Page,
) -> Result<PortalNoticeList, AppError> {
    let (zone, today): (String, String) = sqlx::query_as(
        "select case when exists (select 1 from pg_timezone_names z where z.name = w.timezone) then w.timezone else 'UTC' end,
                (now() at time zone case when exists (select 1 from pg_timezone_names z where z.name = w.timezone)
                                         then w.timezone else 'UTC' end)::date::text
           from workspace w where w.id = $1",
    )
    .bind(&parent.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    let Some(classes) = classes_of(parent) else {
        return Ok(PortalNoticeList {
            notices: Vec::new(),
            total: 0,
        });
    };
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select n.id, n.title, n.body, n.pinned, n.expires_on::text as expires_on, n.created_by_name,
                n.require_acknowledgement, n.revision,
                (((n.published_at at time zone 'UTC') at time zone $4)::date)::text as published_on
           from notice n where {TO_PARENT}
          order by n.pinned desc, n.published_at desc, n.id limit $5 offset $6"
    )))
    .bind(&parent.workspace_id)
    .bind(&today)
    .bind(&classes)
    .bind(&zone)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from notice n where {TO_PARENT}"
    )))
    .bind(&parent.workspace_id)
    .bind(&today)
    .bind(&classes)
    .fetch_one(&mut *conn)
    .await?;
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let confirmed: Vec<(String, Option<i32>)> = sqlx::query_as(
        "select notice_id, acknowledged_revision from notice_receipt where user_id = $1 and notice_id = any($2)",
    )
    .bind(&parent.user.id)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let confirmed: HashMap<String, i32> = confirmed
        .into_iter()
        .map(|(id, revision)| (id, revision.unwrap_or(0)))
        .collect();
    let notices = rows
        .into_iter()
        .map(|row| {
            let seen = confirmed.get(&row.id).copied().unwrap_or(0);
            PortalNotice {
                published_on: row.published_on.unwrap_or_else(|| today.clone()),
                acknowledged: seen >= row.revision,
                acknowledged_earlier: seen > 0 && seen < row.revision,
                id: row.id,
                title: row.title,
                body: row.body,
                pinned: row.pinned,
                expires_on: row.expires_on,
                posted_by: row.created_by_name,
                require_acknowledgement: row.require_acknowledgement,
            }
        })
        .collect();
    Ok(PortalNoticeList { notices, total })
}

/// Notices addressed to guardians, newest first, pinned on top.
#[utoipa::path(
    get,
    path = "/v1/portal/notices",
    tag = "portal",
    params(
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = PortalNoticeList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn list(
    State(state): State<AppState>,
    parent: Parent,
    params: Params,
) -> Result<Json<PortalNoticeList>, AppError> {
    let page = Page::validated(&params, PageBounds::default())?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    Ok(Json(page_of(tx.conn(), &parent, page).await?))
}
