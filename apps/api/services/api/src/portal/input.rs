//! The portal's request bodies and query strings, judged as `portal.dto.ts` declared them.
//! `tests/parity/people/portal_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::{
    Checked, PAGE_RULES, Params, Rule, check as check_query,
    pipe::{Check, Kept, Prop, Test, check},
    query_object,
};

static INVITE: [Prop; 1] = [Prop::new(
    "guardianIds",
    &[
        Check::said(Test::Array, "Choose who to invite."),
        Check::said(Test::ArrayMax(50), "Invite at most 50 people at a time."),
        Check::said(Test::EachString, "Choose who to invite."),
    ],
)];

const MONTH: [(&str, Rule); 1] = [("month", Rule::Text(10))];
const TERM_SCOPE: [(&str, Rule); 2] = [("yearId", Rule::Text(64)), ("termId", Rule::Text(64))];

/// The guardians to invite (`GuardianInviteBody`).
pub(super) fn invite_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &INVITE)
}

/// The month of attendance a parent asks for (`MonthQueryDto`).
pub(super) fn month_query(params: &Params) -> Result<Checked, ApiError> {
    check_query(&query_object(params), &MONTH)
}

/// The year and term of a report card (`TermScopeQueryDto`).
pub(super) fn term_scope_query(params: &Params) -> Result<Checked, ApiError> {
    check_query(&query_object(params), &TERM_SCOPE)
}

/// Judges the named DTO; for the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "invite" => invite_body(body).map(Kept::into_value),
        "month" => check_query(body, &MONTH).map(Checked::into_value),
        "scope" => check_query(body, &TERM_SCOPE).map(Checked::into_value),
        _ => check_query(body, &PAGE_RULES).map(Checked::into_value),
    }
}
