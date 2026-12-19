//! The request bodies and query strings of the records routes, judged as `records.dto.ts`
//! declared them. `tests/parity/platform/records_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, text};

static NOTE: [Prop; 2] = [text!("title", 120), text!("body", 50_000)];

static TASK: [Prop; 5] = [
    text!("title", 120),
    text!("body", 50_000),
    text!("status", 20),
    text!("dueOn", 40),
    text!("assigneeId", 64),
];

static ATTENDEE: [Prop; 2] = [text!("name", 80), text!("role", 40)];

static MEETING: [Prop; 8] = [
    text!("title", 120),
    text!("heldOn", 40),
    text!("startTime", 10),
    text!("endTime", 10),
    text!("location", 120),
    text!("notes", 50_000),
    text!("status", 20),
    Prop::new(
        "attendees",
        &[
            Check::said(Test::Array, "Attendees must be a list."),
            Check::said(Test::ArrayMax(20), "Invite at most 20 people."),
        ],
    )
    .optional()
    .nested(&ATTENDEE),
];

static TIMELINE: [Prop; 2] = [
    Prop::new(
        "limit",
        &[
            Check::new(Test::Int),
            Check::new(Test::Min(1)),
            Check::new(Test::Max(200)),
        ],
    )
    .optional()
    .number(),
    text!("before", 40),
];

static FILE_NAME: [Prop; 1] = [text!("name", 255)];

/// A note on a record (`NoteBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn note_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &NOTE)
}

/// A task on a record (`TaskBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn task_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &TASK)
}

/// A meeting about a record (`MeetingBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn meeting_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &MEETING)
}

/// A page of the timeline, older than a moment (`TimelineQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn timeline_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &TIMELINE)
}

/// The name of a file sent as the body (`FileNameQueryDto`).
///
/// # Errors
///
/// The sentence of the parameter if it is wrong.
pub(super) fn file_name_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &FILE_NAME)
}

/// The kept fields of one of the records request bodies or query strings, named as the DTOs are,
/// for the parity test against the legacy pipe.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "note" => note_body(body),
        "task" => task_body(body),
        "meeting" => meeting_body(body),
        "timeline" => timeline_query(body),
        _ => file_name_query(body),
    }
    .map(Kept::into_value)
}
