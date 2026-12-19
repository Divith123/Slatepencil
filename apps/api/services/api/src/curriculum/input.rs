//! The curriculum request bodies and query strings, judged as `curriculum.dto.ts` declared them.
//! `tests/parity/academic/curriculum_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_academic::curriculum::{SYLLABUS_LIMITS, TopicInput, UnitInput};
use domain_core::text::{is_js_space, js_number};
use serde_json::Value;

use crate::http::pipe::{Check, Kept, Prop, Test, check, not_null};

const YEAR_SAID: &str = "That {academicYear} was not found.";

static QUERY: [Prop; 1] = [Prop::new("yearId", &[Check::said(Test::Uuid, YEAR_SAID)])
    .optional()
    .blank_absent()];

static SYLLABUS: [Prop; 3] = [
    Prop::new("classId", &[Check::said(Test::Uuid, "Choose {a group}.")]),
    Prop::new(
        "subjectId",
        &[Check::said(Test::Uuid, "Choose {a subject}.")],
    ),
    Prop::new("yearId", &[Check::said(Test::Uuid, YEAR_SAID)])
        .optional()
        .blank_absent(),
];

static TOPIC: [Prop; 5] = [
    Prop::new(
        "lineage",
        &[Check::said(
            Test::Uuid,
            "One of those topics was not found.",
        )],
    )
    .optional()
    .blank_absent(),
    Prop::new(
        "title",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(160),
                "Keep a topic's title under 160 characters.",
            ),
        ],
    )
    .trim(),
    Prop::new(
        "outcomes",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(2000),
                "Keep a topic's outcomes under 2,000 characters.",
            ),
        ],
    )
    .trim(),
    Prop::new("plannedBy", &[Check::new(Test::IsoDate)]).valid_if(not_null),
    Prop::new(
        "lessons",
        &[
            Check::said(Test::Int, "Lessons is a whole number."),
            Check::new(Test::Min(0)),
            Check::new(Test::Max(200)),
        ],
    )
    .number(),
];

static UNIT: [Prop; 2] = [
    Prop::new(
        "title",
        &[
            Check::new(Test::IsString),
            Check::said(
                Test::MaxLength(120),
                "Keep a unit's title under 120 characters.",
            ),
        ],
    )
    .trim(),
    Prop::new(
        "topics",
        &[
            Check::new(Test::Array),
            Check::new(Test::ArrayMax(SYLLABUS_LIMITS.topics_per_unit)),
        ],
    )
    .nested(&TOPIC),
];

static DRAFT: [Prop; 2] = [
    Prop::new(
        "units",
        &[
            Check::new(Test::Array),
            Check::new(Test::ArrayMax(SYLLABUS_LIMITS.units)),
        ],
    )
    .nested(&UNIT),
    Prop::new(
        "note",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(500), "Keep the note under 500 characters."),
        ],
    )
    .optional()
    .trim(),
];

static COVERAGE: [Prop; 5] = [
    Prop::new(
        "lineage",
        &[Check::said(Test::Uuid, "That topic was not found.")],
    ),
    Prop::new(
        "sectionId",
        &[Check::said(Test::Uuid, "That {section} was not found.")],
    )
    .valid_if(not_null),
    Prop::new("covered", &[Check::new(Test::Boolean)]),
    Prop::new("coveredOn", &[Check::new(Test::IsoDate)])
        .optional()
        .blank_absent(),
    Prop::new(
        "note",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(300), "Keep the note under 300 characters."),
        ],
    )
    .optional()
    .trim(),
];

/// The year whose syllabi are listed (`CurriculumQueryDto`).
pub(super) fn query(query: &Value) -> Result<Kept, ApiError> {
    check(query, &QUERY)
}

/// A new syllabus (`SyllabusBody`).
pub(super) fn syllabus(body: &Value) -> Result<Kept, ApiError> {
    check(body, &SYLLABUS)
}

/// The whole draft (`DraftBody`).
pub(super) fn draft(body: &Value) -> Result<Kept, ApiError> {
    check(body, &DRAFT)
}

/// A topic marked taught, or taken back (`CoverageBody`).
pub(super) fn coverage(body: &Value) -> Result<Kept, ApiError> {
    check(body, &COVERAGE)
}

/// The units of a draft the pipe kept, ready for the rules.
pub(super) fn units(kept: &Kept) -> Vec<UnitInput> {
    let text = |item: &Value, name: &str| item.get(name).and_then(Value::as_str).map(str::to_owned);
    kept.list("units").map_or_default(|units| {
        units
            .iter()
            .map(|unit| UnitInput {
                title: text(unit, "title").unwrap_or_default(),
                topics: unit
                    .get("topics")
                    .and_then(Value::as_array)
                    .map_or_default(|topics| {
                        topics
                            .iter()
                            .map(|topic| TopicInput {
                                lineage: text(topic, "lineage"),
                                title: text(topic, "title").unwrap_or_default(),
                                outcomes: text(topic, "outcomes").unwrap_or_default(),
                                planned_by: text(topic, "plannedBy"),
                                lessons: topic.get("lessons").and_then(Value::as_i64).unwrap_or(0),
                            })
                            .collect()
                    }),
            })
            .collect()
    })
}

/// `ParseIntPipe`: what Nest makes of a path segment that should be a whole number. It accepts any
/// text JavaScript can read a finite number from, then keeps the leading digits (`parseInt`), so
/// `2.9` is 2 and `1e3` is 1.
pub(super) fn parse_int_pipe(text: &str) -> Result<i64, ApiError> {
    let trimmed = text.trim_matches(is_js_space);
    let numeric = !trimmed.is_empty() && js_number(trimmed).is_some_and(f64::is_finite);
    let sign = trimmed.strip_prefix(['+', '-']);
    let digits: String = sign
        .unwrap_or(trimmed)
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let valid_float = digits.chars().next().is_some()
        || sign.unwrap_or(trimmed).starts_with('.')
            && sign
                .unwrap_or(trimmed)
                .chars()
                .nth(1)
                .is_some_and(|c| c.is_ascii_digit());
    if numeric && valid_float {
        let whole = digits.parse::<i64>().unwrap_or(i64::MAX);
        Ok(if trimmed.starts_with('-') {
            -whole
        } else {
            whole
        })
    } else {
        Err(ApiError::invalid(
            "Validation failed (numeric string is expected)",
        ))
    }
}

/// Judges `body` as the named DTO and returns what the pipe kept as JSON. For the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, input: &Value) -> Result<Value, ApiError> {
    match dto {
        "query" => query(input),
        "syllabus" => syllabus(input),
        "draft" => draft(input),
        _ => coverage(input),
    }
    .map(Kept::into_value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_segment_is_read_as_the_nest_int_pipe_reads_it() {
        for (text, want) in [
            ("2", Some(2)),
            (" 3 ", Some(3)),
            ("2.9", Some(2)),
            ("1e3", Some(1)),
            ("-4", Some(-4)),
            ("0x10", Some(0)),
            ("abc", None),
            ("", None),
            ("1a", None),
            ("NaN", None),
        ] {
            assert_eq!(parse_int_pipe(text).ok(), want, "{text:?}");
        }
        assert_eq!(
            parse_int_pipe("x").unwrap_err().to_string(),
            "Validation failed (numeric string is expected)"
        );
    }
}
