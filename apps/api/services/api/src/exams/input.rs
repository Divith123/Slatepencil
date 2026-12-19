//! The exam routes' request bodies and query strings, judged as `exams.dto.ts` declared them, and
//! the readers the services applied to what passed. `tests/parity/academic/exams_dto.rs` holds each DTO to the
//! legacy pipe on seeded input.

use api_contract::ApiError;
use domain_academic::exams::ScaleId;
use domain_core::loose::{Reading, parse_date};
use domain_core::text::{is_js_space, js_number};
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check};
use crate::http::{
    Checked, PAGE_RULES, Params, Rule, SEARCH_RULE, check as check_query, query_object,
};

/// The longest a name is kept.
pub(super) const NAME_MAX: usize = 80;
/// The most marks one request may save.
pub(super) const MARKS_MAX: usize = 1000;
/// The most exams one request may set up.
pub(super) const BATCH_MAX: usize = 200;

const NAME_SAID: &str = "Give the {exam} a name.";
const GROUPS_SAID: &str = "Choose groups you have set up.";

const DATE: Prop = Prop::new(
    "startDate",
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(40))],
)
.optional();
const END: Prop = Prop::new(
    "endDate",
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(40))],
)
.optional();
const SCALE: Prop = Prop::new(
    "gradeScale",
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(20))],
)
.optional();
const MAX_MARKS: Prop = Prop::new(
    "maxMarks",
    &[Check::said(
        Test::NumberLike,
        "Enter the marks as a number.",
    )],
)
.optional();
const PASS_MARKS: Prop = Prop::new(
    "passMarks",
    &[Check::said(
        Test::NumberLike,
        "Enter the pass mark as a number.",
    )],
)
.optional();
const EXAM_DATE: Prop = Prop::new(
    "examDate",
    &[Check::new(Test::IsString), Check::new(Test::MaxLength(40))],
)
.optional();

static EXAM: [Prop; 7] = [
    Prop::new(
        "name",
        &[
            Check::said(Test::IsString, NAME_SAID),
            Check::said(Test::NotEmpty, NAME_SAID),
            Check::new(Test::MaxLength(120)),
        ],
    )
    .trim(),
    Prop::new(
        "classIds",
        &[
            Check::said(Test::Array, GROUPS_SAID),
            Check::new(Test::ArrayMax(200)),
            Check::said(Test::EachString, GROUPS_SAID),
        ],
    )
    .optional(),
    DATE.blank_absent(),
    END.blank_absent(),
    MAX_MARKS,
    SCALE,
    Prop::new(
        "subjectIds",
        &[
            Check::new(Test::Array),
            Check::new(Test::ArrayMax(100)),
            Check::new(Test::EachString),
        ],
    )
    .optional(),
];

static EXAM_CHANGES: [Prop; 4] = [
    Prop::new(
        "name",
        &[
            Check::new(Test::IsString),
            Check::said(Test::NotEmpty, NAME_SAID),
            Check::new(Test::MaxLength(120)),
        ],
    )
    .optional()
    .trim(),
    DATE,
    END,
    SCALE,
];

const SUBJECT_ID: Prop = Prop::new(
    "subjectId",
    &[
        Check::said(Test::IsString, "Choose {a subject}."),
        Check::new(Test::MaxLength(64)),
    ],
);
static PAPER: [Prop; 4] = [SUBJECT_ID, MAX_MARKS, PASS_MARKS, EXAM_DATE];
static PAPER_CHANGES: [Prop; 3] = [MAX_MARKS, PASS_MARKS, EXAM_DATE];

static ENTRY: [Prop; 3] = [
    Prop::new(
        "paperId",
        &[
            Check::said(Test::IsString, "That {subject} is not in this {exam}."),
            Check::new(Test::MaxLength(64)),
        ],
    ),
    Prop::new(
        "studentId",
        &[
            Check::said(Test::IsString, "That {person} is not in this {group}."),
            Check::new(Test::MaxLength(64)),
        ],
    ),
    Prop::new("value", &[Check::new(Test::NumberOrText)]).optional(),
];
const NO_MARKS: &str = "There are no marks to save.";
static MARKS: [Prop; 1] = [Prop::new(
    "entries",
    &[
        Check::said(Test::Array, NO_MARKS),
        Check::said(Test::ArrayNotEmpty, NO_MARKS),
        Check::said(
            Test::ArrayMax(MARKS_MAX),
            "Save at most 1000 marks at a time.",
        ),
    ],
)
.nested(&ENTRY)];

const fn text(max: usize) -> Rule {
    Rule::Text(max)
}
const EXAMS_QUERY: [(&str, Rule); 7] = [
    ("classId", text(64)),
    ("yearId", text(64)),
    ("status", text(20)),
    ("sort", text(40)),
    PAGE_RULES[0],
    PAGE_RULES[1],
    SEARCH_RULE,
];
const SECTION_QUERY: [(&str, Rule); 1] = [("sectionId", text(64))];

/// Exams to set up (`ExamBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn exam_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &EXAM)
}

/// What can change on an exam (`ExamChanges`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn exam_changes(body: &Value) -> Result<Kept, ApiError> {
    check(body, &EXAM_CHANGES)
}

/// A paper to add (`PaperBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn paper_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PAPER)
}

/// What can change on a paper (`PaperChanges`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn paper_changes(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PAPER_CHANGES)
}

/// The marks to save (`MarksBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn marks_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &MARKS)
}

/// The exams list's query string (`ExamsQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn exams_query(params: &Params) -> Result<Checked, ApiError> {
    check_query(&query_object(params), &EXAMS_QUERY)
}

/// The section a sheet is narrowed to (`SectionScopeQuery`).
///
/// # Errors
///
/// The sentence of the parameter if it is wrong.
pub(crate) fn section_query(params: &Params) -> Result<Checked, ApiError> {
    check_query(&query_object(params), &SECTION_QUERY)
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "exam" => exam_body(body).map(Kept::into_value),
        "changes" => exam_changes(body).map(Kept::into_value),
        "paper" => paper_body(body).map(Kept::into_value),
        "paperChanges" => paper_changes(body).map(Kept::into_value),
        "marks" => marks_body(body).map(Kept::into_value),
        "section" => check_query(body, &SECTION_QUERY).map(Checked::into_value),
        _ => check_query(body, &EXAMS_QUERY).map(Checked::into_value),
    }
}

/// A date the way the services read one (`readDate`): a day written as the institution writes it, or
/// nothing for blank text or anything that is not text.
pub(super) fn read_date(value: &Value, year: i64) -> Result<Option<String>, ApiError> {
    let Value::String(text) = value else {
        return Ok(None);
    };
    match parse_date(text, year) {
        Reading::Blank => Ok(None),
        Reading::Value(day) => Ok(Some(day)),
        Reading::Unreadable => Err(ApiError::invalid("Enter a valid date.")),
    }
}

/// JavaScript's `Number(value)` for a number or text, else `NaN` (`None`).
fn number_of(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(text) => js_number(text.trim_matches(is_js_space)),
        _ => None,
    }
}

fn whole_between(n: f64, low: i64, high: i64) -> Option<i64> {
    #[allow(clippy::cast_precision_loss)] // the bounds are at most 1000
    let inside = n.fract() == 0.0 && n >= low as f64 && n <= high as f64;
    #[allow(clippy::cast_possible_truncation)] // checked just above
    inside.then_some(n as i64)
}

/// The marks a paper carries (`readMax`): `fallback` when none were given.
pub(super) fn read_max(value: Option<&Value>, fallback: i64) -> Result<i64, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(fallback),
        Some(Value::String(s)) if s.is_empty() => Ok(fallback),
        Some(other) => number_of(other)
            .and_then(|n| whole_between(n, 1, 1000))
            .ok_or_else(|| {
                ApiError::invalid("The marks available are a whole number from 1 to 1000.")
            }),
    }
}

/// The pass mark of a paper (`readPass`).
pub(super) fn read_pass(value: &Value, max_marks: i64) -> Result<i64, ApiError> {
    number_of(value)
        .and_then(|n| whole_between(n, 0, max_marks))
        .ok_or_else(|| {
            ApiError::invalid(format!(
                "The pass mark is a whole number from 0 to {max_marks}."
            ))
        })
}

/// The grading scale a body names (`readScale`): `fallback` when none was given.
pub(super) fn read_scale(value: Option<&Value>, fallback: ScaleId) -> Result<ScaleId, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(fallback),
        Some(Value::String(s)) if s.is_empty() => Ok(fallback),
        Some(Value::String(s)) => ScaleId::parse(s)
            .ok_or_else(|| ApiError::invalid("Choose a grading scale from the list.")),
        Some(_) => Err(ApiError::invalid("Choose a grading scale from the list.")),
    }
}

/// A name as it is kept (`cleanText(name, 80)`): spacing collapsed and cut.
pub(super) fn clean_name(value: &str) -> String {
    domain_core::text::clean_text(value, NAME_MAX)
}

/// The exam name a unique-violation message names.
pub(super) fn name_in(value: Option<&Value>) -> String {
    clean_name(value.and_then(Value::as_str).unwrap_or_default())
}

/// The items once each, in the order they were first given.
pub(super) fn unique(list: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for item in list {
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    seen
}
