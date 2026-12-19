//! Writing a sold order: its number, its lines, the plan's portions it used and the charge.

use domain_campus::canteen::PricedOrder;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::canteen::{
    model::{Student, order},
    till::key,
    till::outcome::{CanteenOrderResult, Placement, Taken},
    till::take::OPERATION,
    wallets::wallet::{Movement, WalletRow, post_movement},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Access,
};

/// Writes the lines of the order, and marks the plan's portions they used.
async fn insert_lines(
    conn: &mut PgConnection,
    workspace: &str,
    student: &Student,
    order_id: &str,
    priced: &PricedOrder,
    day: &str,
) -> Result<(), sqlx::Error> {
    for line in &priced.lines {
        sqlx::query(
            "insert into canteen_order_line (id, order_id, item_id, name, slot, unit_price, qty, covered_qty, line_total)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(order_id)
        .bind(&line.line.item_id)
        .bind(&line.line.name)
        .bind(&line.line.slot)
        .bind(line.line.unit_price)
        .bind(i32::try_from(line.line.qty).unwrap_or(i32::MAX))
        .bind(i32::try_from(line.covered_qty).unwrap_or(0))
        .bind(line.line_total)
        .execute(&mut *conn)
        .await?;
        if let (1, Some(enrolment)) = (line.covered_qty, &line.enrolment_id) {
            sqlx::query(
                "insert into canteen_cover (id, workspace_id, student_id, day, slot, enrolment_id, order_id)
                 values ($1, $2, $3, $4::date, $5, $6, $7)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace)
            .bind(&student.id)
            .bind(day)
            .bind(&line.line.slot)
            .bind(enrolment)
            .bind(order_id)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// Remembers what the request id stood for. `true` when another request with the same id won the
/// race to remember it.
async fn remember_key(
    conn: &mut PgConnection,
    workspace: &str,
    placement: &Placement,
    order_id: &str,
) -> Result<bool, AppError> {
    let Some(key) = placement.key.as_deref() else {
        return Ok(false);
    };
    let remembered = key::remember(
        conn,
        workspace,
        OPERATION,
        key,
        &placement.content(),
        ("canteen_order", order_id),
    )
    .await;
    match remembered {
        Ok(()) => Ok(false),
        Err(e) if is_unique_violation(&e) => Ok(true),
        Err(e) => Err(e.into()),
    }
}

/// Writes the order, its lines and the charge, and counts the order into the institution's numbers.
pub(in crate::canteen) async fn write_order(
    conn: &mut PgConnection,
    access: &Access,
    placement: &Placement,
    student: &Student,
    wallet: &WalletRow,
    priced: &PricedOrder,
    day: &str,
) -> Result<Taken, AppError> {
    let workspace = access.workspace_id.as_str();
    let number: i32 = sqlx::query_scalar(
        "insert into canteen_order_counter (workspace_id, last) values ($1, 1)
         on conflict (workspace_id) do update set last = canteen_order_counter.last + 1
         returning last",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let order_id = Uuid::new_v4().to_string();
    let inserted = sqlx::query(
        "insert into canteen_order (id, workspace_id, number, student_id, student_name, admission_number,
                                    class_name, day, at, total, status, client_request_id, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8::date, now() at time zone 'utc', $9, 'paid', $10, $11, $12)",
    )
    .bind(&order_id)
    .bind(workspace)
    .bind(number)
    .bind(&student.id)
    .bind(&student.name)
    .bind(&student.admission_number)
    .bind(&student.class_name)
    .bind(day)
    .bind(priced.total)
    .bind(placement.key.as_deref())
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    match inserted {
        Ok(_) => {}
        Err(e) if placement.key.is_some() && is_unique_violation(&e) => return Ok(Taken::Raced),
        Err(e) => return Err(e.into()),
    }
    if remember_key(conn, workspace, placement, &order_id).await? {
        return Ok(Taken::Raced);
    }
    insert_lines(conn, workspace, student, &order_id, priced, day).await?;
    let balance = if priced.total > 0 {
        let note = format!("Order {number}");
        post_movement(
            conn,
            access,
            wallet,
            &Movement {
                day,
                kind: "purchase",
                delta: -priced.total,
                order_id: Some(&order_id),
                note: &note,
                ..Movement::default()
            },
        )
        .await?
        .balance
    } else {
        wallet.balance
    };
    Ok(Taken::Paid(CanteenOrderResult {
        outcome: "paid",
        message: format!("Order {number} taken."),
        order: Some(order(conn, workspace, &order_id).await?),
        balance: Some(balance),
        blocks: Vec::new(),
        reason: None,
        amount: None,
    }))
}
