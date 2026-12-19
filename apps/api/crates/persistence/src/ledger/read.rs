//! Reading the ledger back.

use domain_finance::ledger::{
    AccountId, Balances, Currency, Journal, JournalDraft, JournalId, Line, Money, Source, Totals,
    TrialBalance, WorkspaceId, check_ledger_date, trial_balance as fold_trial_balance,
};
use sqlx::PgConnection;

use super::{PostError, lock::require_bound_to};

/// A posted entry as the database holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredJournal {
    /// The entry, rebuilt through the same rules that admitted it. It can be handed to
    /// [`reverse`](domain_finance::ledger::reverse).
    pub journal: Journal,
    /// Its posting number in its workspace.
    pub seq: i64,
}

type Header = (
    i64,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    String,
    Option<String>,
);

/// One posted entry of the workspace, or `None` when the workspace has no such entry (another
/// workspace's entry is `None` too, never an error).
///
/// The entry is rebuilt through [`JournalDraft::validate`] and its fingerprint is compared with the
/// one stored when it was posted; a difference means the stored rows were altered, and is reported
/// as [`PostError::Corrupt`].
///
/// Like every function here it refuses ([`PostError::WrongWorkspace`]) to run in a transaction that
/// is bound to a different workspace than the one asked about.
///
/// # Errors
///
/// [`PostError::WrongWorkspace`], [`PostError::Database`], [`PostError::Rule`] for a stored value that fails today's rules,
/// [`PostError::Corrupt`].
pub async fn journal(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Option<StoredJournal>, PostError> {
    require_bound_to(conn, workspace).await?;
    let header: Option<Header> = sqlx::query_as(
        "select seq, ledger_date::text, source_type, source_id, memo, actor, approval_ref,
                policy_version, idempotency_key, content_hash, reversal_of
           from ledger_journal where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((
        seq,
        ledger_date,
        kind,
        source_id,
        memo,
        actor,
        approval,
        policy,
        key,
        hash,
        reverses,
    )) = header
    else {
        return Ok(None);
    };
    let lines = lines_of(conn, workspace, id).await?;
    let draft = JournalDraft {
        id: JournalId::parse(id)?,
        workspace_id: WorkspaceId::new(workspace.to_owned()).map_err(|_| {
            domain_finance::ledger::LedgerError::BadCharacter {
                field: "workspace id",
            }
        })?,
        ledger_date,
        source: Source {
            kind,
            id: source_id,
        },
        memo,
        actor,
        approval,
        policy_version: policy,
        idempotency_key: key,
        reversal_of: reverses.as_deref().map(JournalId::parse).transpose()?,
        lines,
    };
    let journal = draft.validate()?;
    if journal.content_hash() != hash {
        return Err(PostError::Corrupt {
            journal_id: id.to_owned(),
        });
    }
    Ok(Some(StoredJournal { journal, seq }))
}

async fn lines_of(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Vec<Line>, PostError> {
    let rows: Vec<(String, String, i64, i64, Option<String>)> = sqlx::query_as(
        "select account_id, currency, debit_minor, credit_minor, memo
           from ledger_line where workspace_id = $1 and journal_id = $2 order by line_no",
    )
    .bind(workspace)
    .bind(id)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|(account, currency, debit, credit, memo)| {
            let account = AccountId::parse(&account)?;
            let currency = Currency::parse(&currency)?;
            let line = if debit > 0 {
                Line::debit(account, Money::new(debit, currency))
            } else {
                Line::credit(account, Money::new(credit, currency))
            };
            Ok(match memo {
                Some(memo) => line.with_memo(memo),
                None => line,
            })
        })
        .collect()
}

/// The entry that reverses `id`, if one has been posted.
///
/// ```no_run
/// use domain_finance::ledger::{doc_examples::reversal_draft, reverse};
/// use persistence::{ledger, tenant::TenantTx};
///
/// async fn void(pool: &sqlx::PgPool, workspace: &str, entry: &str) -> Result<(), Box<dyn std::error::Error>> {
///     let mut tx = TenantTx::begin(pool, workspace).await?;
///     let Some(original) = ledger::journal(tx.conn(), workspace, entry).await? else {
///         return Ok(()); // not this workspace's entry: answer 404
///     };
///     if ledger::reversed_by(tx.conn(), workspace, entry).await?.is_some() {
///         return Ok(()); // already corrected
///     }
///     let undo = reverse(&original.journal, reversal_draft())?;
///     ledger::post(tx.conn(), &undo).await?;
///     tx.commit().await?;
///     Ok(())
/// }
/// # let _ = void;
/// ```
///
/// # Errors
///
/// [`PostError::Database`].
pub async fn reversed_by(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Option<String>, PostError> {
    require_bound_to(conn, workspace).await?;
    Ok(sqlx::query_scalar(
        "select id from ledger_journal where workspace_id = $1 and reversal_of = $2",
    )
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?)
}

/// What every account has had debited and credited up to the end of `as_of` (`YYYY-MM-DD`), or in
/// total when `as_of` is `None`. The sums are made by the database and loaded into the same
/// [`Balances`] the pure rules fold lines into.
///
/// # Errors
///
/// [`PostError::Rule`] for an `as_of` that is not a real day, [`PostError::Database`].
pub async fn balances(
    conn: &mut PgConnection,
    workspace: &str,
    as_of: Option<&str>,
) -> Result<Balances, PostError> {
    if let Some(day) = as_of {
        check_ledger_date(day)?;
    }
    require_bound_to(conn, workspace).await?;
    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "select l.account_id, l.currency, sum(l.debit_minor)::int8, sum(l.credit_minor)::int8
           from ledger_line l
           join ledger_journal j on j.workspace_id = l.workspace_id and j.id = l.journal_id
          where l.workspace_id = $1 and ($2::date is null or j.ledger_date <= $2::date)
          group by l.account_id, l.currency",
    )
    .bind(workspace)
    .bind(as_of)
    .fetch_all(conn)
    .await?;
    let mut balances = Balances::new();
    for (account, currency, debit, credit) in rows {
        balances.add_totals(
            AccountId::parse(&account)?,
            Currency::parse(&currency)?,
            Totals { debit, credit },
        )?;
    }
    Ok(balances)
}

/// The workspace's trial balance as of a day (or now). When every entry balanced, which the
/// database guarantees, [`TrialBalance::is_balanced`] is `true`.
///
/// # Errors
///
/// As [`balances`].
pub async fn trial_balance(
    conn: &mut PgConnection,
    workspace: &str,
    as_of: Option<&str>,
) -> Result<TrialBalance, PostError> {
    Ok(fold_trial_balance(&balances(conn, workspace, as_of).await?))
}
