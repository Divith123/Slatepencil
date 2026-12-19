//! Posting an entry.

use domain_finance::ledger::Journal;
use serde_json::json;
use sqlx::PgConnection;

use super::{
    PostError, Posted,
    lock::{lock_workspace, next_seq, require_bound_to},
};
use crate::outbox::{self, NewEvent};

/// The topic announced for every new entry.
pub const POSTED_TOPIC: &str = "ledger.posted";

/// An entry the workspace already holds under a key.
struct Earlier {
    id: String,
    seq: i64,
    content_hash: String,
}

/// Posts `journal` inside the caller's transaction: the entry, its lines and its `ledger.posted`
/// outbox row are written together, so they exist together or not at all.
///
/// Nothing leaves the database: no HTTP call, no mail, no file. Receipts and notifications are
/// the outbox consumer's job, after commit.
///
/// What happens, in order:
///
/// 1. The transaction must be bound to the journal's workspace ([`TenantTx::begin`]); otherwise
///    [`PostError::WrongWorkspace`].
/// 2. The workspace's ledger lock is taken, so postings of one workspace happen one at a time. Keep
///    the rest of the transaction short; post last.
/// 3. If the workspace has already posted this idempotency key, nothing is written. The same
///    content gives the first result again (`replayed: true`); different content gives
///    [`PostError::KeyReused`].
/// 4. Otherwise the entry gets the next posting number, its header and lines are inserted and the
///    outbox row is enqueued.
///
/// The balance is checked by the database when the caller **commits**; an entry that does not
/// balance (which a [`Journal`] cannot be) fails the commit with SQLSTATE `23514`.
///
/// ```no_run
/// use domain_finance::ledger::{doc_examples::sample_draft, JournalDraft};
/// use persistence::{ledger, tenant::TenantTx};
///
/// async fn record(pool: &sqlx::PgPool, draft: JournalDraft) -> Result<(), Box<dyn std::error::Error>> {
///     let journal = draft.validate()?;
///     // The workspace comes from the verified session, never from the request.
///     let mut tx = TenantTx::begin(pool, journal.workspace_id.as_str()).await?;
///     // ... the fee payment's own rows, the activity entry ...
///     let posted = ledger::post(tx.conn(), &journal).await?; // last: it holds the ledger lock
///     tx.commit().await?;
///     println!("entry {} is posting number {}", posted.journal_id, posted.seq);
///     Ok(())
/// }
/// # let _ = record; let _ = sample_draft;
/// ```
///
/// # Errors
///
/// [`PostError::WrongWorkspace`], [`PostError::KeyReused`], or [`PostError::Database`] (after
/// which the transaction must be rolled back).
///
/// [`TenantTx::begin`]: crate::tenant::TenantTx::begin
pub async fn post(conn: &mut PgConnection, journal: &Journal) -> Result<Posted, PostError> {
    let workspace = journal.workspace_id.as_str();
    require_bound_to(conn, workspace).await?;
    lock_workspace(conn, workspace).await?;
    if let Some(earlier) = find_by_key(conn, workspace, &journal.idempotency_key).await? {
        return answer_for(&earlier, journal);
    }
    let seq = next_seq(conn, workspace).await?;
    if !insert_header(conn, journal, seq).await? {
        // A writer that skipped the lock got there first; its entry is the earlier one.
        let earlier = find_by_key(conn, workspace, &journal.idempotency_key)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?;
        return answer_for(&earlier, journal);
    }
    insert_lines(conn, journal).await?;
    announce(conn, journal, seq).await?;
    Ok(Posted {
        journal_id: journal.id.to_string(),
        seq,
        replayed: false,
    })
}

fn answer_for(earlier: &Earlier, journal: &Journal) -> Result<Posted, PostError> {
    if earlier.content_hash == journal.content_hash() {
        Ok(Posted {
            journal_id: earlier.id.clone(),
            seq: earlier.seq,
            replayed: true,
        })
    } else {
        Err(PostError::KeyReused {
            journal_id: earlier.id.clone(),
        })
    }
}

async fn find_by_key(
    conn: &mut PgConnection,
    workspace: &str,
    key: &str,
) -> Result<Option<Earlier>, sqlx::Error> {
    let row: Option<(String, i64, String)> = sqlx::query_as(
        "select id, seq, content_hash from ledger_journal
          where workspace_id = $1 and idempotency_key = $2",
    )
    .bind(workspace)
    .bind(key)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|(id, seq, content_hash)| Earlier {
        id,
        seq,
        content_hash,
    }))
}

/// Inserts the header; `false` when the workspace already holds the key.
async fn insert_header(
    conn: &mut PgConnection,
    journal: &Journal,
    seq: i64,
) -> Result<bool, sqlx::Error> {
    let inserted: Option<String> = sqlx::query_scalar(
        "insert into ledger_journal
             (id, workspace_id, seq, ledger_date, source_type, source_id, memo, actor, approval_ref,
              policy_version, idempotency_key, content_hash, reversal_of)
         values ($1, $2, $3, $4::date, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         on conflict (workspace_id, idempotency_key) do nothing
         returning id",
    )
    .bind(journal.id.as_str())
    .bind(journal.workspace_id.as_str())
    .bind(seq)
    .bind(&journal.ledger_date)
    .bind(&journal.source.kind)
    .bind(&journal.source.id)
    .bind(&journal.memo)
    .bind(&journal.actor)
    .bind(journal.approval.as_deref())
    .bind(&journal.policy_version)
    .bind(&journal.idempotency_key)
    .bind(journal.content_hash())
    .bind(
        journal
            .reversal_of
            .as_ref()
            .map(domain_finance::ledger::JournalId::as_str),
    )
    .fetch_optional(conn)
    .await?;
    Ok(inserted.is_some())
}

async fn insert_lines(conn: &mut PgConnection, journal: &Journal) -> Result<(), sqlx::Error> {
    let count = journal.lines.len();
    let mut numbers = Vec::with_capacity(count);
    let mut accounts = Vec::with_capacity(count);
    let mut currencies = Vec::with_capacity(count);
    let mut debits = Vec::with_capacity(count);
    let mut credits = Vec::with_capacity(count);
    let mut memos = Vec::with_capacity(count);
    for (index, line) in journal.lines.iter().enumerate() {
        numbers.push(i32::try_from(index + 1).unwrap_or(i32::MAX));
        accounts.push(line.account.to_string());
        currencies.push(line.amount.currency.to_string());
        let (debit, credit) = match line.side {
            domain_finance::ledger::Side::Debit => (line.amount.minor, 0),
            domain_finance::ledger::Side::Credit => (0, line.amount.minor),
        };
        debits.push(debit);
        credits.push(credit);
        memos.push(line.memo.clone());
    }
    sqlx::query(
        "insert into ledger_line
             (journal_id, line_no, workspace_id, account_id, currency, debit_minor, credit_minor, memo)
         select $1, t.n, $2, t.account, t.currency, t.debit, t.credit, t.memo
           from unnest($3::int4[], $4::text[], $5::text[], $6::int8[], $7::int8[], $8::text[])
                as t(n, account, currency, debit, credit, memo)",
    )
    .bind(journal.id.as_str())
    .bind(journal.workspace_id.as_str())
    .bind(numbers)
    .bind(accounts)
    .bind(currencies)
    .bind(debits)
    .bind(credits)
    .bind(memos)
    .execute(conn)
    .await?;
    Ok(())
}

async fn announce(conn: &mut PgConnection, journal: &Journal, seq: i64) -> Result<(), sqlx::Error> {
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: journal.workspace_id.as_str(),
            topic: POSTED_TOPIC,
            aggregate_type: "ledger_journal",
            aggregate_id: journal.id.as_str(),
            payload: &json!({
                "journalId": journal.id.as_str(),
                "seq": seq,
                "ledgerDate": journal.ledger_date,
                "sourceType": journal.source.kind,
                "sourceId": journal.source.id,
                "reversalOf": journal.reversal_of.as_ref().map(domain_finance::ledger::JournalId::as_str),
            }),
        },
    )
    .await?;
    Ok(())
}
