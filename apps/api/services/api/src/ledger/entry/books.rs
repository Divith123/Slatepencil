//! The books of one institution for the length of one transaction: its chart of accounts, what day
//! it is there and who is posting.
//!
//! The chart is opened the first time something is posted ([`seed_accounts`]) and found again, with
//! one query, every time after. Opening it is idempotent and safe when two requests race: the
//! institution's ledger lock is taken first, so one request opens it while the other waits, and the
//! rows are deterministic (`acct:<institution>:<code>`) with `on conflict do nothing` besides, so
//! a writer that skipped the lock would insert the same rows and leave them alone.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_finance::ledger::{AccountId, Chart, Currency, Slot};
use persistence::ledger;
use sqlx::PgConnection;

use crate::{error::AppError, extract::access::Access, shared::workspace_now};

/// Who posts when nobody is signed in: a job such as the backfill.
pub const SYSTEM: &str = "system";

/// The books of one institution, bound to the transaction that opened them.
#[derive(Debug, Clone)]
pub struct Books {
    pub(crate) workspace: String,
    pub(crate) chart: Chart,
    pub(crate) today: String,
    pub(crate) actor: String,
}

impl Books {
    /// The books of the caller's institution, posting as the caller.
    ///
    /// Takes the institution's ledger lock (see [`persistence::ledger::lock_for_posting`]) before it
    /// reads anything, so everything read afterwards, the chart and what the books already hold for a
    /// document, is up to date, and the lock stays until the transaction ends. Open the books as
    /// the last step before the commit.
    ///
    /// # Errors
    ///
    /// 409 when the institution's currency is not a three-letter code (spaces and small letters are
    /// forgiven: `usd` is the dollar), else the database error.
    pub async fn open(conn: &mut PgConnection, access: &Access) -> Result<Self, AppError> {
        Self::open_as(conn, &access.workspace_id, &access.member_id).await
    }

    /// The books of `workspace`, posting as `actor`. The transaction must be bound to `workspace`.
    ///
    /// # Errors
    ///
    /// As [`Books::open`].
    pub async fn open_as(
        conn: &mut PgConnection,
        workspace: &str,
        actor: &str,
    ) -> Result<Self, AppError> {
        ledger::lock_for_posting(conn, workspace).await?;
        let currency: String = sqlx::query_scalar("select currency from workspace where id = $1")
            .bind(workspace)
            .fetch_one(&mut *conn)
            .await?;
        let currency = Currency::parse(&currency.trim().to_ascii_uppercase()).map_err(|_| {
            ApiError::conflict(
                "ledger-currency",
                "The institution's currency is not a three-letter code, so its books cannot be kept. Set it in the settings first.",
            )
        })?;
        let today = workspace_now::today(conn, workspace).await?;
        let chart = seed_accounts(conn, workspace, &currency).await?;
        Ok(Self {
            workspace: workspace.to_owned(),
            chart,
            today,
            actor: crate::ledger::entry::draft::token(actor),
        })
    }

    /// The chart of accounts.
    #[must_use]
    pub const fn chart(&self) -> &Chart {
        &self.chart
    }
}

/// The deterministic id of a system account, so racing seeds write the same row.
fn account_id(workspace: &str, code: &str) -> String {
    format!("acct:{workspace}:{code}")
}

type Found = HashMap<String, (String, String)>;

fn resolve(found: &Found, currency: &Currency) -> Option<Vec<(Slot, AccountId)>> {
    Slot::ALL
        .iter()
        .map(|slot| {
            [slot.code_in(currency, true), slot.code_in(currency, false)]
                .iter()
                .find_map(|code| {
                    found
                        .get(code)
                        .filter(|(_, held)| held == currency.as_str())
                        .and_then(|(id, _)| AccountId::parse(id).ok())
                })
                .map(|id| (*slot, id))
        })
        .collect()
}

async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    currency: &Currency,
) -> Result<Found, sqlx::Error> {
    let codes: Vec<String> = Slot::ALL
        .iter()
        .flat_map(|slot| [slot.code_in(currency, true), slot.code_in(currency, false)])
        .collect();
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "select code, id, currency from ledger_account where workspace_id = $1 and code = any($2)",
    )
    .bind(workspace)
    .bind(&codes)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(code, id, held)| (code, (id, held)))
        .collect())
}

/// Opens the institution's system accounts in its currency, if they are not all open, and returns
/// the chart. An institution that changes currency gets a second set, coded with the currency, so
/// no account ever holds two.
///
/// # Errors
///
/// The database error. Another request opening the same accounts at the same moment is not an
/// error: the rows are the same and the second insert leaves them alone.
pub async fn seed_accounts(
    conn: &mut PgConnection,
    workspace: &str,
    currency: &Currency,
) -> Result<Chart, AppError> {
    let mut found = find(conn, workspace, currency).await?;
    if resolve(&found, currency).is_none() {
        let mut ids = Vec::new();
        let mut codes = Vec::new();
        let mut names = Vec::new();
        let mut kinds = Vec::new();
        for slot in Slot::ALL {
            let plain = found
                .get(slot.code())
                .is_none_or(|(_, held)| held == currency.as_str());
            let code = slot.code_in(currency, plain);
            ids.push(account_id(workspace, &code));
            names.push(if plain {
                slot.name().to_owned()
            } else {
                format!("{} ({currency})", slot.name())
            });
            codes.push(code);
            kinds.push(slot.kind().as_str().to_owned());
        }
        sqlx::query(
            "insert into ledger_account (id, workspace_id, code, name, kind, currency)
             select t.id, $1, t.code, t.name, t.kind, $2
               from unnest($3::text[], $4::text[], $5::text[], $6::text[]) as t(id, code, name, kind)
             on conflict do nothing",
        )
        .bind(workspace)
        .bind(currency.as_str())
        .bind(&ids)
        .bind(&codes)
        .bind(&names)
        .bind(&kinds)
        .execute(&mut *conn)
        .await?;
        found = find(conn, workspace, currency).await?;
    }
    let accounts = resolve(&found, currency).ok_or_else(|| {
        ApiError::conflict(
            "ledger-chart",
            "The chart of accounts could not be opened because its codes are taken by other accounts.",
        )
    })?;
    Chart::new(currency.clone(), accounts).map_err(AppError::from)
}
