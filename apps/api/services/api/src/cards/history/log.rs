//! The log of the cards: issued, withdrawn, printed, changed.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::cards::{input, model::ISO, policy::CardsView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params},
    state::AppState,
};

/// A line of the cards' log.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CardEvent {
    /// The line.
    pub id: String,
    /// When it was written.
    pub at: String,
    /// What kind of event.
    pub kind: String,
    /// What happened, in a sentence.
    pub summary: String,
    /// Who did it.
    pub actor_name: String,
}

/// A page of the cards' log.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardEventList {
    /// Events, newest first.
    pub events: Vec<CardEvent>,
    /// How many match in all.
    pub total: i64,
}

/// The log of the cards, newest first. It is only ever read: nothing edits or deletes a line of it.
#[utoipa::path(
    get,
    path = "/v1/cards/log",
    tag = "cards",
    params(
        ("kind" = Option<String>, Query, description = "One kind of event"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CardEventList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn log(
    State(state): State<AppState>,
    access: Permitted<CardsView>,
    params: Params,
) -> Result<Json<CardEventList>, AppError> {
    let query = input::query(&params, input::log_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let events = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, to_char(at, {ISO}) as at, kind, summary, actor_name from card_event
          where workspace_id = $1 and ($2::text is null or kind = $2)
          order by seq desc limit $3 offset $4"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("kind"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(
        "select count(*) from card_event where workspace_id = $1 and ($2::text is null or kind = $2)",
    )
    .bind(&access.workspace_id)
    .bind(query.text("kind"))
    .fetch_one(conn)
    .await?;
    Ok(Json(CardEventList { events, total }))
}
