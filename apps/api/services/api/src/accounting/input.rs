//! The accounting routes' query strings, judged as `accounting.dto.ts` declared them.
//! `tests/parity/finance/accounting_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_core::calendar::is_day;
use serde_json::Value;

use crate::{
    fees::{
        Kept,
        request::kit::{Spec, check_all},
    },
    http::{LIMIT, OFFSET},
};

const FROM_SAID: &str = "Choose a start date written as YYYY-MM-DD.";
const TO_SAID: &str = "Choose an end date written as YYYY-MM-DD.";

const PERIOD: [(&str, Spec); 2] = [
    (
        "from",
        Spec::Day {
            optional: true,
            message: FROM_SAID,
        },
    ),
    (
        "to",
        Spec::Day {
            optional: true,
            message: TO_SAID,
        },
    ),
];
const JOURNAL: [(&str, Spec); 4] = [
    PERIOD[0],
    PERIOD[1],
    ("limit", Spec::Declared(&LIMIT)),
    ("offset", Spec::Declared(&OFFSET)),
];

/// The period a read covers (`AccountingPeriodQueryDto`), as an object.
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn period_query(query: &Value) -> Result<Kept, ApiError> {
    check_all(query, &PERIOD)
}

/// One page of the journal: the period and the slice of it (`JournalQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn journal_query(query: &Value) -> Result<Kept, ApiError> {
    check_all(query, &JOURNAL)
}

/// The days a read covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Period {
    /// First day, `YYYY-MM-DD`.
    pub(super) from: String,
    /// Last day, `YYYY-MM-DD`.
    pub(super) to: String,
}

fn real_day(day: &str) -> bool {
    is_day(day) && !day.starts_with("0000")
}

/// The period a read covers. Left out, it is this month so far in the institution's days, which is
/// how an accountant opens the books.
///
/// # Differs from the legacy
///
/// A day shaped like a date that does not exist (`2026-02-30`) reached the database in the legacy and
/// came back as a 500; here it is refused with the sentence for a badly written date.
pub(super) fn period_of(kept: &Kept, today: &str) -> Result<Period, ApiError> {
    let day = |name: &str, said: &str| match kept.text(name) {
        Some(day) if real_day(day) => Ok(Some(day.to_owned())),
        Some(_) => Err(ApiError::invalid(said)),
        None => Ok(None),
    };
    let from = day("from", FROM_SAID)?;
    let to = day("to", TO_SAID)?;
    Ok(Period {
        from: from.unwrap_or_else(|| format!("{}-01", today.get(..7).unwrap_or_default())),
        to: to.unwrap_or_else(|| today.to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_period_defaults_to_this_month_so_far() {
        let none = period_query(&json!({})).unwrap();
        assert_eq!(
            period_of(&none, "2026-11-06").unwrap(),
            Period {
                from: "2026-11-01".into(),
                to: "2026-11-06".into()
            }
        );
        let set = period_query(&json!({"from": "2026-01-01", "to": "2026-01-31"})).unwrap();
        assert_eq!(period_of(&set, "2026-11-06").unwrap().to, "2026-01-31");
    }

    #[test]
    fn a_day_that_does_not_exist_is_refused_in_words_not_by_the_database() {
        let odd = period_query(&json!({"from": "2026-02-30"})).unwrap();
        assert_eq!(
            period_of(&odd, "2026-11-06").unwrap_err().to_string(),
            FROM_SAID
        );
        let odd = period_query(&json!({"to": "2026-13-01"})).unwrap();
        assert_eq!(
            period_of(&odd, "2026-11-06").unwrap_err().to_string(),
            TO_SAID
        );
    }
}
