//! What the ledger routes answer with.

use serde::Serialize;
use utoipa::ToSchema;

/// An account of the chart.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerAccount {
    /// The account.
    pub id: String,
    /// The code people know it by, unique in the institution.
    pub code: String,
    /// What it is called.
    pub name: String,
    /// `asset`, `liability`, `equity`, `income` or `expense`.
    pub kind: String,
    /// The currency of everything posted to it.
    pub currency: String,
    /// `true` for an account the system opened and posts to itself.
    pub system: bool,
}

/// The chart of accounts.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerAccountList {
    /// The institution's currency.
    pub currency: String,
    /// The accounts, by code.
    pub accounts: Vec<LedgerAccount>,
}

/// One entry of the journal, without its lines.
#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LedgerJournalRow {
    /// The entry.
    pub id: String,
    /// Its posting number in the institution: 1, 2, 3 without gaps.
    pub seq: i64,
    /// The day it belongs to in the books, `YYYY-MM-DD`.
    pub ledger_date: String,
    /// The kind of document it records (`fee.payment`).
    pub source_type: String,
    /// Which document.
    pub source_id: String,
    /// What happened.
    pub memo: String,
    /// Who caused it: a membership id, or `system` for a job.
    pub actor: String,
    /// The document that carries the approvals it needed, when it needed any.
    pub approval_ref: Option<String>,
    /// The version of the rules that produced the amounts.
    pub policy_version: String,
    /// The key it was posted under.
    pub idempotency_key: String,
    /// The entry this one corrects.
    pub reversal_of: Option<String>,
    /// The entry that corrected this one.
    pub reversed_by: Option<String>,
    /// When it was posted, UTC.
    pub posted_at: String,
    /// What it debits (and credits) in all, in minor units.
    pub total: i64,
    /// How many lines it has.
    pub line_count: i64,
}

/// A page of the journal, oldest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerJournalPage {
    /// The entries.
    pub journals: Vec<LedgerJournalRow>,
    /// Pass this as `afterSeq` for the next page; absent on the last one.
    pub next_after_seq: Option<i64>,
}

/// One line of an entry.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerLineView {
    /// Its place in the entry, from 1.
    pub line_no: i32,
    /// The account.
    pub account_id: String,
    /// The account's code.
    pub account_code: String,
    /// The account's name.
    pub account_name: String,
    /// `debit` or `credit`.
    pub side: String,
    /// Minor units, above zero.
    pub amount: i64,
    /// The currency.
    pub currency: String,
    /// A note on the line.
    pub memo: Option<String>,
}

/// An entry with its lines.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerJournalDetail {
    /// The entry and its facts.
    #[serde(flatten)]
    pub journal: LedgerJournalRow,
    /// Its lines, in the order they were written.
    pub lines: Vec<LedgerLineView>,
}

/// One account's position in a trial balance.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerTrialRow {
    /// The account.
    pub account_id: String,
    /// Its code.
    pub code: String,
    /// Its name.
    pub name: String,
    /// What it stands for.
    pub kind: String,
    /// Its currency.
    pub currency: String,
    /// The net amount when debits exceed credits, else zero.
    pub debit_balance: i64,
    /// The net amount when credits exceed debits, else zero.
    pub credit_balance: i64,
}

/// A currency's two columns.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerTrialTotal {
    /// The currency.
    pub currency: String,
    /// The debit column.
    pub debit: i64,
    /// The credit column.
    pub credit: i64,
}

/// Every account's net position at the end of a day.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LedgerTrialBalance {
    /// The day it was taken at, or absent for everything posted.
    pub as_of: Option<String>,
    /// Whether the two columns agree in every currency. Anything else is a bug.
    pub balanced: bool,
    /// The accounts that have moved.
    pub rows: Vec<LedgerTrialRow>,
    /// The columns, per currency.
    pub totals: Vec<LedgerTrialTotal>,
}
