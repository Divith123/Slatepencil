//! The homework request bodies and query strings, judged as `homework.dto.ts` declared them.
//! `tests/parity/academic/homework_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_academic::homework::{HOMEWORK_STATES, HandedOn, MarkInput};
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, not_null};

const NOT_AN_ID: &str = "That is not a valid id.";
const DUE_FILTERS: [&str; 2] = ["upcoming", "past"];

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
const SEARCH: Prop = Prop::new(
    "q",
    &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(80), "Search for at most 80 characters."),
    ],
)
.optional()
.trim();

static QUERY: [Prop; 6] = [
    Prop::new("classId", &[Check::said(Test::Uuid, NOT_AN_ID)]).optional(),
    Prop::new("subjectId", &[Check::said(Test::Uuid, NOT_AN_ID)]).optional(),
    Prop::new(
        "due",
        &[Check::said(
            Test::IsIn(&DUE_FILTERS),
            "Show work that is upcoming or past.",
        )],
    )
    .optional()
    .blank_absent(),
    LIMIT,
    OFFSET,
    SEARCH,
];

const TITLE: Prop = Prop::new(
    "title",
    &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(120), "Keep the title under 120 characters."),
    ],
)
.trim();
const INSTRUCTIONS: Prop = Prop::new(
    "instructions",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(6000),
            "Keep the instructions under 6,000 characters.",
        ),
    ],
)
.optional()
.trim();

static BODY: [Prop; 6] = [
    Prop::new("classId", &[Check::said(Test::Uuid, "Choose {a group}.")]),
    Prop::new("sectionId", &[Check::said(Test::Uuid, NOT_AN_ID)])
        .optional()
        .valid_if(not_null),
    Prop::new(
        "subjectId",
        &[Check::said(Test::Uuid, "Choose {a subject}.")],
    ),
    TITLE,
    INSTRUCTIONS,
    Prop::new("dueOn", &[Check::new(Test::IsoDate)]),
];

static CHANGES: [Prop; 3] = [
    TITLE.optional(),
    INSTRUCTIONS,
    Prop::new("dueOn", &[Check::new(Test::IsoDate)]).optional(),
];

static MARK: [Prop; 5] = [
    Prop::new(
        "studentId",
        &[
            Check::said(
                Test::IsString,
                "One of those {person.many} is not in this register.",
            ),
            Check::new(Test::MaxLength(64)),
        ],
    ),
    Prop::new(
        "state",
        &[Check::said(
            Test::IsIn(&HOMEWORK_STATES),
            "Record the work as assigned, submitted, returned or excused.",
        )],
    ),
    Prop::new("handedOn", &[Check::new(Test::IsoDate)])
        .optional()
        .valid_if(not_null),
    Prop::new(
        "note",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(2000),
                "Keep the note under 2,000 characters.",
            ),
        ],
    )
    .optional()
    .trim(),
    Prop::new(
        "feedback",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(6000),
                "Keep the feedback under 6,000 characters.",
            ),
        ],
    )
    .optional()
    .trim(),
];

static MARKS: [Prop; 1] = [Prop::new(
    "marks",
    &[
        Check::said(Test::Array, "There are no marks to save."),
        Check::said(Test::ArrayNotEmpty, "There are no marks to save."),
        Check::said(Test::ArrayMax(500), "Save at most 500 marks at a time."),
    ],
)
.nested(&MARK)];

/// The list's filters and page (`HomeworkQueryDto`).
pub(super) fn query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &QUERY)
}

/// A new assignment (`HomeworkBody`).
pub(super) fn body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &BODY)
}

/// What may change after the work is set (`HomeworkChanges`).
pub(super) fn changes(body: &Value) -> Result<Kept, ApiError> {
    check(body, &CHANGES)
}

/// The marks of one save (`HomeworkMarksBody`).
pub(super) fn marks(body: &Value) -> Result<Kept, ApiError> {
    check(body, &MARKS)
}

/// The marks the pipe kept, ready for the rules.
pub(super) fn mark_inputs(kept: &Kept) -> Vec<(String, MarkInput)> {
    kept.list("marks").map_or_default(|list| {
        list.iter()
            .filter_map(Value::as_object)
            .map(|mark| {
                let text = |name: &str| mark.get(name).and_then(Value::as_str).map(str::to_owned);
                (
                    text("studentId").unwrap_or_default(),
                    MarkInput {
                        state: text("state").unwrap_or_default(),
                        handed_on: match mark.get("handedOn") {
                            None => HandedOn::Unsaid,
                            Some(Value::String(day)) => HandedOn::On(day.clone()),
                            Some(_) => HandedOn::Cleared,
                        },
                        note: text("note"),
                        feedback: text("feedback"),
                    },
                )
            })
            .collect()
    })
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, input: &Value) -> Result<Value, ApiError> {
    match dto {
        "query" => query(input),
        "body" => body(input),
        "changes" => changes(input),
        _ => marks(input),
    }
    .map(Kept::into_value)
}
