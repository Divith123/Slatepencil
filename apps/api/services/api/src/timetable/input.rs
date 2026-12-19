//! The timetable's request bodies and query strings, judged as `timetable.dto.ts` declared them.
//! `tests/parity/academic/timetable_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_academic::timetable::{PeriodInput, Sent};
use domain_core::text::{is_js_space, js_number};
use serde_json::Value;

use crate::http::Field;
use crate::http::pipe::{Check, Kept, Prop, Test, check, not_null_or_blank, text};

const NAME: Prop = text!("name", 40);
const START: Prop = text!("startTime", 10);
const END: Prop = text!("endTime", 10);
const IS_BREAK: Prop = Prop::new(
    "isBreak",
    &[Check::said(Test::Boolean, "Say whether this is a break.")],
)
.optional();
static PERIOD: [Prop; 4] = [NAME, IS_BREAK, START, END];

const BREAK_AFTER: Prop = Prop::new("breakAfter", &[Check::new(Test::NumberLike)])
    .optional()
    .valid_if(not_null_or_blank);
const BREAK_MINUTES: Prop = Prop::new(
    "breakMinutes",
    &[Check::said(
        Test::NumberLike,
        "A break lasts between 5 and 120 minutes.",
    )],
)
.optional()
.valid_if(not_null_or_blank);
static GENERATE: [Prop; 6] = [
    text!("start", 10),
    Prop::new(
        "lessonMinutes",
        &[Check::said(
            Test::NumberLike,
            "A lesson lasts between 10 and 180 minutes.",
        )],
    )
    .optional(),
    Prop::new(
        "lessons",
        &[Check::said(
            Test::NumberLike,
            "A day has between 1 and 14 lessons.",
        )],
    )
    .optional(),
    BREAK_AFTER,
    BREAK_MINUTES,
    Prop::new("dryRun", &[Check::new(Test::Boolean)]).optional(),
];

static SUBJECT: [Prop; 3] = [
    Prop::new(
        "names",
        &[Check::said(Test::TextOrTexts, "Give the {subject} a name.")],
    )
    .optional(),
    Prop::new(
        "name",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(60),
                "Keep {subject} names under 60 characters.",
            ),
        ],
    )
    .optional(),
    text!("code", 12),
];

const CLASS_ID: Prop = text!("classId", 64);
const SECTION_ID: Prop = text!("sectionId", 64);
const DAY: Prop = text!("day", 10);
const PERIOD_ID: Prop = text!("periodId", 64);
static SLOT_PLACE: [Prop; 4] = [CLASS_ID, SECTION_ID, DAY, PERIOD_ID];
static SLOT: [Prop; 7] = [
    text!("subjectId", 64),
    text!("teacherId", 64),
    text!("room", 30),
    CLASS_ID,
    SECTION_ID,
    DAY,
    PERIOD_ID,
];
static GRID: [Prop; 3] = [CLASS_ID, SECTION_ID, text!("first", 20)];

const DATE_OPTIONAL: Prop = Prop::new("date", &[Check::new(Test::IsoDate)]).optional();
static COVER_QUERY: [Prop; 1] = [DATE_OPTIONAL];
const DATE: Prop = Prop::new("date", &[Check::new(Test::IsoDate)]);
static COVER_PLACE: [Prop; 4] = [CLASS_ID, SECTION_ID, PERIOD_ID, DATE];
static COVER: [Prop; 6] = [
    text!("substituteId", 64),
    Prop::new(
        "reason",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(120),
                "Keep the reason under 120 characters.",
            ),
        ],
    )
    .optional(),
    CLASS_ID,
    SECTION_ID,
    PERIOD_ID,
    DATE,
];

/// A period (`PeriodBody`).
pub(super) fn period_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PERIOD)
}

/// A whole day to lay out (`GenerateDayBody`).
pub(super) fn generate_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &GENERATE)
}

/// One subject or several (`SubjectBody`).
pub(super) fn subject_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &SUBJECT)
}

/// Where a lesson sits (`SlotPlaceBody`).
pub(super) fn slot_place_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &SLOT_PLACE)
}

/// A lesson (`SlotBody`).
pub(super) fn slot_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &SLOT)
}

/// A section's week (`GridQueryDto`).
pub(super) fn grid_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &GRID)
}

/// One cell of a week (`SlotQueryDto`).
pub(super) fn slot_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &SLOT_PLACE)
}

/// The date whose lessons are asked for (`CoverQueryDto`).
pub(super) fn cover_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &COVER_QUERY)
}

/// One lesson on one date (`CoverPlaceBody`).
pub(super) fn cover_place_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &COVER_PLACE)
}

/// Cover for one lesson on one date (`CoverBody`).
pub(super) fn cover_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &COVER)
}

/// A text field that names a group, a period or a member: the text when it is not empty
/// (the legacy `idOf`).
pub(super) fn id_of<'a>(kept: &'a Kept, name: &str) -> Option<&'a str> {
    kept.text(name).filter(|text| !text.is_empty())
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "period" => period_body(body),
        "generate" => generate_body(body),
        "subject" => subject_body(body),
        "slotPlace" => slot_place_body(body),
        "slot" => slot_body(body),
        "grid" => grid_query(body),
        "slotQuery" => slot_query(body),
        "coverQuery" => cover_query(body),
        "coverPlace" => cover_place_body(body),
        _ => cover_body(body),
    }
    .map(Kept::into_value)
}

/// What the body said about a text field the way the service read it: `null` is an empty text.
fn typed(kept: &Kept, name: &str) -> Option<String> {
    match kept.field(name) {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(value.as_str().unwrap_or_default().to_owned()),
    }
}

/// What a period body says (see [`period_body`]).
pub(super) fn period_input(kept: &Kept) -> PeriodInput {
    PeriodInput {
        name: typed(kept, "name"),
        start_time: typed(kept, "startTime"),
        end_time: typed(kept, "endTime"),
        is_break: match kept.field("isBreak") {
            Field::Missing => Sent::Missing,
            Field::Null => Sent::Null,
            Field::Set(value) => Sent::Flag(value.as_bool().unwrap_or(false)),
        },
    }
}

/// JavaScript's `Number(value)` for what the pipe let through (`NaN` when the body did not say).
fn number_of(value: Option<&Value>) -> f64 {
    match value {
        None => f64::NAN,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(text)) => js_number(text.trim_matches(is_js_space)).unwrap_or(f64::NAN),
        Some(_) => 0.0,
    }
}

/// A day to lay out, as the body asked.
pub(super) struct Generate {
    pub(super) start: Option<String>,
    pub(super) lesson_minutes: f64,
    pub(super) lessons: f64,
    pub(super) break_after: Option<f64>,
    pub(super) break_minutes: f64,
    pub(super) dry_run: bool,
}

/// What a generate body asks (see [`generate_body`]). A break is asked for unless `breakAfter` is
/// absent, `null` or empty.
pub(super) fn generate_request(kept: &Kept) -> Generate {
    let get = |name: &str| kept.0.get(name);
    let wants_break = get("breakAfter").is_some_and(|v| !v.is_null() && v.as_str() != Some(""));
    Generate {
        start: kept.text("start").map(str::to_owned),
        lesson_minutes: number_of(get("lessonMinutes")),
        lessons: number_of(get("lessons")),
        break_after: wants_break.then(|| number_of(get("breakAfter"))),
        break_minutes: number_of(get("breakMinutes")),
        dry_run: kept.flag("dryRun") == Some(true),
    }
}
