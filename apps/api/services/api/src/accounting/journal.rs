//! The period's balanced double-entry journal, one page at a time or as a file for the books.

use axum::{
    Json,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use domain_finance::accounting::{
    EntryKind, JournalEntry, JournalLine, csv_of, journal, journal_columns, journal_rows,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    events::{currency_of, journal_events},
    input::{self, period_of},
    policy::AccountingView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, query_object},
    shared::workspace_now,
    state::AppState,
};

/// One debit or credit of an entry.
#[derive(Debug, Serialize, ToSchema)]
pub struct Line {
    /// `cash`, `bank`, `receivable`, `revenue`, `discounts`, `refunds`, `salaries` or `withheld`.
    pub account: &'static str,
    /// `debit` or `credit`.
    pub side: &'static str,
    /// Minor units, always positive.
    pub amount: i64,
    /// What it is for.
    pub memo: String,
}

/// One balanced entry derived from a money event.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// The day the money event happened, `YYYY-MM-DD`.
    pub date: String,
    /// `charge`, `payment`, `refund` or `payroll`.
    pub kind: &'static str,
    /// The fee row it came from.
    pub source_id: String,
    /// What the entry is called, such as `Receipt R-0007`.
    pub label: String,
    /// Its lines.
    pub lines: Vec<Line>,
}

fn account_name(line: &JournalLine) -> &'static str {
    use domain_finance::accounting::Account;
    match line.account {
        Account::Cash => "cash",
        Account::Bank => "bank",
        Account::Receivable => "receivable",
        Account::Revenue => "revenue",
        Account::Discounts => "discounts",
        Account::Refunds => "refunds",
        Account::Salaries => "salaries",
        Account::Withheld => "withheld",
    }
}

fn entry_of(entry: JournalEntry) -> Entry {
    use domain_finance::accounting::Side;
    Entry {
        date: entry.date,
        kind: match entry.kind {
            EntryKind::Charge => "charge",
            EntryKind::Payment => "payment",
            EntryKind::Refund => "refund",
            EntryKind::Payroll => "payroll",
        },
        source_id: entry.source_id,
        label: entry.label,
        lines: entry
            .lines
            .iter()
            .map(|line| Line {
                account: account_name(line),
                side: if line.side == Side::Debit {
                    "debit"
                } else {
                    "credit"
                },
                amount: line.amount,
                memo: line.memo.clone(),
            })
            .collect(),
    }
}

/// One page of the journal.
#[derive(Debug, Serialize, ToSchema)]
pub struct JournalPage {
    /// The institution's currency.
    pub currency: String,
    /// Today in the institution's time zone, `YYYY-MM-DD`.
    pub today: String,
    /// How many entries the whole period holds, so the page can offer the rest.
    pub total: i64,
    /// This page, dated and ordered so the same period always reads the same way.
    pub entries: Vec<Entry>,
}

/// One page of the period's journal.
#[utoipa::path(
    get,
    path = "/v1/accounting/journal",
    tag = "accounting",
    params(
        ("from" = Option<String>, Query, description = "First day, YYYY-MM-DD (default: the 1st of this month)"),
        ("to" = Option<String>, Query, description = "Last day, YYYY-MM-DD (default: today)"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Entries to skip"),
    ),
    responses(
        (status = 200, body = JournalPage),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn page(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
    params: Params,
) -> Result<Json<JournalPage>, AppError> {
    let query = input::journal_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let currency = currency_of(conn, workspace).await?;
    let today = workspace_now::today(conn, workspace).await?;
    let period = period_of(&query, &today)?;
    let events = journal_events(conn, workspace, &period).await?;
    let entries = journal(&events, Some((&period.from, &period.to)));
    let skip = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let take = usize::try_from(page.limit).unwrap_or(usize::MAX);
    Ok(Json(JournalPage {
        currency,
        today,
        total: i64::try_from(entries.len()).unwrap_or(i64::MAX),
        entries: entries
            .into_iter()
            .skip(skip)
            .take(take)
            .map(entry_of)
            .collect(),
    }))
}

/// A `Content-Disposition` value that keeps the real name, also when it holds accents or other
/// scripts.
fn attachment_header(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if (' '..='~').contains(&c) && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded: String = name
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => char::from(b).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect();
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}

/// The period's journal as a CSV file for the books, one line of each entry per row.
#[utoipa::path(
    get,
    path = "/v1/accounting/journal.csv",
    tag = "accounting",
    params(
        ("from" = Option<String>, Query, description = "First day, YYYY-MM-DD (default: the 1st of this month)"),
        ("to" = Option<String>, Query, description = "Last day, YYYY-MM-DD (default: today)"),
    ),
    responses(
        (status = 200, description = "The file", content_type = "text/csv; charset=utf-8", body = String),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn csv(
    State(state): State<AppState>,
    access: Permitted<AccountingView>,
    params: Params,
) -> Result<Response, AppError> {
    let query = input::period_query(&query_object(&params))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let currency = currency_of(conn, workspace).await?;
    let today = workspace_now::today(conn, workspace).await?;
    let period = period_of(&query, &today)?;
    let events = journal_events(conn, workspace, &period).await?;
    let entries = journal(&events, Some((&period.from, &period.to)));
    let body = csv_of(
        &journal_columns(&currency),
        &journal_rows(&entries, &currency),
    );
    let name = format!("accounting-journal-{}.csv", period.from);
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (header::CONTENT_DISPOSITION, attachment_header(&name)),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
        ],
        body,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::attachment_header;

    #[test]
    fn the_header_keeps_the_real_name_for_those_who_can_read_it() {
        assert_eq!(
            attachment_header("accounting-journal-2026-11-01.csv"),
            "attachment; filename=\"accounting-journal-2026-11-01.csv\"; filename*=UTF-8''accounting-journal-2026-11-01.csv"
        );
        assert_eq!(
            attachment_header("é\"x.csv"),
            "attachment; filename=\"__x.csv\"; filename*=UTF-8''%C3%A9%22x.csv"
        );
    }
}
