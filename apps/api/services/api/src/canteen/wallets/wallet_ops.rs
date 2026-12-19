//! What only someone trusted with money may do to a wallet: refund an order, correct a balance, set
//! a daily limit.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::canteen::{balance_after, delta_fits};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::canteen::{
    audit::events::log_event,
    model::{CanteenOrder, find_student, order},
    policy::WalletsEdit,
    request::input,
    wallets::wallet::{Movement, lock_wallet, post_movement},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Field, JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// A balance after a correction.
#[derive(Debug, Serialize, ToSchema)]
pub struct WalletBalance {
    /// What the wallet holds now (minor units).
    pub balance: i64,
}

/// A student's daily limit after it was set.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WalletLimit {
    /// The most that may be spent in a day (minor units), or none.
    pub daily_limit: Option<i64>,
}

/// Puts the portions of a refunded order back on the shelf, dishes that are counted only.
async fn restock(
    conn: &mut PgConnection,
    workspace: &str,
    order_id: &str,
) -> Result<(), sqlx::Error> {
    let lines: Vec<(String, i32)> = sqlx::query_as(
        "select item_id, qty from canteen_order_line
          where order_id = $1 and item_id is not null order by item_id",
    )
    .bind(order_id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<&str> = lines.iter().map(|(id, _)| id.as_str()).collect();
    let counted: Vec<String> = sqlx::query_scalar(
        "select id from canteen_item
          where workspace_id = $1 and id = any($2) and stock is not null order by id",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    for id in counted {
        let back = lines
            .iter()
            .find(|(item, _)| *item == id)
            .map_or(0, |(_, qty)| *qty);
        sqlx::query(
            "update canteen_item set stock = stock + $2, updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(&id)
        .bind(back)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Give an order back in full: the money returns to the wallet, the plan's portion it used is free
/// again, and, unless the food was served, the portions go back on the shelf. An order is refunded
/// once.
///
/// The order is marked refunded by a conditional update under the wallet's lock, so two people
/// pressing refund at once cannot both give the money back.
#[utoipa::path(
    post,
    path = "/v1/wallets/orders/{id}/refund",
    tag = "canteen",
    params(("id" = String, Path, description = "The order")),
    request_body(content = Value, description = "reason; restock? (on unless the food was served)"),
    responses(
        (status = 200, body = CanteenOrder),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The order was refunded already", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn refund(
    State(state): State<AppState>,
    access: Permitted<WalletsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CanteenOrder>, AppError> {
    record_id(&id)?;
    let kept = input::refund_body(&body)?;
    let reason = kept.text("reason").unwrap_or_default();
    let keep_stock =
        !matches!(kept.field("restock"), Field::Set(v) if *v == serde_json::Value::Bool(false));
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let found = order(conn, workspace, &id).await?;
    let student_id = found.student_id.clone().ok_or_else(|| {
        ApiError::conflict(
            "order-orphaned",
            "That order is no longer tied to anyone's wallet.",
        )
    })?;
    let day = workspace_now::today(conn, workspace).await?;
    let wallet = lock_wallet(conn, workspace, &student_id).await?;
    let done = sqlx::query(
        "update canteen_order set status = 'refunded', refunded_at = now() at time zone 'utc',
                refunded_by = $2, refunded_by_name = $3, refund_reason = $4, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'paid'",
    )
    .bind(&id)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .bind(reason)
    .execute(&mut *conn)
    .await?;
    if done.rows_affected() == 0 {
        return Err(
            ApiError::conflict("already-refunded", "That order was refunded already.").into(),
        );
    }
    if found.total > 0 {
        let note = format!("Order {} refunded", found.number);
        post_movement(
            conn,
            &access,
            &wallet,
            &Movement {
                day: &day,
                kind: "refund",
                delta: found.total,
                order_id: Some(&id),
                note: &note,
                ..Movement::default()
            },
        )
        .await?;
    }
    sqlx::query("delete from canteen_cover where order_id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    if keep_stock {
        restock(conn, workspace, &id).await?;
    }
    log_event(
        conn,
        &access,
        &day,
        "order.refunded",
        &format!(
            "Order {} for {} was refunded. Reason: {reason}",
            found.number, found.student_name
        ),
        Some(&student_id),
    )
    .await?;
    let refunded = order(conn, workspace, &id).await?;
    crate::ledger::order_written(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(refunded))
}

/// Correct a balance, up or down, with the reason kept on the line.
///
/// The correction is a new line in the ledger; nothing already written is changed.
#[utoipa::path(
    post,
    path = "/v1/wallets/adjustments",
    tag = "canteen",
    request_body(content = Value, description = "studentId, delta (minor units, not nothing), reason"),
    responses(
        (status = 201, body = WalletBalance),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The wallet could not hold the result", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn adjust(
    State(state): State<AppState>,
    access: Permitted<WalletsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<WalletBalance>), AppError> {
    let kept = input::adjust_body(&body)?;
    let delta = kept.whole("delta").unwrap_or_default();
    if !delta_fits("adjustment", delta) {
        return Err(ApiError::invalid("Give an amount other than nothing.").into());
    }
    let reason = kept.text("reason").unwrap_or_default();
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let student = find_student(conn, workspace, kept.text("studentId").unwrap_or_default()).await?;
    let day = workspace_now::today(conn, workspace).await?;
    let wallet = lock_wallet(conn, workspace, &student.id).await?;
    if balance_after(wallet.balance, delta).is_none() {
        return Err(ApiError::conflict(
            "wallet-bounds",
            if delta < 0 {
                "The wallet does not hold that much to take out."
            } else {
                "That would put the wallet over what it can hold."
            },
        )
        .into());
    }
    let moved = post_movement(
        conn,
        &access,
        &wallet,
        &Movement {
            day: &day,
            kind: "adjustment",
            delta,
            note: reason,
            ..Movement::default()
        },
    )
    .await?;
    log_event(
        conn,
        &access,
        &day,
        "wallet.adjusted",
        &format!(
            "The wallet of {} was {}. Reason: {reason}",
            student.name,
            if delta > 0 { "credited" } else { "debited" }
        ),
        Some(&student.id),
    )
    .await?;
    crate::ledger::wallet_line_written(conn, &access, &moved.id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(WalletBalance {
            balance: moved.balance,
        }),
    ))
}

/// Set, or remove, the most a student may spend in a day.
#[utoipa::path(
    put,
    path = "/v1/wallets/{studentId}/limit",
    tag = "canteen",
    params(("studentId" = String, Path, description = "The student")),
    request_body(content = Value, description = "limit? (minor units; left out or null removes the limit)"),
    responses(
        (status = 200, body = WalletLimit),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn set_limit(
    State(state): State<AppState>,
    access: Permitted<WalletsEdit>,
    Path(student_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<WalletLimit>, AppError> {
    record_id(&student_id)?;
    let limit = input::limit_body(&body)?.whole("limit");
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let student = find_student(conn, workspace, &student_id).await?;
    let day = workspace_now::today(conn, workspace).await?;
    let wallet = lock_wallet(conn, workspace, &student.id).await?;
    sqlx::query(
        "update canteen_wallet set daily_limit = $2, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&wallet.id)
    .bind(limit)
    .execute(&mut *conn)
    .await?;
    log_event(
        conn,
        &access,
        &day,
        "wallet.limit",
        &if limit.is_none() {
            format!("The daily limit of {} was removed.", student.name)
        } else {
            format!("A daily limit was set for {}.", student.name)
        },
        Some(&student.id),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(WalletLimit { daily_limit: limit }))
}
