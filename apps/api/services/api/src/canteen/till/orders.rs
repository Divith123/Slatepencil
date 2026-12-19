//! The counter's orders: taking one, and reading the day's.

use api_contract::ApiError;
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue},
    response::{IntoResponse, Response},
};
use domain_campus::canteen::order_problem;
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::canteen::{
    audit::events::log_event,
    model::{CanteenOrder, ORDER_SELECT, OrderRow, with_lines},
    policy::{CanteenEdit, CanteenView},
    request::form::Kept,
    request::input::{self, request_key},
    till::key::header_key,
    till::outcome::{Logged, Placement, Taken},
    till::take::take_order,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Page, PageBounds, Params},
    shared::workspace_now,
    state::AppState,
};

/// The orders of a day.
#[derive(Debug, Serialize, ToSchema)]
pub struct CanteenOrderList {
    /// The day listed.
    pub day: String,
    /// Orders, newest first.
    pub orders: Vec<CanteenOrder>,
    /// How many there are in all.
    pub total: i64,
}

/// The orders of a day, newest first, filtered by student and by whether they were refunded.
#[utoipa::path(
    get,
    path = "/v1/canteen/orders",
    tag = "canteen",
    params(
        ("day" = Option<String>, Query, description = "YYYY-MM-DD; today by default"),
        ("studentId" = Option<String>, Query, description = "One student's orders"),
        ("status" = Option<String>, Query, description = "paid or refunded"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CanteenOrderList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn list(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
    params: Params,
) -> Result<Json<CanteenOrderList>, AppError> {
    let query = input::query(&params, input::orders_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = match input::real_day(&query)? {
        Some(day) => day.to_owned(),
        None => workspace_now::today(conn, &access.workspace_id).await?,
    };
    let filter =
        "o.workspace_id = $1 and o.day = $2::date and ($3::text is null or o.student_id = $3)
        and ($4::text is null or o.status = $4)";
    let rows: Vec<OrderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ORDER_SELECT} where {filter} order by o.number desc limit $5 offset $6"
    )))
    .bind(&access.workspace_id)
    .bind(&day)
    .bind(query.text("studentId"))
    .bind(query.text("status"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from canteen_order o where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(&day)
    .bind(query.text("studentId"))
    .bind(query.text("status"))
    .fetch_one(&mut *conn)
    .await?;
    let orders = with_lines(conn, rows).await?;
    Ok(Json(CanteenOrderList { day, orders, total }))
}

fn placement_of(kept: &Kept, headers: &HeaderMap) -> Result<Placement, ApiError> {
    let lines: Vec<(String, i64)> = kept.list("lines").map_or_default(|items| {
        items
            .iter()
            .map(|line| {
                (
                    line["itemId"].as_str().unwrap_or_default().to_owned(),
                    line["qty"].as_i64().unwrap_or_default(),
                )
            })
            .collect()
    });
    let asked: Vec<(&str, i64)> = lines.iter().map(|(id, qty)| (id.as_str(), *qty)).collect();
    if let Some(problem) = order_problem(&asked) {
        return Err(ApiError::invalid(problem));
    }
    Ok(Placement {
        student_id: kept.text("studentId").unwrap_or_default().to_owned(),
        lines,
        key: header_key(headers)?.or_else(|| request_key(kept)),
    })
}

/// A sale refused for a diet leaves a line in the log, written after the rollback so the rollback
/// cannot take it too.
async fn log_refusal(state: &AppState, access: &Access, logged: &Logged) -> Result<(), AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    log_event(
        tx.conn(),
        access,
        &logged.day,
        "sale.blocked",
        &logged.summary,
        Some(&logged.student_id),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Take an order and charge the student's wallet for it, or say why not.
///
/// Everything happens in one transaction under the lock on the student's wallet: the dishes are
/// checked against the diet on record, the plan's portion is taken off, the wallet is checked
/// against its balance and daily limit, the stock is counted down, and only then are the order, its
/// lines and the charge written. A refusal (`blocked` for a diet, `declined` for money, stock or
/// the menu) is an answer, not a failure: it is a 200 and nothing of the sale is kept.
///
/// Send an `Idempotency-Key` header (or `clientRequestId` in the body) so an order sent twice is
/// taken once. A retry answers 200 with `Idempotent-Replay: true`; the same id for another order is
/// a 409.
#[utoipa::path(
    post,
    path = "/v1/canteen/orders",
    tag = "canteen",
    request_body(content = Value, description = "studentId, lines [{itemId, qty}], clientRequestId?"),
    params(("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -")),
    responses(
        (status = 200, description = "Paid, refused for a diet, or declined; or the answer to a retry", body = crate::canteen::till::outcome::CanteenOrderResult),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such student on the register", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The request id was used for another order", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn place(
    State(state): State<AppState>,
    access: Permitted<CanteenEdit>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let placement = placement_of(&input::order_body(&body)?, &headers)?;
    for _ in 0..2 {
        let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
        let day = workspace_now::today(tx.conn(), &access.workspace_id).await?;
        match take_order(tx.conn(), &access, &placement, &day).await? {
            Taken::Paid(result) => {
                if let Some(placed) = &result.order {
                    crate::ledger::order_written(tx.conn(), &access, &placed.id).await?;
                }
                tx.commit().await?;
                return Ok(Json(result).into_response());
            }
            Taken::Replay(result) => {
                tx.commit().await?;
                let mut response = Json(result).into_response();
                response
                    .headers_mut()
                    .insert("idempotent-replay", HeaderValue::from_static("true"));
                return Ok(response);
            }
            Taken::Refused(refusal) => {
                drop(tx);
                if let Some(logged) = &refusal.logged {
                    log_refusal(&state, &access, logged).await?;
                }
                return Ok(Json(refusal.result).into_response());
            }
            Taken::Raced => drop(tx),
        }
    }
    Err(ApiError::conflict(
        "idempotency-key-busy",
        "That request id is being used by another request. Try again.",
    )
    .into())
}
