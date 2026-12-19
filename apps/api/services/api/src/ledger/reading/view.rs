//! Reading entries and accounts for the ledger routes.

use std::collections::HashMap;

use domain_finance::ledger::{Account, Side};
use persistence::ledger::{self, accounts};
use sqlx::PgConnection;

use crate::error::AppError;
use crate::ledger::dto::{LedgerAccount, LedgerJournalDetail, LedgerJournalRow, LedgerLineView};

/// The columns of a [`LedgerJournalRow`], from `ledger_journal j`.
pub(in crate::ledger) const ROW_SELECT: &str = "select j.id, j.seq, j.ledger_date::text as ledger_date, j.source_type, j.source_id,
        j.memo, j.actor, j.approval_ref, j.policy_version, j.idempotency_key, j.reversal_of,
        r.id as reversed_by,
        to_char(j.posted_at at time zone 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') as posted_at,
        t.total, t.line_count
   from ledger_journal j
   left join ledger_journal r on r.workspace_id = j.workspace_id and r.reversal_of = j.id
   join lateral (select coalesce(sum(l.debit_minor), 0)::int8 as total, count(*)::int8 as line_count
                   from ledger_line l where l.workspace_id = j.workspace_id and l.journal_id = j.id) t on true";

/// An account as the routes show it.
pub(in crate::ledger) fn account_view(account: &Account) -> LedgerAccount {
    LedgerAccount {
        id: account.id.to_string(),
        code: account.code.clone(),
        name: account.name.clone(),
        kind: account.kind.as_str().to_owned(),
        currency: account.currency.to_string(),
        system: domain_finance::ledger::is_reserved_code(&account.code),
    }
}

/// One entry with its lines, or `None` when the institution has no such entry.
pub(in crate::ledger) async fn detail(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Option<LedgerJournalDetail>, AppError> {
    let row: Option<LedgerJournalRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ROW_SELECT} where j.workspace_id = $1 and j.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(journal) = row else {
        return Ok(None);
    };
    let Some(stored) = ledger::journal(conn, workspace, id).await? else {
        return Ok(None);
    };
    let names: HashMap<String, Account> = accounts::list(conn, workspace)
        .await?
        .into_iter()
        .map(|account| (account.id.to_string(), account))
        .collect();
    let lines = stored
        .journal
        .lines
        .iter()
        .zip(1_i32..)
        .map(|(line, line_no)| {
            let account = names.get(line.account.as_str());
            LedgerLineView {
                line_no,
                account_id: line.account.to_string(),
                account_code: account.map_or_default(|a| a.code.clone()),
                account_name: account.map_or_default(|a| a.name.clone()),
                side: match line.side {
                    Side::Debit => "debit",
                    Side::Credit => "credit",
                }
                .to_owned(),
                amount: line.amount.minor,
                currency: line.amount.currency.to_string(),
                memo: line.memo.clone(),
            }
        })
        .collect();
    Ok(Some(LedgerJournalDetail { journal, lines }))
}
