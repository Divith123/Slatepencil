//! The bodies of the academic-year endpoints.

use api_contract::ApiError;
use domain_academic::years::read_date;
use serde_json::Value;

use crate::http::{Checked, Field, Rule, check};

const WEEK: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// An academic year as it is added or changed.
const YEAR: [(&str, Rule); 5] = [
    ("name", Rule::Text(60)),
    ("startDate", Rule::Text(40)),
    ("endDate", Rule::Text(40)),
    (
        "workingWeek",
        Rule::List {
            allowed: &WEEK,
            max: 7,
        },
    ),
    ("saturdayOff", Rule::Text(20)),
];

/// A term: its own fields come before the year's, as the legacy's subclass listed them.
const PERIOD: [(&str, Rule); 8] = [
    ("type", Rule::Text(20)),
    ("sequence", Rule::Whole),
    ("status", Rule::Text(20)),
    YEAR[0],
    YEAR[1],
    YEAR[2],
    YEAR[3],
    YEAR[4],
];

const REOPEN: [(&str, Rule); 1] = [("reason", Rule::Text(400))];

/// Checks the body of a year.
///
/// # Errors
///
/// The sentence for the first field that is wrong.
pub fn year_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &YEAR)
}

/// Checks the body of a term.
///
/// # Errors
///
/// The sentence for the first field that is wrong.
pub fn period_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &PERIOD)
}

/// Checks the body that reopens a closed year.
///
/// # Errors
///
/// The sentence for the first field that is wrong.
pub fn reopen_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &REOPEN)
}

/// `Field` as the optional value `read_date` and `label` take: absent is `None`, `null` is a `null`.
pub(super) fn value(field: Field<'_>) -> Option<&Value> {
    match field {
        Field::Missing => None,
        Field::Null => Some(&Value::Null),
        Field::Set(v) => Some(v),
    }
}

/// A date of the request, or the sentence for a bad one.
pub(super) fn date_field(field: Field<'_>, name: &str) -> Result<String, ApiError> {
    read_date(value(field)).ok_or_else(|| ApiError::invalid(format!("{name} is not a valid date.")))
}
