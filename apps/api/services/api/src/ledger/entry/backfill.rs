//! Bringing the books up to date with the rows that existed before they were kept.
//!
//! [`run`] walks one institution's charges, receipts, voids, approved refunds, posted pay runs and
//! wallet lines in batches (one transaction each) and posts what the books lack, under the same keys
//! the live code uses. A row the books already have is left alone, so running it twice posts
//! nothing the second time, and running it after the live code has been posting is the same. By
//! default nothing is kept: every batch is done and rolled back, so the report says what an
//! `--apply` would post. Needs the institution named: it never works on all of them.

mod checks;
mod target;

use persistence::tenant::TenantTx;
use sqlx::PgPool;

pub use checks::{Checks, checks};
pub use target::database_of;

use crate::error::AppError;
use crate::ledger::{
    Books, SYSTEM, documents::canteen, documents::charges, documents::charges::Scope,
    documents::fees as fee_books, documents::payroll as pay_books, documents::state::Counts,
    entry::draft::is_source_id,
};

/// How many rows one transaction takes.
pub const DEFAULT_BATCH: usize = 100;
/// The most rows one transaction may take.
pub const MAX_BATCH: usize = 1_000;

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The institution. Required: there is no default and no "all".
    pub workspace: String,
    /// Keep what is posted. Without it every batch is rolled back.
    pub apply: bool,
    /// Rows per transaction.
    pub batch: usize,
}

/// The usage text.
pub const USAGE: &str = "usage: ledger_backfill --workspace <id> [--apply] [--batch <rows>]\n\
  --workspace  the institution to bring up to date (required)\n\
  --apply      keep what is posted; without it nothing is written and the report is a forecast\n\
  --batch      rows per transaction, 1 to 1000 (default 100)\n\
  DATABASE_URL names the database; the role must not be a superuser or the table owner.";

impl Args {
    /// Reads the command line (without the program name).
    ///
    /// ```
    /// use api::ledger::entry::backfill::Args;
    ///
    /// let args = |words: &[&str]| Args::parse(words.iter().map(|w| (*w).to_owned()));
    /// assert!(args(&[]).is_err());
    /// assert!(args(&["--apply"]).is_err());
    /// assert!(args(&["--workspace"]).is_err());
    /// assert!(args(&["--workspace", "--apply"]).is_err());
    /// let dry = args(&["--workspace", "w-1"]).unwrap();
    /// assert!(!dry.apply);
    /// assert_eq!(dry.batch, 100);
    /// assert!(args(&["--workspace", "w-1", "--apply", "--batch", "50"]).unwrap().apply);
    /// assert!(args(&["--workspace", "w-1", "--batch", "0"]).is_err());
    /// assert!(args(&["--workspace", "w-1", "everything"]).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// What is wrong, with the usage text.
    pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut workspace = None;
        let mut apply = false;
        let mut batch = DEFAULT_BATCH;
        let mut words = words.into_iter();
        while let Some(word) = words.next() {
            match word.as_str() {
                "--apply" => apply = true,
                "--workspace" => {
                    workspace = words
                        .next()
                        .filter(|id| !id.is_empty() && !id.starts_with("--"));
                    if workspace.is_none() {
                        return Err(format!("--workspace needs an institution id\n{USAGE}"));
                    }
                }
                "--batch" => {
                    batch = words
                        .next()
                        .and_then(|n| n.parse::<usize>().ok())
                        .filter(|n| (1..=MAX_BATCH).contains(n))
                        .ok_or_else(|| {
                            format!("--batch needs a number from 1 to {MAX_BATCH}\n{USAGE}")
                        })?;
                }
                other => return Err(format!("unknown argument {other}\n{USAGE}")),
            }
        }
        let workspace = workspace
            .ok_or_else(|| format!("name the institution with --workspace <id>\n{USAGE}"))?;
        Ok(Self {
            workspace,
            apply,
            batch,
        })
    }
}

/// What one kind of row came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    /// What the rows are.
    pub name: &'static str,
    /// How many rows were looked at.
    pub seen: u64,
    /// Entries posted (or, in a forecast, that would be).
    pub posted: u64,
    /// Rows the books already had right.
    pub unchanged: u64,
    /// Rows the books cannot follow (an id with characters the books do not accept).
    pub skipped: u64,
}

impl Phase {
    const fn new(name: &'static str) -> Self {
        Self {
            name,
            seen: 0,
            posted: 0,
            unchanged: 0,
            skipped: 0,
        }
    }

    fn add(&mut self, seen: usize, counts: Counts) {
        self.seen += u64::try_from(seen).unwrap_or(u64::MAX);
        self.posted += counts.posted;
        self.unchanged += counts.unchanged;
        self.skipped += counts.skipped;
    }
}

/// What a backfill did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Whether the postings were kept.
    pub applied: bool,
    /// One line per kind of row.
    pub phases: Vec<Phase>,
    /// The books against the tables after an applied run; absent in a forecast.
    pub checks: Option<Checks>,
}

impl Report {
    /// Entries posted, or that would be.
    #[must_use]
    pub fn posted(&self) -> u64 {
        self.phases.iter().map(|phase| phase.posted).sum()
    }
}

async fn finish(tx: TenantTx, apply: bool) -> Result<(), AppError> {
    if apply {
        tx.commit().await?;
    }
    Ok(())
}

fn count_of(posted: Option<&persistence::ledger::Posted>) -> Counts {
    match posted {
        Some(posted) if !posted.replayed => Counts {
            posted: 1,
            ..Counts::default()
        },
        _ => Counts {
            unchanged: 1,
            ..Counts::default()
        },
    }
}

/// One batch of ids after `after`, from a statement that takes `(workspace, after, size)`.
async fn next_ids(
    tx: &mut TenantTx,
    sql: &'static str,
    (workspace, after, size): (&str, &str, usize),
) -> Result<Vec<String>, AppError> {
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(workspace)
        .bind(after)
        .bind(i64::try_from(size).unwrap_or(i64::MAX))
        .fetch_all(tx.conn())
        .await?)
}

/// The kinds of row the books follow, in the order they are walked.
#[derive(Clone, Copy)]
enum Kind {
    Charges,
    Gone,
    Receipts,
    Refunds,
    Runs,
    Lines,
}

impl Kind {
    const ALL: [Self; 6] = [
        Self::Charges,
        Self::Gone,
        Self::Receipts,
        Self::Refunds,
        Self::Runs,
        Self::Lines,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Charges => "charges and scholarships",
            Self::Gone => "charges removed since",
            Self::Receipts => "receipts and voids",
            Self::Refunds => "approved refunds",
            Self::Runs => "posted pay runs",
            Self::Lines => "wallet lines",
        }
    }

    /// The next batch of ids after `$2`; rows that a concurrent change could alter are held.
    const fn ids(self) -> &'static str {
        match self {
            Self::Charges => {
                "select id from fee_charge where workspace_id = $1 and id > $2 order by id limit $3 for update"
            }
            Self::Gone => {
                "select distinct j.source_id from ledger_journal j
                where j.workspace_id = $1 and j.source_type = 'fee.charge' and j.source_id > $2
                  and not exists (select 1 from fee_charge c where c.id = j.source_id)
                order by j.source_id limit $3"
            }
            Self::Receipts => {
                "select id from fee_payment where workspace_id = $1 and id > $2 order by id limit $3 for update"
            }
            Self::Refunds => {
                "select id from fee_refund where workspace_id = $1 and id > $2 and status = 'approved' order by id limit $3"
            }
            Self::Runs => {
                "select id from pay_run where workspace_id = $1 and id > $2 and status = 'posted' order by id limit $3"
            }
            Self::Lines => {
                "select id from canteen_ledger where workspace_id = $1 and id > $2 order by id limit $3"
            }
        }
    }

    async fn step(
        self,
        conn: &mut sqlx::PgConnection,
        books: &Books,
        ids: &[String],
    ) -> Result<Counts, AppError> {
        match self {
            Self::Charges => charges::reconcile(conn, books, Scope::Ids(ids)).await,
            Self::Gone => charges::close(conn, books, ids).await,
            Self::Receipts => receipts(conn, books, ids).await,
            Self::Refunds => refunds(conn, books, ids).await,
            Self::Runs => runs(conn, books, ids).await,
            Self::Lines => wallet_lines(conn, books, ids).await,
        }
    }
}

async fn walk(kind: Kind, args: &Args, pool: &PgPool) -> Result<Phase, AppError> {
    let mut phase = Phase::new(kind.name());
    let mut after = String::new();
    loop {
        let mut tx = TenantTx::begin(pool, &args.workspace).await?;
        let ids = next_ids(&mut tx, kind.ids(), (&args.workspace, &after, args.batch)).await?;
        let Some(last) = ids.last() else {
            break;
        };
        after.clone_from(last);
        let books = Books::open_as(tx.conn(), &args.workspace, SYSTEM).await?;
        let counts = kind.step(tx.conn(), &books, &ids).await?;
        phase.add(ids.len(), counts);
        finish(tx, args.apply).await?;
    }
    Ok(phase)
}

/// Brings one institution's books up to date.
///
/// # Errors
///
/// 404 when the institution does not exist; otherwise the error of the batch that failed. Batches
/// before it are kept when `args.apply` is set, and a rerun carries on from where the books are.
pub async fn run(pool: &PgPool, args: &Args) -> Result<Report, AppError> {
    let exists: Option<i32> = sqlx::query_scalar("select 1 from workspace where id = $1")
        .bind(&args.workspace)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(api_contract::ApiError::not_found("No such institution.").into());
    }
    let mut phases = Vec::new();
    for kind in Kind::ALL {
        phases.push(walk(kind, args, pool).await?);
    }
    let checks = if args.apply {
        let mut tx = TenantTx::begin(pool, &args.workspace).await?;
        Some(checks(tx.conn(), &args.workspace).await?)
    } else {
        None
    };
    Ok(Report {
        applied: args.apply,
        phases,
        checks,
    })
}

async fn receipts(
    conn: &mut sqlx::PgConnection,
    books: &Books,
    ids: &[String],
) -> Result<Counts, AppError> {
    let mut counts = Counts::default();
    for row in fee_books::payments(conn, &books.workspace, ids).await? {
        if !is_source_id("fee.payment", &row.id) || !is_source_id("fee.void", &row.id) {
            counts.skipped += 1;
            continue;
        }
        counts += count_of(fee_books::post_payment(conn, books, &row).await?.as_ref());
        if row.voided {
            counts += count_of(fee_books::post_void(conn, books, &row).await?.as_ref());
        }
    }
    Ok(counts)
}

async fn refunds(
    conn: &mut sqlx::PgConnection,
    books: &Books,
    ids: &[String],
) -> Result<Counts, AppError> {
    let mut counts = Counts::default();
    for row in fee_books::refunds(conn, &books.workspace, ids).await? {
        if !is_source_id("fee.refund", &row.id) {
            counts.skipped += 1;
            continue;
        }
        counts += count_of(fee_books::post_refund(conn, books, &row).await?.as_ref());
    }
    Ok(counts)
}

async fn runs(
    conn: &mut sqlx::PgConnection,
    books: &Books,
    ids: &[String],
) -> Result<Counts, AppError> {
    let mut counts = Counts::default();
    for row in pay_books::runs(conn, &books.workspace, ids).await? {
        if !is_source_id("payroll.run", &row.id) {
            counts.skipped += 1;
            continue;
        }
        counts += count_of(pay_books::post_run(conn, books, &row).await?.as_ref());
    }
    Ok(counts)
}

async fn wallet_lines(
    conn: &mut sqlx::PgConnection,
    books: &Books,
    ids: &[String],
) -> Result<Counts, AppError> {
    let mut counts = Counts::default();
    for row in canteen::movements(conn, &books.workspace, (ids, &[], &[])).await? {
        if !canteen::is_known(&row) {
            counts.skipped += 1;
            continue;
        }
        counts += count_of(canteen::post_movement(conn, books, &row).await?.as_ref());
    }
    Ok(counts)
}
