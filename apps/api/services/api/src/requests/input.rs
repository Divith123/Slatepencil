//! The requests bodies and query strings, judged as `requests.dto.ts` declared them.
//! `tests/parity/comms/requests_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_operations::requests::{STATUSES, TYPE_IDS};
use serde_json::{Map, Value};

use crate::{
    admissions::input::blank_is_absent,
    http::{
        Check, Checked, Declared, PAGE_RULES, Params, Rule, SEARCH_RULE, Test, check, judge,
        query_object,
    },
};

const PRIORITIES: [&str; 2] = ["normal", "urgent"];
const CHANNELS: [&str; 4] = ["desk", "portal", "phone", "email"];
const QUEUES: [&str; 3] = ["needs-me", "all", "mine"];
const SORTS: [&str; 2] = ["due", "newest"];

const fn optional(checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional: true,
        trim: false,
        number: false,
        checks,
    }
}

pub(super) const fn trimmed(optional: bool, checks: &'static [Check]) -> Declared<'static> {
    Declared {
        optional,
        trim: true,
        number: false,
        checks,
    }
}

const TYPE: Declared<'static> = Declared {
    optional: false,
    trim: false,
    number: false,
    checks: &[Check::said(
        Test::IsIn(&TYPE_IDS),
        "Choose what the request is about.",
    )],
};
const SUBJECT: Declared<'static> = trimmed(
    false,
    &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(120), "Keep the title under 120 characters."),
    ],
);
const DETAILS: Declared<'static> = trimmed(
    true,
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(4000),
            "Keep the details under 4,000 characters.",
        ),
    ],
);
const STUDENT: Declared<'static> =
    optional(&[Check::new(Test::IsString), Check::new(Test::MaxLength(80))]);
const PRIORITY: Declared<'static> = optional(&[Check::new(Test::IsIn(&PRIORITIES))]);
const CHANNEL: Declared<'static> = optional(&[Check::new(Test::IsIn(&CHANNELS))]);

/// What a request body said.
#[derive(Debug, Default)]
pub struct RequestPatch {
    /// The word of the type.
    pub kind: String,
    /// What it is about, trimmed.
    pub subject: String,
    /// The details, trimmed.
    pub details: Option<String>,
    /// The student it is about.
    pub student_id: Option<String>,
    /// The first day of a leave.
    pub from_date: Option<String>,
    /// The last day of a leave.
    pub to_date: Option<String>,
    /// `normal` or `urgent`.
    pub priority: Option<String>,
    /// Where it came in.
    pub channel: Option<String>,
}

fn iso_date(raw: Option<&Value>) -> Result<Option<Value>, ApiError> {
    match raw {
        None | Some(Value::Null) => Ok(raw.cloned()),
        Some(Value::String(day))
            if day.len() == 10
                && day.bytes().enumerate().all(|(i, c)| {
                    if matches!(i, 4 | 7) {
                        c == b'-'
                    } else {
                        c.is_ascii_digit()
                    }
                }) =>
        {
            Ok(raw.cloned())
        }
        Some(_) => Err(ApiError::invalid("Use a date written as YYYY-MM-DD.")),
    }
}

/// Keeps `value` under `name` when the field was judged present.
pub(super) fn keep(kept: &mut Map<String, Value>, name: &str, value: Option<Value>) {
    if let Some(value) = value {
        kept.insert(name.to_owned(), value);
    }
}

fn parse_request(map: &Map<String, Value>) -> Result<Map<String, Value>, ApiError> {
    let get = |name: &str| map.get(name);
    let mut kept = Map::new();
    keep(&mut kept, "type", judge("type", get("type"), &TYPE)?);
    keep(
        &mut kept,
        "subject",
        judge("subject", get("subject"), &SUBJECT)?,
    );
    keep(
        &mut kept,
        "details",
        judge("details", get("details"), &DETAILS)?,
    );
    keep(
        &mut kept,
        "studentId",
        judge("studentId", get("studentId"), &STUDENT)?,
    );
    keep(&mut kept, "fromDate", iso_date(get("fromDate"))?);
    keep(&mut kept, "toDate", iso_date(get("toDate"))?);
    keep(
        &mut kept,
        "priority",
        judge("priority", get("priority"), &PRIORITY)?,
    );
    keep(
        &mut kept,
        "channel",
        judge("channel", get("channel"), &CHANNEL)?,
    );
    Ok(kept)
}

pub(super) fn with_object<T>(
    body: &Value,
    parse: fn(&Map<String, Value>) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    match body {
        Value::Object(map) => parse(map),
        Value::Null => parse(&Map::new()),
        _ => {
            parse(&Map::new())?;
            Err(ApiError::invalid("Validation failed (object is expected)"))
        }
    }
}

/// The fields of a request body that passed, as the legacy validation pipe kept them. An empty
/// string in `studentId`, `fromDate` or `toDate` means "not given".
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn request_kept(body: &Value) -> Result<Value, ApiError> {
    with_object(
        &blank_is_absent(body, &["studentId", "fromDate", "toDate"]),
        parse_request,
    )
    .map(Value::Object)
}

pub(super) fn text(kept: &Map<String, Value>, name: &str) -> Option<String> {
    kept.get(name)?.as_str().map(str::to_owned)
}

/// A new request, from the desk or the portal (`RequestBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn request_body(body: &Value) -> Result<RequestPatch, ApiError> {
    let Value::Object(kept) = request_kept(body)? else {
        return Ok(RequestPatch::default());
    };
    Ok(RequestPatch {
        kind: text(&kept, "type").unwrap_or_default(),
        subject: text(&kept, "subject").unwrap_or_default(),
        details: text(&kept, "details"),
        student_id: text(&kept, "studentId"),
        from_date: text(&kept, "fromDate"),
        to_date: text(&kept, "toDate"),
        priority: text(&kept, "priority"),
        channel: text(&kept, "channel"),
    })
}

pub use super::handling::actions_input::{
    Comment, Decision, assign_body, assign_kept, comment_body, comment_kept, decision_body,
    decision_kept, escalate_body, escalate_kept, reply_body, reply_kept,
};

/// The requests list's query string (`RequestsQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub fn requests_query(query: &Value) -> Result<Checked, ApiError> {
    const QUEUE: Declared<'static> = optional(&[Check::new(Test::IsIn(&QUEUES))]);
    const SORT: Declared<'static> = optional(&[Check::new(Test::IsIn(&SORTS))]);
    const TYPE_FILTER: Declared<'static> = optional(&[Check::new(Test::IsIn(&TYPE_IDS))]);
    const STATUS: Declared<'static> = optional(&[Check::new(Test::IsIn(&STATUSES))]);
    check(
        &blank_is_absent(query, &["type", "status"]),
        &[
            ("queue", Rule::Declared(&QUEUE)),
            ("type", Rule::Declared(&TYPE_FILTER)),
            ("status", Rule::Declared(&STATUS)),
            ("sort", Rule::Declared(&SORT)),
            PAGE_RULES[0],
            PAGE_RULES[1],
            SEARCH_RULE,
        ],
    )
}

/// A query string judged by `judge`.
pub(super) fn query(
    params: &Params,
    judge: fn(&Value) -> Result<Checked, ApiError>,
) -> Result<Checked, ApiError> {
    judge(&query_object(params))
}
