//! The notice request bodies and query strings, judged as `notices.dto.ts` declared them.
//! `tests/parity/comms/notices_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::{
    Params,
    pipe::{Check, Kept, Prop, Test, check, text},
    query_object,
};

const PIN_SAID: &str = "Say whether to pin it.";
const ASK_SAID: &str = "Say whether to ask readers to confirm it.";
const CLASSES_SAID: &str = "Choose {group.many} from the list.";
const FEWER_SAID: &str = "Choose fewer {group.many}.";

static NOTICE: [Prop; 8] = [
    Prop::new(
        "title",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(120), "Keep the title under 120 characters."),
        ],
    )
    .optional(),
    text!("body", 50_000),
    text!("audience", 20),
    Prop::new("pinned", &[Check::said(Test::Boolean, PIN_SAID)]).optional(),
    Prop::new(
        "requireAcknowledgement",
        &[Check::said(Test::Boolean, ASK_SAID)],
    )
    .optional(),
    text!("expiresOn", 40),
    Prop::new(
        "classIds",
        &[
            Check::said(Test::Array, CLASSES_SAID),
            Check::said(Test::ArrayMax(100), FEWER_SAID),
            Check::said(Test::EachString, CLASSES_SAID),
        ],
    )
    .optional(),
    Prop::new("publish", &[Check::new(Test::Boolean)]).optional(),
];

const LIMIT: Prop = Prop::new(
    "limit",
    &[
        Check::said(Test::Int, "The page size must be a whole number."),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(200)),
    ],
)
.optional()
.number();
const OFFSET: Prop = Prop::new(
    "offset",
    &[
        Check::said(Test::Int, "The offset must be a whole number."),
        Check::new(Test::Min(0)),
    ],
)
.optional()
.number();

static LIST: [Prop; 6] = [
    text!("status", 20),
    text!("audience", 20),
    text!("sort", 40),
    LIMIT,
    OFFSET,
    Prop::new(
        "q",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(80), "Search for at most 80 characters."),
        ],
    )
    .optional()
    .trim(),
];

static IDS: [Prop; 1] = [Prop::new(
    "ids",
    &[
        Check::new(Test::Array),
        Check::new(Test::ArrayMax(50)),
        Check::new(Test::EachUuid),
    ],
)];

/// The states a reader of a notice may be filtered by.
pub(super) const REACH_STATES: [&str; 4] = ["waiting", "read", "acknowledged", "earlier"];

static REACH: [Prop; 4] = [
    Prop::new("state", &[Check::new(Test::IsIn(&REACH_STATES))])
        .optional()
        .blank_absent(),
    Prop::new(
        "q",
        &[Check::new(Test::IsString), Check::new(Test::MaxLength(80))],
    )
    .optional()
    .blank_absent(),
    LIMIT,
    OFFSET,
];

/// A notice as it is written (`NoticeBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn notice_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &NOTICE)
}

/// The notices list's query string (`NoticesQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn notices_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &LIST)
}

/// The ids a parent says they opened (`NoticeIdsBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn ids_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &IDS)
}

/// The reach list's query string (`ReachQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn reach_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &REACH)
}

/// A query string judged by `judge`.
pub(super) fn query(
    params: &Params,
    judge: fn(&Value) -> Result<Kept, ApiError>,
) -> Result<Kept, ApiError> {
    judge(&query_object(params))
}

/// Judges the named DTO; for the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "notice" => notice_body(body),
        "list" => notices_query(body),
        "ids" => ids_body(body),
        _ => reach_query(body),
    }
    .map(Kept::into_value)
}
