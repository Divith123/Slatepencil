//! Receipts, newest first, searched by student, receipt number or reference.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_core::{calendar::is_day, text::is_js_space};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::fees::{
    FeesView, payments::receipt::LOCAL_ZONE, payments::steps, request::input::METHODS,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern},
    state::AppState,
};

const SEARCH_MAX: usize = 80;

/// A row of the receipts list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRow {
    /// The payment.
    pub id: String,
    /// The number on the receipt.
    pub receipt_number: i32,
    /// The student, or `null` once their record is gone.
    pub student_id: Option<String>,
    /// The name as it was when paid.
    pub student_name: String,
    /// The admission number as it was.
    pub admission_number: String,
    /// The class as it was.
    pub class_name: String,
    /// Minor units.
    pub amount: i64,
    /// How it was paid.
    pub method: String,
    /// `YYYY-MM-DD`.
    pub paid_on: String,
    /// A cheque number or transaction id.
    pub reference: String,
    /// Who took the money.
    pub received_by_name: String,
    /// When it was voided, ISO 8601, or `null`.
    pub voided_at: Option<String>,
    /// The date it was matched, in the institution's time zone.
    pub reconciled_on: Option<String>,
}

/// A page of receipts and what the filter adds up to.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentList {
    /// This page.
    pub payments: Vec<PaymentRow>,
    /// How many receipts match the filter, across all pages.
    pub total: i64,
    /// What the matching receipts took, voided ones excluded (minor units).
    pub collected: i64,
    /// The institution's currency.
    pub currency: String,
    /// Today in the institution's time zone.
    pub today: String,
}

/// The filter, with each value already checked.
struct Filter {
    pattern: Option<String>,
    digits: Option<i32>,
    method: Option<String>,
    status: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

/// `R-0042`, `r42` or `42` as a receipt number: `^(?:r-?)?(\d{1,9})$`, case-insensitive.
fn receipt_digits(text: &str) -> Option<i32> {
    let rest = text
        .strip_prefix(['r', 'R'])
        .map_or(text, |r| r.strip_prefix('-').unwrap_or(r));
    (!rest.is_empty() && rest.len() <= 9 && rest.bytes().all(|b| b.is_ascii_digit()))
        .then(|| rest.parse().ok())
        .flatten()
}

/// A day the filter honours: a real day in the years 2000 to 2100. Anything else is ignored, as the
/// legacy ignored it.
fn honoured_day(text: &str) -> Option<String> {
    let year = text.get(..4).and_then(|y| y.parse::<u32>().ok())?;
    (is_day(text) && (2000..=2100).contains(&year)).then(|| text.to_owned())
}

fn shape_ok(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn filter_of(params: &Params) -> Result<Filter, ApiError> {
    let text = params
        .get("q")
        .unwrap_or_default()
        .trim_matches(is_js_space);
    if text.encode_utf16().count() > SEARCH_MAX {
        return Err(ApiError::invalid("Search for at most 80 characters."));
    }
    let method = match params.get("method") {
        Some(m) if METHODS.contains(&m) => Some(m.to_owned()),
        Some(_) => {
            return Err(ApiError::invalid(format!(
                "method must be one of the following values: {}",
                METHODS.join(", ")
            )));
        }
        None => None,
    };
    let status = match params.get("status") {
        Some(s @ ("valid" | "voided")) => Some(s.to_owned()),
        Some(_) => {
            return Err(ApiError::invalid(
                "status must be one of the following values: valid, voided",
            ));
        }
        None => None,
    };
    let day = |name: &str| -> Result<Option<String>, ApiError> {
        match params.get(name) {
            Some(d) if !shape_ok(d) => Err(ApiError::invalid("Use a date written as YYYY-MM-DD.")),
            Some(d) => Ok(honoured_day(d)),
            None => Ok(None),
        }
    };
    Ok(Filter {
        pattern: (!text.is_empty()).then(|| like_pattern(text)),
        digits: receipt_digits(text),
        method,
        status,
        from: day("from")?,
        to: day("to")?,
    })
}

/// The columns of a [`PaymentRow`], for a select from `fee_payment p join workspace w`.
pub(in crate::fees) fn row_columns() -> String {
    format!(
        "p.id, p.receipt_number, p.student_id, p.student_name, p.admission_number, p.class_name, p.amount,
                p.method, p.paid_on::text as paid_on, p.reference, p.received_by_name,
                to_char(p.voided_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as voided_at,
                to_char((p.reconciled_at at time zone 'UTC') at time zone ({LOCAL_ZONE}), 'YYYY-MM-DD') as reconciled_on"
    )
}

const WHERE: &str = "p.workspace_id = $1
   and ($2::text is null or p.student_name ilike $2 or p.admission_number ilike $2 or p.reference ilike $2
        or ($3::int is not null and p.receipt_number = $3))
   and ($4::text is null or p.method = $4)
   and ($5::text is null or ($5 = 'voided' and p.voided_at is not null) or ($5 = 'valid' and p.voided_at is null))
   and ($6::date is null or p.paid_on >= $6::date)
   and ($7::date is null or p.paid_on <= $7::date)";

/// Receipts, newest first, searched and filtered.
#[utoipa::path(
    get,
    path = "/v1/fees/payments",
    tag = "fees",
    params(
        ("q" = Option<String>, Query, description = "Student name, admission number, reference or receipt number (at most 80 characters)"),
        ("method" = Option<String>, Query, description = "cash, cheque, bank-transfer, card, online or other"),
        ("status" = Option<String>, Query, description = "valid or voided"),
        ("from" = Option<String>, Query, description = "First day paid, YYYY-MM-DD"),
        ("to" = Option<String>, Query, description = "Last day paid, YYYY-MM-DD"),
        ("limit" = Option<i64>, Query, description = "Page size, 1 to 200 (default 100)"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = PaymentList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn handler(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
    params: Params,
) -> Result<Json<PaymentList>, AppError> {
    let page = Page::validated(&params, PageBounds::default())?;
    let filter = filter_of(&params)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (currency, today) = steps::settings(conn, workspace).await?;

    let rows: Vec<PaymentRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {}
           from fee_payment p join workspace w on w.id = p.workspace_id
          where {WHERE}
          order by p.paid_on desc, p.receipt_number desc
          limit $8 offset $9",
        row_columns()
    )))
    .bind(workspace)
    .bind(&filter.pattern)
    .bind(filter.digits)
    .bind(&filter.method)
    .bind(&filter.status)
    .bind(&filter.from)
    .bind(&filter.to)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let (total, collected): (i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select count(*)::bigint, coalesce(sum(p.amount) filter (where p.voided_at is null), 0)::bigint
           from fee_payment p where {WHERE}"
    )))
    .bind(workspace)
    .bind(&filter.pattern)
    .bind(filter.digits)
    .bind(&filter.method)
    .bind(&filter.status)
    .bind(&filter.from)
    .bind(&filter.to)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(PaymentList {
        payments: rows,
        total,
        collected,
        currency,
        today,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_numbers_are_read_from_r_dash_forms() {
        for (text, want) in [
            ("42", Some(42)),
            ("R-0042", Some(42)),
            ("r42", Some(42)),
            ("r-7", Some(7)),
            ("123456789", Some(123_456_789)),
            ("1234567890", None),
            ("r", None),
            ("", None),
            ("R--1", None),
            ("4 2", None),
            ("abc", None),
        ] {
            assert_eq!(receipt_digits(text), want, "{text:?}");
        }
    }

    #[test]
    fn dates_outside_the_honoured_years_are_ignored_not_refused() {
        assert_eq!(honoured_day("2026-11-07").as_deref(), Some("2026-11-07"));
        assert_eq!(honoured_day("1999-12-31"), None);
        assert_eq!(honoured_day("2101-01-01"), None);
        assert_eq!(honoured_day("2026-02-30"), None);
        assert!(shape_ok("2026-02-30") && !shape_ok("2026-2-3"));
    }
}
