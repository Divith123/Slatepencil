//! The attendance request bodies and query strings, judged as `attendance.dto.ts` declared them.
//! `tests/parity/academic/attendance_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_academic::attendance::{SaveOptions, save_options};
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, text};

const STUDENT_ENTRY_SAID: &str = "One of those {person.many} is not in this register.";
const STATUS_SAID: &str = "Mark each {person} present, absent, late or on leave.";

static ENTRY: [Prop; 3] = [
    Prop::new(
        "studentId",
        &[
            Check::said(Test::IsString, STUDENT_ENTRY_SAID),
            Check::new(Test::MaxLength(64)),
        ],
    ),
    Prop::new(
        "status",
        &[
            Check::said(Test::IsString, STATUS_SAID),
            Check::new(Test::MaxLength(20)),
        ],
    )
    .valid_if(crate::http::pipe::not_null),
    Prop::new(
        "note",
        &[Check::new(Test::IsString), Check::new(Test::MaxLength(200))],
    )
    .optional()
    .trim(),
];

const CLASS_ID: Prop = text!("classId", 64);
const SECTION_ID: Prop = text!("sectionId", 64);
const DATE: Prop = Prop::new("date", &[Check::new(Test::IsoDate)]).optional();
const ENTRY_ID: Prop = Prop::new(
    "entryId",
    &[
        Check::said(Test::IsString, "Choose the lesson."),
        Check::new(Test::MaxLength(64)),
    ],
);

const BLANK_SECTION: Prop = Prop::new(
    "sectionId",
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(64))],
)
.optional()
.blank_absent();
const ENTRIES: Prop = Prop::new(
    "entries",
    &[
        Check::said(Test::Array, "There are no marks to save."),
        Check::said(
            Test::ArrayMax(500),
            "A register holds at most 500 {person.many}.",
        ),
    ],
)
.optional()
.nested(&ENTRY);
const REVISION: Prop = Prop::new(
    "revision",
    &[
        Check::said(
            Test::Int,
            "The register has changed since it was opened. Reload it.",
        ),
        Check::new(Test::Min(0)),
    ],
)
.optional()
.number();
const REASON: Prop = Prop::new(
    "reason",
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(200))],
)
.optional()
.trim();
const REGISTER_DATE: Prop = text!("date", 40);
const BATCH_ID: Prop = text!("batchId", 64);

static REGISTER: [Prop; 7] = [
    REGISTER_DATE,
    CLASS_ID,
    BLANK_SECTION,
    ENTRIES,
    REVISION,
    BATCH_ID,
    REASON,
];

static PERIOD_REGISTER: [Prop; 8] = [
    ENTRY_ID,
    REGISTER_DATE,
    CLASS_ID,
    BLANK_SECTION,
    ENTRIES,
    REVISION,
    BATCH_ID,
    REASON,
];

static REGISTER_QUERY: [Prop; 3] = [CLASS_ID, SECTION_ID, DATE];
static PERIOD_REGISTER_QUERY: [Prop; 4] = [ENTRY_ID, CLASS_ID, SECTION_ID, DATE];
static DATE_QUERY: [Prop; 1] = [DATE];
static POSTING_QUERY: [Prop; 1] = [text!("days", 2)];
static HISTORY_QUERY: [Prop; 2] = [
    Prop::new("from", &[Check::new(Test::IsoDate)]).optional(),
    Prop::new("to", &[Check::new(Test::IsoDate)]).optional(),
];
static REPORT_QUERY: [Prop; 8] = [
    CLASS_ID,
    Prop::new("from", &[Check::new(Test::IsoDate)]).optional(),
    Prop::new("to", &[Check::new(Test::IsoDate)]).optional(),
    text!("below", 10),
    text!("sort", 40),
    Prop::new(
        "limit",
        &[
            Check::said(Test::Int, "The page size must be a whole number."),
            Check::new(Test::Min(1)),
            Check::new(Test::Max(200)),
        ],
    )
    .optional()
    .number(),
    Prop::new(
        "offset",
        &[
            Check::said(Test::Int, "The offset must be a whole number."),
            Check::new(Test::Min(0)),
        ],
    )
    .optional()
    .number(),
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

/// One register's marks (`RegisterBody`).
pub(super) fn register_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &REGISTER)
}

/// One lesson's marks (`PeriodRegisterBody`).
pub(super) fn period_register_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PERIOD_REGISTER)
}

/// Which register to read (`RegisterQueryDto`).
pub(super) fn register_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &REGISTER_QUERY)
}

/// Which lesson's register to read (`PeriodRegisterQueryDto`).
pub(super) fn period_register_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &PERIOD_REGISTER_QUERY)
}

/// A day (`DateQueryDto`).
pub(super) fn date_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &DATE_QUERY)
}

/// How far back to count (`PostingQueryDto`).
pub(super) fn posting_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &POSTING_QUERY)
}

/// A student's stretch of days (`HistoryQueryDto`).
pub(super) fn history_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &HISTORY_QUERY)
}

/// The report's filters, order and page (`AttendanceReportQueryDto`).
pub(super) fn report_query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &REPORT_QUERY)
}

/// What a save carries besides the marks.
pub(super) fn options_of(kept: &Kept) -> SaveOptions {
    save_options(
        kept.whole("revision"),
        kept.text("batchId"),
        kept.text("reason"),
    )
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "register" => register_body(body),
        "periodRegister" => period_register_body(body),
        "registerQuery" => register_query(body),
        "periodRegisterQuery" => period_register_query(body),
        "dateQuery" => date_query(body),
        "postingQuery" => posting_query(body),
        "historyQuery" => history_query(body),
        _ => report_query(body),
    }
    .map(Kept::into_value)
}
