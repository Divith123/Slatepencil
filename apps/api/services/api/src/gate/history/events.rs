//! The security log of the gate, newest first. It is only ever read: nothing edits or deletes a
//! line of it.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::gate::{clock::ISO, input, model::GateEvent, policy::GateView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, query_object},
    state::AppState,
};

/// A page of the security log.
#[derive(Debug, Serialize, ToSchema)]
pub struct GateEventList {
    /// The lines on this page, the latest first.
    pub events: Vec<GateEvent>,
    /// How many match in all.
    pub total: i64,
}

/// The security log of the gate.
#[utoipa::path(
    get,
    path = "/v1/gate/log",
    tag = "gate",
    params(
        ("kind" = Option<String>, Query, description = "Only this kind of line, for example `release.refused`"),
        ("limit" = Option<i64>, Query, description = "1 to 100, default 50"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = GateEventList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn events(
    State(state): State<AppState>,
    access: Permitted<GateView>,
    params: Params,
) -> Result<Json<GateEventList>, AppError> {
    let query = input::log_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds { size: 50, max: 100 },
    );
    let kind = query.text("kind");
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let events = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, to_char(at, {ISO}) as at, kind, summary, actor_name from gate_event
          where workspace_id = $1 and ($2::text is null or kind = $2)
          order by seq desc limit $3 offset $4"
    )))
    .bind(&access.workspace_id)
    .bind(kind)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(
        "select count(*) from gate_event where workspace_id = $1 and ($2::text is null or kind = $2)",
    )
    .bind(&access.workspace_id)
    .bind(kind)
    .fetch_one(conn)
    .await?;
    Ok(Json(GateEventList { events, total }))
}
