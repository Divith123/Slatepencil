//! The chart of accounts.

use domain_finance::ledger::{Account, AccountId, AccountKind, Currency, LedgerError, WorkspaceId};
use sqlx::PgConnection;

use super::{PostError, lock::require_bound_to};

type Row = (String, String, String, String, String);

const COLUMNS: &str = "id, code, name, kind, currency";

/// Adds an account to the workspace's chart.
///
/// The account's code is unique within the workspace; opening a second account with the same code,
/// or the same id, fails with a unique violation (SQLSTATE `23505`) that the API maps to a 409.
/// After a database error the transaction must be rolled back.
///
/// ```no_run
/// use domain_finance::ledger::{Account, AccountId, AccountKind, Currency, WorkspaceId};
/// use persistence::{ledger, tenant::TenantTx};
///
/// async fn seed(pool: &sqlx::PgPool, workspace: &str) -> Result<(), Box<dyn std::error::Error>> {
///     let mut tx = TenantTx::begin(pool, workspace).await?;
///     let cash = Account {
///         id: AccountId::parse("acct-cash")?,
///         workspace_id: WorkspaceId::new(workspace.to_owned())?,
///         code: "1000".to_owned(),
///         name: "Cash at bank".to_owned(),
///         kind: AccountKind::Asset,
///         currency: Currency::parse("USD")?,
///     };
///     ledger::accounts::open(tx.conn(), &cash).await?;
///     tx.commit().await?;
///     Ok(())
/// }
/// # let _ = seed;
/// ```
///
/// # Errors
///
/// [`PostError::Rule`] for a code or name that breaks a rule, [`PostError::WrongWorkspace`] when
/// the transaction is bound to another workspace, [`PostError::Database`].
pub async fn open(conn: &mut PgConnection, account: &Account) -> Result<(), PostError> {
    account.check()?;
    require_bound_to(conn, account.workspace_id.as_str()).await?;
    sqlx::query(
        "insert into ledger_account (id, workspace_id, code, name, kind, currency)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(account.id.as_str())
    .bind(account.workspace_id.as_str())
    .bind(&account.code)
    .bind(&account.name)
    .bind(account.kind.as_str())
    .bind(account.currency.as_str())
    .execute(conn)
    .await?;
    Ok(())
}

/// The most accounts [`list`] returns. A school's chart of accounts is a few dozen; the cap is a
/// guard, not a page size.
pub const LIST_LIMIT: i64 = 1_000;

/// The workspace's accounts, by code, at most [`LIST_LIMIT`] of them.
///
/// # Errors
///
/// [`PostError::WrongWorkspace`] when the transaction is bound to another workspace,
/// [`PostError::Database`], or [`PostError::Rule`] for a stored value that no longer reads back.
pub async fn list(conn: &mut PgConnection, workspace: &str) -> Result<Vec<Account>, PostError> {
    require_bound_to(conn, workspace).await?;
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from ledger_account where workspace_id = $1 order by code limit $2"
    )))
    .bind(workspace)
    .bind(LIST_LIMIT)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| account_of(workspace, row))
        .collect()
}

/// One account by its code, or `None`.
///
/// # Errors
///
/// As [`list`].
pub async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    code: &str,
) -> Result<Option<Account>, PostError> {
    require_bound_to(conn, workspace).await?;
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from ledger_account where workspace_id = $1 and code = $2"
    )))
    .bind(workspace)
    .bind(code)
    .fetch_optional(conn)
    .await?;
    row.map(|row| account_of(workspace, row)).transpose()
}

fn account_of(
    workspace: &str,
    (id, code, name, kind, currency): Row,
) -> Result<Account, PostError> {
    Ok(Account {
        id: AccountId::parse(&id)?,
        workspace_id: WorkspaceId::new(workspace.to_owned()).map_err(|_| {
            LedgerError::BadCharacter {
                field: "workspace id",
            }
        })?,
        code,
        name,
        kind: AccountKind::parse(&kind).ok_or(LedgerError::BadCharacter {
            field: "account kind",
        })?,
        currency: Currency::parse(&currency)?,
    })
}
