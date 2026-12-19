//! Reading notices: the list and one notice.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::text::{cut_utf16, is_js_space};
use domain_institution::notices::AUDIENCES;
use persistence::tenant::TenantTx;

use super::{
    input,
    model::{self, NoticeEnvelope, NoticeList, Row},
    policy::CommunicationView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id},
    state::AppState,
};

const FILTER: &str = "n.workspace_id = $1 and ($2 or n.published_at is not null or n.created_by_id = $3)
    and ($5::text is null or n.title ilike $5 or n.body ilike $5)
    and (case $6::text
           when 'draft' then n.published_at is null
           when 'published' then n.published_at is not null and (n.expires_on is null or n.expires_on >= $4::date)
           when 'expired' then n.published_at is not null and n.expires_on < $4::date
           else true end)
    and ($7::text is null or n.audience = $7)";

/// Notices, searched, filtered and paged. Drafts are listed only for their author and for those who
/// may delete notices.
#[utoipa::path(
    get,
    path = "/v1/notices",
    tag = "notices",
    params(
        ("q" = Option<String>, Query, description = "Part of a title or message (at most 80 characters)"),
        ("status" = Option<String>, Query, description = "draft, published or expired"),
        ("audience" = Option<String>, Query, description = "staff, guardians or all"),
        ("sort" = Option<String>, Query, description = "oldest, otherwise pinned first and newest first"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = NoticeList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<CommunicationView>,
    params: Params,
) -> Result<Json<NoticeList>, AppError> {
    let query = input::query(&params, input::notices_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let words = cut_utf16(
        query
            .text("q")
            .unwrap_or_default()
            .trim_matches(is_js_space),
        80,
    );
    let pattern = (!words.is_empty()).then(|| like_pattern(&words));
    let audience = query.text("audience").filter(|a| AUDIENCES.contains(a));
    let moment = "coalesce(n.published_at, n.created_at)";
    let order = if query.text("sort") == Some("oldest") {
        format!("{moment} asc")
    } else {
        format!("n.pinned desc, {moment} desc")
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (zone, today) = model::clock(conn, &access.workspace_id).await?;
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from notice n where {FILTER} order by {order}, n.id limit $9 offset $10",
        model::columns("$8")
    )))
    .bind(&access.workspace_id)
    .bind(model::may_manage_all(&access))
    .bind(&access.member_id)
    .bind(&today)
    .bind(&pattern)
    .bind(query.text("status"))
    .bind(audience)
    .bind(&zone)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from notice n where {FILTER}"
    )))
    .bind(&access.workspace_id)
    .bind(model::may_manage_all(&access))
    .bind(&access.member_id)
    .bind(&today)
    .bind(&pattern)
    .bind(query.text("status"))
    .bind(audience)
    .fetch_one(&mut *conn)
    .await?;
    let notices = model::present(conn, &access, rows, &today).await?;
    Ok(Json(NoticeList { notices, total }))
}

/// One notice.
#[utoipa::path(
    get,
    path = "/v1/notices/{id}",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 200, body = NoticeEnvelope),
        (status = 404, description = "Not a notice of this institution, or a draft that is not theirs to see", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<CommunicationView>,
    Path(id): Path<String>,
) -> Result<Json<NoticeEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let notice = model::get(tx.conn(), &access, &id).await?;
    Ok(Json(NoticeEnvelope { notice }))
}
