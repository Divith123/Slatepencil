//! A student's wallet: the one lock every movement of their money starts from, and the one place
//! money moves.
//!
//! A wallet's balance is what its ledger adds up to. Every change to the balance is made together
//! with a new line in `canteen_ledger`, under the lock on the wallet; a line is never updated or
//! deleted, so a mistake is corrected by another line, and the whole history stays readable.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_campus::canteen::{balance_after, delta_fits};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{error::AppError, extract::access::Access};

/// A wallet held under the lock, with what it held when the lock was taken.
#[derive(Debug, Clone)]
pub(in crate::canteen) struct WalletRow {
    pub(in crate::canteen) id: String,
    pub(in crate::canteen) balance: i64,
    pub(in crate::canteen) daily_limit: Option<i64>,
}

/// Takes the lock every movement of a student's money starts from, making the wallet first if there
/// is none. Every order, top-up, refund, plan and correction holds this row until it commits, so
/// two of them for one student run one after the other, whichever order they arrived in, and the
/// balance each one reads is the balance the one before it left. Every path takes this lock before
/// any other, which is what keeps two requests from waiting on each other.
pub(in crate::canteen) async fn lock_wallet(
    conn: &mut PgConnection,
    workspace: &str,
    student_id: &str,
) -> Result<WalletRow, AppError> {
    sqlx::query(
        "insert into canteen_wallet (id, workspace_id, student_id) values ($1, $2, $3)
         on conflict (workspace_id, student_id) do nothing",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(student_id)
    .execute(&mut *conn)
    .await?;
    let id: String = sqlx::query_scalar(
        "select id from canteen_wallet where workspace_id = $1 and student_id = $2 for update",
    )
    .bind(workspace)
    .bind(student_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::conflict("wallet-unavailable", "The wallet could not be opened."))?;
    let (balance, daily_limit): (i64, Option<i64>) =
        sqlx::query_as("select balance, daily_limit from canteen_wallet where id = $1")
            .bind(&id)
            .fetch_one(conn)
            .await?;
    Ok(WalletRow {
        id,
        balance,
        daily_limit,
    })
}

/// A movement of money in a locked wallet.
#[derive(Debug, Default)]
pub(in crate::canteen) struct Movement<'a> {
    /// The institution's day, from the same read of the clock as the rest of the request.
    pub(in crate::canteen) day: &'a str,
    /// `topup`, `purchase`, `refund`, `plan` or `adjustment`.
    pub(in crate::canteen) kind: &'a str,
    /// Minor units; negative takes money out.
    pub(in crate::canteen) delta: i64,
    pub(in crate::canteen) order_id: Option<&'a str>,
    pub(in crate::canteen) enrolment_id: Option<&'a str>,
    pub(in crate::canteen) method: Option<&'a str>,
    pub(in crate::canteen) reference: &'a str,
    pub(in crate::canteen) note: &'a str,
    pub(in crate::canteen) client_request_id: Option<&'a str>,
}

/// The line a movement wrote, and what the wallet holds after it.
#[derive(Debug)]
pub(in crate::canteen) struct Posted {
    pub(in crate::canteen) id: String,
    pub(in crate::canteen) balance: i64,
}

/// Moves money in a locked wallet and writes the line that says so, as one step. The balance is
/// changed only if it is still what was read under the lock, and the movement is refused if it
/// would leave the balance below nothing or over its cap. The ledger line carries the balance that
/// results, so the chain can be checked later against the wallet and against itself.
pub(in crate::canteen) async fn post_movement(
    conn: &mut PgConnection,
    access: &Access,
    wallet: &WalletRow,
    movement: &Movement<'_>,
) -> Result<Posted, AppError> {
    let next = balance_after(wallet.balance, movement.delta);
    let Some(next) = next.filter(|_| delta_fits(movement.kind, movement.delta)) else {
        return Err(ApiError::conflict(
            "wallet-bounds",
            "That would take the wallet below nothing or over what it can hold.",
        )
        .into());
    };
    let moved = sqlx::query(
        "update canteen_wallet set balance = $3, updated_at = now() at time zone 'utc'
          where id = $1 and balance = $2",
    )
    .bind(&wallet.id)
    .bind(wallet.balance)
    .bind(next)
    .execute(&mut *conn)
    .await?;
    if moved.rows_affected() != 1 {
        return Err(ApiError::conflict(
            "wallet-changed",
            "The wallet changed while this was being done.",
        )
        .into());
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into canteen_ledger (id, workspace_id, wallet_id, day, at, kind, delta, balance_after,
                                     order_id, enrolment_id, method, reference, note, client_request_id,
                                     actor_id, actor_name)
         values ($1, $2, $3, $4::date, now() at time zone 'utc', $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&wallet.id)
    .bind(movement.day)
    .bind(movement.kind)
    .bind(movement.delta)
    .bind(next)
    .bind(movement.order_id)
    .bind(movement.enrolment_id)
    .bind(movement.method)
    .bind(movement.reference)
    .bind(movement.note)
    .bind(movement.client_request_id)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(Posted { id, balance: next })
}

/// What students have spent on a day and not had refunded; it is what a daily limit counts.
pub(in crate::canteen) async fn spent_on(
    conn: &mut PgConnection,
    workspace: &str,
    students: &[String],
    day: &str,
) -> Result<HashMap<String, i64>, AppError> {
    if students.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "select student_id, coalesce(sum(total), 0)::bigint
           from canteen_order
          where workspace_id = $1 and day = $2::date and status = 'paid' and student_id = any($3)
          group by student_id",
    )
    .bind(workspace)
    .bind(day)
    .bind(students)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().collect())
}
