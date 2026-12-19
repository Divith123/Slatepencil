//! The question bank's request bodies and query strings, judged as `questions.dto.ts` declared them.
//! `tests/parity/academic/questions_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_academic::questions::DIFFICULTIES;
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, not_null};
use crate::http::{Params, query_object};

macro_rules! blank_uuid {
    ($name:literal, $said:literal) => {
        Prop::new($name, &[Check::said(Test::Uuid, $said)])
            .optional()
            .blank_absent()
    };
}

const SUBJECT: Prop = Prop::new(
    "subjectId",
    &[Check::said(Test::Uuid, "Choose {a subject}.")],
);
const OPTIONAL_SUBJECT: Prop = blank_uuid!("subjectId", "Choose {a subject}.");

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

static OPTION: [Prop; 3] = [
    Prop::new(
        "id",
        &[Check::said(
            Test::Uuid,
            "One of those choices was not found.",
        )],
    )
    .optional()
    .blank_absent(),
    Prop::new(
        "text",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(500), "Keep a choice under 500 characters."),
        ],
    )
    .trim(),
    Prop::new("correct", &[Check::new(Test::Boolean)]),
];

const STEM: Prop = Prop::new(
    "stem",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(2000),
            "Keep the question under 2,000 characters.",
        ),
    ],
)
.trim();
const EXPLANATION: Prop = Prop::new(
    "explanation",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(2000),
            "Keep the explanation under 2,000 characters.",
        ),
    ],
)
.trim();
const DIFFICULTY: Prop = Prop::new(
    "difficulty",
    &[Check::said(
        Test::IsIn(&DIFFICULTIES),
        "Choose easy, medium or hard.",
    )],
);
const TAGS: Prop = Prop::new(
    "tags",
    &[
        Check::new(Test::Array),
        Check::said(Test::ArrayMax(16), "Use at most 8 tags."),
        Check::new(Test::EachString),
        Check::said(Test::EachMaxLength(40), "Keep a tag under 40 characters."),
    ],
);
const MARKS_SAID: &str = "Marks are from 1 to 20.";
const MARKS: Prop = Prop::new(
    "marks",
    &[
        Check::said(Test::Int, "Marks are a whole number."),
        Check::said(Test::Min(1), MARKS_SAID),
        Check::said(Test::Max(20), MARKS_SAID),
    ],
)
.number();
const OPTIONS: Prop = Prop::new(
    "options",
    &[
        Check::new(Test::Array),
        Check::said(Test::ArrayMax(6), "Give at most 6 choices."),
    ],
)
.nested(&OPTION);

static FIELDS: [Prop; 6] = [STEM, EXPLANATION, DIFFICULTY, TAGS, MARKS, OPTIONS];
static QUESTION: [Prop; 7] = [SUBJECT, STEM, EXPLANATION, DIFFICULTY, TAGS, MARKS, OPTIONS];

static RETURN: [Prop; 1] = [Prop::new(
    "note",
    &[
        Check::new(Test::IsString),
        Check::said(Test::NotEmpty, "Say what needs to change."),
        Check::said(Test::MaxLength(500), "Keep the note under 500 characters."),
    ],
)
.trim()];

static QUESTION_QUERY: [Prop; 8] = [
    OPTIONAL_SUBJECT,
    Prop::new("status", &[Check::new(Test::IsIn(&["active", "retired"]))])
        .optional()
        .blank_absent(),
    Prop::new("difficulty", &[Check::new(Test::IsIn(&DIFFICULTIES))])
        .optional()
        .blank_absent(),
    Prop::new(
        "tag",
        &[Check::new(Test::IsString), Check::new(Test::MaxLength(40))],
    )
    .optional()
    .blank_absent()
    .trim(),
    Prop::new(
        "q",
        &[Check::new(Test::IsString), Check::new(Test::MaxLength(200))],
    )
    .optional()
    .blank_absent()
    .trim(),
    Prop::new("show", &[Check::new(Test::IsIn(&["review", "mine"]))])
        .optional()
        .blank_absent(),
    LIMIT,
    OFFSET,
];

static RULE: [Prop; 3] = [
    Prop::new(
        "tag",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(40), "Keep a tag under 40 characters."),
        ],
    )
    .trim()
    .valid_if(not_null),
    Prop::new(
        "difficulty",
        &[Check::said(
            Test::IsIn(&DIFFICULTIES),
            "Choose easy, medium or hard.",
        )],
    )
    .valid_if(not_null),
    Prop::new(
        "count",
        &[
            Check::said(Test::Int, "How many is a whole number."),
            Check::said(Test::Min(1), "Each rule draws at least one question."),
            Check::said(Test::Max(100), "Each rule draws at most 100 questions."),
        ],
    )
    .number(),
];
const BLUEPRINT_NAME: Prop = Prop::new(
    "name",
    &[
        Check::new(Test::IsString),
        Check::said(Test::NotEmpty, "Give the blueprint a name."),
        Check::said(Test::MaxLength(120), "Keep the name under 120 characters."),
    ],
)
.trim();
const RULES: Prop = Prop::new(
    "rules",
    &[
        Check::new(Test::Array),
        Check::said(Test::ArrayMax(20), "Use at most 20 rules."),
    ],
)
.nested(&RULE);
static BLUEPRINT_FIELDS: [Prop; 2] = [BLUEPRINT_NAME, RULES];
static BLUEPRINT: [Prop; 3] = [SUBJECT, BLUEPRINT_NAME, RULES];
static SUBJECT_QUERY: [Prop; 1] = [OPTIONAL_SUBJECT];
static PAPERS_QUERY: [Prop; 3] = [OPTIONAL_SUBJECT, LIMIT, OFFSET];
static DRAW: [Prop; 3] = [
    Prop::new(
        "name",
        &[
            Check::new(Test::IsString),
            Check::said(Test::NotEmpty, "Name the paper."),
            Check::said(Test::MaxLength(120), "Keep the name under 120 characters."),
        ],
    )
    .trim(),
    Prop::new(
        "seed",
        &[Check::new(Test::IsString), Check::new(Test::MaxLength(60))],
    )
    .optional()
    .blank_absent()
    .trim(),
    blank_uuid!("paperId", "That paper was not found."),
];
static KEY_QUERY: [Prop; 1] = [Prop::new("key", &[Check::new(Test::IsIn(&["true"]))])
    .optional()
    .blank_absent()];

/// A question to start (`QuestionBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn question_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &QUESTION)
}

/// A draft to save, whole (`QuestionFieldsBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn fields_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &FIELDS)
}

/// What to change when a version is sent back (`ReturnBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn return_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &RETURN)
}

/// The question list's query string (`QuestionQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn question_query(params: &Params) -> Result<Kept, ApiError> {
    check(&query_object_value(params), &QUESTION_QUERY)
}

/// A blueprint to start (`BlueprintBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn blueprint_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &BLUEPRINT)
}

/// A draft blueprint to change (`BlueprintFieldsBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn blueprint_fields(body: &Value) -> Result<Kept, ApiError> {
    check(body, &BLUEPRINT_FIELDS)
}

/// The subject a list is narrowed to (`BlueprintQueryDto`, `TagQueryDto`).
///
/// # Errors
///
/// The sentence of the parameter if it is wrong.
pub(super) fn subject_query(params: &Params) -> Result<Kept, ApiError> {
    check(&query_object_value(params), &SUBJECT_QUERY)
}

/// A paper to draw (`DrawBody`).
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub(super) fn draw_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &DRAW)
}

/// Whether the answer key is asked for (`DrawQueryDto`).
///
/// # Errors
///
/// The sentence of the parameter if it is wrong.
pub(super) fn key_query(params: &Params) -> Result<Kept, ApiError> {
    check(&query_object_value(params), &KEY_QUERY)
}

/// The drawn papers' query string (`PaperListQueryDto`).
///
/// # Errors
///
/// The sentence of the first parameter that is wrong.
pub(super) fn papers_query(params: &Params) -> Result<Kept, ApiError> {
    check(&query_object_value(params), &PAPERS_QUERY)
}

fn query_object_value(params: &Params) -> Value {
    query_object(params)
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "question" => question_body(body),
        "fields" => fields_body(body),
        "return" => return_body(body),
        "questionQuery" => check(body, &QUESTION_QUERY),
        "blueprint" => blueprint_body(body),
        "blueprintFields" => blueprint_fields(body),
        "subjectQuery" => check(body, &SUBJECT_QUERY),
        "draw" => draw_body(body),
        "keyQuery" => check(body, &KEY_QUERY),
        _ => check(body, &PAPERS_QUERY),
    }
    .map(Kept::into_value)
}
