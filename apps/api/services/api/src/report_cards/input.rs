//! The report-card routes' request bodies and query strings, judged as `report-cards.dto.ts`
//! declared them. `tests/parity/academic/report_cards_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check as check_body};
use crate::http::{Checked, Params, Rule, check, query_object};

const YEAR_TERM: [(&str, Rule); 2] = [("yearId", Rule::Text(64)), ("termId", Rule::Text(64))];
const SCOPE: [(&str, Rule); 2] = YEAR_TERM;
const CLASS_SCOPE: [(&str, Rule); 3] = [
    ("classId", Rule::Text(64)),
    ("yearId", Rule::Text(64)),
    ("termId", Rule::Text(64)),
];
const OVERVIEW: [(&str, Rule); 4] = [
    ("first", Rule::Text(20)),
    ("yearId", Rule::Text(64)),
    ("termId", Rule::Text(64)),
    ("classId", Rule::Text(64)),
];
const RELEASE: [(&str, Rule); 3] = [
    ("yearId", Rule::Text(64)),
    ("termId", Rule::Text(64)),
    ("classId", Rule::Text(64)),
];

static REMARKS: [Prop; 2] = [
    Prop::new(
        "teacher",
        &[
            Check::said(Test::IsString, "The {staff}'s remark must be text."),
            Check::said(Test::MaxLength(600), "Keep a remark under 600 characters."),
        ],
    )
    .optional(),
    Prop::new(
        "principal",
        &[
            Check::said(Test::IsString, "The {head}'s remark must be text."),
            Check::said(Test::MaxLength(600), "Keep a remark under 600 characters."),
        ],
    )
    .optional(),
];

/// The year and term a card or a remark belongs to (`ScopeQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn scope_query(params: &Params) -> Result<Checked, ApiError> {
    check(&query_object(params), &SCOPE)
}

/// A group's scope (`ClassScopeQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn class_scope_query(params: &Params) -> Result<Checked, ApiError> {
    check(&query_object(params), &CLASS_SCOPE)
}

/// The overview's query string (`OverviewQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn overview_query(params: &Params) -> Result<Checked, ApiError> {
    check(&query_object(params), &OVERVIEW)
}

/// Sharing a group's cards, or taking them back (`ReleaseBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn release_body(body: &Value) -> Result<Checked, ApiError> {
    check(body, &RELEASE)
}

/// The remarks written for one student (`RemarksBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn remarks_body(body: &Value) -> Result<Kept, ApiError> {
    check_body(body, &REMARKS)
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "scope" => check(body, &SCOPE).map(Checked::into_value),
        "classScope" => check(body, &CLASS_SCOPE).map(Checked::into_value),
        "overview" => check(body, &OVERVIEW).map(Checked::into_value),
        "release" => release_body(body).map(Checked::into_value),
        _ => remarks_body(body).map(Kept::into_value),
    }
}
