//! The forms query strings, judged as `forms.dto.ts` declared them.

use api_contract::ApiError;
use serde_json::Value;

use crate::{
    admissions::input::blank_is_absent,
    http::{Check, Checked, Declared, PAGE_RULES, Params, Rule, Test, check, query_object},
};

const KINDS: [&str; 4] = ["form", "survey", "poll", "consent"];
const STATUSES: [&str; 3] = ["draft", "open", "closed"];
const STATES: [&str; 7] = [
    "waiting",
    "answered",
    "given",
    "declined",
    "withdrawn",
    "renew",
    "erased",
];

const QUERY_TEXT: Declared<'static> = Declared {
    optional: true,
    trim: true,
    number: false,
    checks: &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
};

/// The forms list's query string (`FormQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn forms_query(query: &Value) -> Result<Checked, ApiError> {
    const STATUS: Declared<'static> = Declared {
        optional: true,
        trim: false,
        number: false,
        checks: &[Check::new(Test::IsIn(&STATUSES))],
    };
    const KIND_FILTER: Declared<'static> = Declared {
        optional: true,
        trim: false,
        number: false,
        checks: &[Check::new(Test::IsIn(&KINDS))],
    };
    check(
        &blank_is_absent(query, &["status", "kind", "q"]),
        &[
            ("status", Rule::Declared(&STATUS)),
            ("kind", Rule::Declared(&KIND_FILTER)),
            ("q", Rule::Declared(&QUERY_TEXT)),
            PAGE_RULES[0],
            PAGE_RULES[1],
        ],
    )
}

/// The recipients list's query string (`RecipientQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn recipients_query(query: &Value) -> Result<Checked, ApiError> {
    const STATE: Declared<'static> = Declared {
        optional: true,
        trim: false,
        number: false,
        checks: &[Check::new(Test::IsIn(&STATES))],
    };
    check(
        &blank_is_absent(query, &["state", "q"]),
        &[
            ("state", Rule::Declared(&STATE)),
            ("q", Rule::Declared(&QUERY_TEXT)),
            PAGE_RULES[0],
            PAGE_RULES[1],
        ],
    )
}

/// The responses list's query string (`PageQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn page_query(query: &Value) -> Result<Checked, ApiError> {
    check(query, &PAGE_RULES)
}

/// A query string judged by `judge`.
pub(in crate::forms) fn run(
    params: &Params,
    judge: fn(&Value) -> Result<Checked, ApiError>,
) -> Result<Checked, ApiError> {
    judge(&query_object(params))
}
