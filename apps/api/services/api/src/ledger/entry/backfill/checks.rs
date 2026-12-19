//! After a backfill, and in every test of the books: do the books agree with the fee desk and the
//! wallets?

use domain_finance::ledger::Slot;
use persistence::ledger;
use sqlx::PgConnection;

use crate::{error::AppError, ledger::Books};

/// The books against the tables they follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checks {
    /// What the books say students owe.
    pub receivable_in_books: i64,
    /// What the fee desk says students owe: billed after concessions, less received (voided
    /// receipts excluded), as `GET /v1/fees/summary` works it out.
    pub receivable_at_fee_desk: i64,
    /// What the books say the canteen holds for students.
    pub wallets_in_books: i64,
    /// What the wallets say they hold.
    pub wallets_in_tables: i64,
    /// Whether every entry balanced and the trial balance's columns agree.
    pub trial_balanced: bool,
}

impl Checks {
    /// Whether the books agree with the tables.
    ///
    /// ```
    /// use api::ledger::entry::backfill::Checks;
    ///
    /// let agree = Checks {
    ///     receivable_in_books: 5,
    ///     receivable_at_fee_desk: 5,
    ///     wallets_in_books: 7,
    ///     wallets_in_tables: 7,
    ///     trial_balanced: true,
    /// };
    /// assert!(agree.agree());
    /// assert!(!Checks { wallets_in_books: 8, ..agree }.agree());
    /// ```
    #[must_use]
    pub const fn agree(&self) -> bool {
        self.receivable_in_books == self.receivable_at_fee_desk
            && self.wallets_in_books == self.wallets_in_tables
            && self.trial_balanced
    }
}

/// Compares the books with the fee desk and the wallets. The transaction must be bound to
/// `workspace`.
///
/// # Errors
///
/// The database error.
pub async fn checks(conn: &mut PgConnection, workspace: &str) -> Result<Checks, AppError> {
    let books = Books::open_as(conn, workspace, crate::ledger::SYSTEM).await?;
    let held = ledger::balances(conn, workspace, None).await?;
    let net_debit = |slot: Slot| {
        books
            .chart()
            .account(slot)
            .map_or(0, |id| held.get(id, books.chart().currency()).net_debit())
    };
    let trial = ledger::trial_balance(conn, workspace, None).await?;
    let receivable_at_fee_desk: i64 = sqlx::query_scalar(
        "select (coalesce((select sum(amount - discount) from fee_charge where workspace_id = $1), 0)
               - coalesce((select sum(l.amount)
                             from fee_payment_line l
                             join fee_payment p on p.id = l.payment_id
                             join fee_charge c on c.id = l.charge_id
                            where p.workspace_id = $1 and p.voided_at is null), 0))::int8",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let wallets_in_tables: i64 = sqlx::query_scalar(
        "select coalesce(sum(balance), 0)::int8 from canteen_wallet where workspace_id = $1",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await?;
    Ok(Checks {
        receivable_in_books: net_debit(Slot::Receivable),
        receivable_at_fee_desk,
        wallets_in_books: -net_debit(Slot::CanteenWallet),
        wallets_in_tables,
        trial_balanced: trial.is_balanced(),
    })
}
