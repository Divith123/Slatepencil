//! Documents that change after they are first posted (a charge that is edited, an award that is
//! partly taken back) keep their entries in step with the document: what the books hold for the
//! document is read, compared with what the document says now, and only the difference is posted.
//!
//! The first entry of a document is keyed `kind:id`, the next `kind:id:2`, and so on, so a retry of
//! the same step finds its entry instead of posting another, and an unchanged document posts
//! nothing.

use std::collections::HashMap;

use domain_finance::ledger::{AccountId, Net, Side};
use sqlx::PgConnection;

use crate::error::AppError;
use crate::ledger::{
    entry::books::Books,
    entry::draft::{Fact, is_source_id, memo, post_net},
};

/// What a step did, for a report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Entries written.
    pub posted: u64,
    /// Documents whose books already agreed with them.
    pub unchanged: u64,
    /// Documents with an id the books cannot use.
    pub skipped: u64,
}

impl std::ops::AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        self.posted += other.posted;
        self.unchanged += other.unchanged;
        self.skipped += other.skipped;
    }
}

/// What the books hold for a document: how many entries and their net movement.
#[derive(Debug, Default)]
struct Held {
    count: i64,
    net: Net,
}

async fn held(
    conn: &mut PgConnection,
    books: &Books,
    kind: &str,
    ids: &[String],
) -> Result<HashMap<String, Held>, sqlx::Error> {
    let counts: Vec<(String, i64)> = sqlx::query_as(
        "select source_id, count(*)::int8 from ledger_journal
          where workspace_id = $1 and source_type = $2 and source_id = any($3) group by source_id",
    )
    .bind(&books.workspace)
    .bind(kind)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    let sums: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "select j.source_id, l.account_id, sum(l.debit_minor)::int8, sum(l.credit_minor)::int8
           from ledger_line l
           join ledger_journal j on j.workspace_id = l.workspace_id and j.id = l.journal_id
          where j.workspace_id = $1 and j.source_type = $2 and j.source_id = any($3)
          group by j.source_id, l.account_id",
    )
    .bind(&books.workspace)
    .bind(kind)
    .bind(ids)
    .fetch_all(conn)
    .await?;
    let mut all: HashMap<String, Held> = HashMap::new();
    for (id, count) in counts {
        all.entry(id).or_default().count = count;
    }
    for (id, account, debit, credit) in sums {
        let Ok(account) = AccountId::parse(&account) else {
            continue;
        };
        let lines = [
            (&account, Side::Debit, debit),
            (&account, Side::Credit, credit),
        ];
        let slot = all.entry(id).or_default();
        let step = books.chart.net_of(lines);
        for (which, minor) in step.iter() {
            let Ok(minor) = i64::try_from(minor) else {
                continue;
            };
            slot.net.debit(which, minor);
        }
    }
    Ok(all)
}

/// A kind of document that is kept in step, and the rules its entries are posted under.
#[derive(Debug, Clone, Copy)]
pub(in crate::ledger) struct Spec {
    /// The kind of document, which is also the front of every key (`fee.charge`).
    pub kind: &'static str,
    /// The version of the rules that produce the amounts.
    pub policy: &'static str,
}

/// What one document should now stand for in the books.
#[derive(Debug, Clone)]
pub(in crate::ledger) struct Target {
    /// The document.
    pub id: String,
    /// What it stands for now. Zero for a document that no longer exists.
    pub net: Net,
    /// The day its first entry belongs to.
    pub first_day: String,
    /// What the entries say.
    pub memo: String,
}

/// Posts, for each target, the difference between what the books hold for it and what it should
/// now stand for.
///
/// # Errors
///
/// A bug in the amounts, a key used for other figures, or the database error.
pub(in crate::ledger) async fn sync(
    conn: &mut PgConnection,
    books: &Books,
    spec: Spec,
    targets: Vec<Target>,
) -> Result<Counts, AppError> {
    let mut counts = Counts::default();
    let (usable, skipped): (Vec<_>, Vec<_>) = targets
        .into_iter()
        .partition(|t| is_source_id(spec.kind, &t.id));
    counts.skipped = u64::try_from(skipped.len()).unwrap_or(u64::MAX);
    if usable.is_empty() {
        return Ok(counts);
    }
    let ids: Vec<String> = usable.iter().map(|t| t.id.clone()).collect();
    let mut known = held(conn, books, spec.kind, &ids).await?;
    for target in usable {
        let before = known.remove(&target.id).unwrap_or_default();
        let step = target.net.minus(&before.net);
        if step.is_zero() {
            counts.unchanged += 1;
            continue;
        }
        let first = before.count == 0;
        let key = if first {
            format!("{}:{}", spec.kind, target.id)
        } else {
            format!("{}:{}:{}", spec.kind, target.id, before.count + 1)
        };
        let fact = Fact {
            kind: spec.kind,
            id: &target.id,
            key,
            date: if first {
                &target.first_day
            } else {
                &books.today
            },
            memo: memo(&target.memo),
            approval: None,
            actor: None,
            policy: spec.policy,
        };
        post_net(conn, books, &fact, &step).await?;
        counts.posted += 1;
    }
    Ok(counts)
}
