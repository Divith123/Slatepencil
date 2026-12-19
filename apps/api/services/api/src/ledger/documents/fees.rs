//! Receipts, voids and refunds in the books.
//!
//! A receipt posts once, under `fee.payment:<id>`: the cash box or the bank takes the money, the
//! student's debt lets it go. Voiding it posts the mirror of that entry under `fee.void:<id>`, so the
//! debt comes back and the first entry stays as it was. An approved refund posts under
//! `fee.refund:<id>`: the money leaves the account it came in through, and the debt is not reopened
//! (the fee desk does not reopen it either).

use domain_core::money::receipt_label;
use domain_finance::ledger::{JournalId, Net, ReversalDraft, reverse};
use persistence::ledger::{self, Posted};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ledger::{
    entry::books::Books,
    entry::draft::{Fact, memo, post_once},
};
use crate::{accounting::events::local_day, error::AppError, extract::access::Access};

const POLICY: &str = "fees.v1";

/// A receipt as the books need it.
#[derive(Debug, sqlx::FromRow)]
pub(in crate::ledger) struct PaymentRow {
    pub(in crate::ledger) id: String,
    amount: i64,
    method: String,
    paid_on: String,
    receipt_number: i32,
    received_by_id: Option<String>,
    pub(in crate::ledger) voided: bool,
    voided_day: Option<String>,
}

pub(in crate::ledger) async fn payments(
    conn: &mut PgConnection,
    workspace: &str,
    ids: &[String],
) -> Result<Vec<PaymentRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id, p.amount, p.method, p.paid_on::text as paid_on, p.receipt_number, p.received_by_id,
                (p.voided_at is not null) as voided,
                case when p.voided_at is not null then {day} end as voided_day
           from fee_payment p join workspace w on w.id = p.workspace_id
          where p.workspace_id = $1 and p.id = any($2) order by p.id",
        day = local_day("p.voided_at")
    )))
    .bind(workspace)
    .bind(ids)
    .fetch_all(conn)
    .await
}

/// Posts a receipt. A receipt posted before is found again, not posted twice.
pub(in crate::ledger) async fn post_payment(
    conn: &mut PgConnection,
    books: &Books,
    row: &PaymentRow,
) -> Result<Option<Posted>, AppError> {
    let fact = Fact {
        kind: "fee.payment",
        id: &row.id,
        key: format!("fee.payment:{}", row.id),
        date: &row.paid_on,
        memo: memo(&format!(
            "Receipt {}",
            receipt_label(i64::from(row.receipt_number))
        )),
        approval: None,
        actor: row.received_by_id.as_deref(),
        policy: POLICY,
    };
    post_once(conn, books, &fact, &Net::payment(&row.method, row.amount)).await
}

/// Posts the mirror of a receipt's entry. The receipt's own entry is posted first if it never was
/// (a receipt taken before the books were kept), and a receipt whose entry was already corrected by
/// hand is left alone.
pub(in crate::ledger) async fn post_void(
    conn: &mut PgConnection,
    books: &Books,
    row: &PaymentRow,
) -> Result<Option<Posted>, AppError> {
    let Some(original) = post_payment(conn, books, row).await? else {
        return Ok(None);
    };
    let workspace = books.workspace.as_str();
    if ledger::reversed_by(conn, workspace, &original.journal_id)
        .await?
        .is_some()
    {
        return Ok(None);
    }
    let stored = ledger::journal(conn, workspace, &original.journal_id)
        .await?
        .ok_or(persistence::ledger::PostError::Corrupt {
            journal_id: original.journal_id.clone(),
        })?;
    let undo = reverse(
        &stored.journal,
        ReversalDraft {
            id: JournalId::parse(&Uuid::new_v4().to_string())?,
            ledger_date: row
                .voided_day
                .clone()
                .unwrap_or_else(|| books.today.clone()),
            idempotency_key: format!("fee.void:{}", row.id),
            actor: books.actor.clone(),
            approval: None,
            policy_version: POLICY.to_owned(),
            memo: memo(&format!(
                "Receipt {} voided",
                receipt_label(i64::from(row.receipt_number))
            )),
        },
    )?;
    Ok(Some(ledger::post(conn, &undo).await?))
}

/// A receipt was recorded: the books take the money.
///
/// Call it as the last step before the commit.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub async fn payment_recorded(
    conn: &mut PgConnection,
    access: &Access,
    payment_id: &str,
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    for row in payments(conn, &books.workspace, &[payment_id.to_owned()]).await? {
        post_payment(conn, &books, &row).await?;
    }
    Ok(())
}

/// A receipt was voided: the books give the money back to the debt.
///
/// Call it as the last step before the commit.
///
/// # Errors
///
/// As [`payment_recorded`].
pub async fn payment_voided(
    conn: &mut PgConnection,
    access: &Access,
    payment_id: &str,
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    for row in payments(conn, &books.workspace, &[payment_id.to_owned()]).await? {
        if row.voided {
            post_void(conn, &books, &row).await?;
        }
    }
    Ok(())
}

/// An approved refund as the books need it.
#[derive(Debug, sqlx::FromRow)]
pub(in crate::ledger) struct RefundRow {
    pub(in crate::ledger) id: String,
    amount: i64,
    method: String,
    receipt_number: i32,
    decided_by_id: Option<String>,
    day: String,
}

pub(in crate::ledger) async fn refunds(
    conn: &mut PgConnection,
    workspace: &str,
    ids: &[String],
) -> Result<Vec<RefundRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.id, r.amount, p.method, p.receipt_number, r.decided_by_id, {day} as day
           from fee_refund r
           join fee_payment p on p.id = r.payment_id
           join workspace w on w.id = r.workspace_id
          where r.workspace_id = $1 and r.id = any($2) and r.status = 'approved' and r.decided_at is not null
          order by r.id",
        day = local_day("r.decided_at")
    )))
    .bind(workspace)
    .bind(ids)
    .fetch_all(conn)
    .await
}

pub(in crate::ledger) async fn post_refund(
    conn: &mut PgConnection,
    books: &Books,
    row: &RefundRow,
) -> Result<Option<Posted>, AppError> {
    let fact = Fact {
        kind: "fee.refund",
        id: &row.id,
        key: format!("fee.refund:{}", row.id),
        date: &row.day,
        memo: memo(&format!(
            "Refund of {}",
            receipt_label(i64::from(row.receipt_number))
        )),
        approval: Some(&row.id),
        actor: row.decided_by_id.as_deref(),
        policy: POLICY,
    };
    post_once(conn, books, &fact, &Net::refund(&row.method, row.amount)).await
}

/// A refund was approved: the money leaves the books.
///
/// Call it as the last step before the commit.
///
/// # Errors
///
/// As [`payment_recorded`].
pub async fn refund_approved(
    conn: &mut PgConnection,
    access: &Access,
    refund_id: &str,
) -> Result<(), AppError> {
    let books = Books::open(conn, access).await?;
    for row in refunds(conn, &books.workspace, &[refund_id.to_owned()]).await? {
        post_refund(conn, &books, &row).await?;
    }
    Ok(())
}
