//! What the pipe kept of a question or blueprint body, read into the values the bank stores.

use api_contract::ApiError;
use domain_academic::questions::{BlueprintRule, Difficulty, normalize_tags};
use serde_json::Value;
use uuid::Uuid;

use crate::http::pipe::Kept;

/// One choice as the bank keeps it: the id stays with the choice that had it, and a new choice gets
/// its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::questions) struct StoredOption {
    pub(in crate::questions) id: String,
    pub(in crate::questions) text: String,
    pub(in crate::questions) correct: bool,
}

/// The question fields as they are kept (`fieldsOf`).
#[derive(Debug, Clone)]
pub(in crate::questions) struct Fields {
    pub(in crate::questions) stem: String,
    pub(in crate::questions) explanation: String,
    pub(in crate::questions) difficulty: Difficulty,
    pub(in crate::questions) tags: Vec<String>,
    pub(in crate::questions) marks: i32,
    pub(in crate::questions) options: Vec<StoredOption>,
}

/// Reads what the pipe kept of a question body.
///
/// # Errors
///
/// A 400 when two choices carry one id.
pub(in crate::questions) fn fields_of(kept: &Kept) -> Result<Fields, ApiError> {
    let list = kept.list("options").cloned().unwrap_or_default();
    let given: Vec<&str> = list
        .iter()
        .filter_map(|o| o.get("id").and_then(Value::as_str))
        .collect();
    let distinct = given
        .iter()
        .enumerate()
        .all(|(at, id)| !given.iter().take(at).any(|other| other == id));
    if !distinct {
        return Err(ApiError::invalid("Two choices cannot share one id."));
    }
    let tags: Vec<String> = kept.list("tags").map_or_default(|items| {
        items
            .iter()
            .filter_map(|t| t.as_str().map(str::to_owned))
            .collect()
    });
    Ok(Fields {
        stem: kept.text("stem").unwrap_or_default().to_owned(),
        explanation: kept.text("explanation").unwrap_or_default().to_owned(),
        difficulty: kept
            .text("difficulty")
            .and_then(Difficulty::parse)
            .unwrap_or(Difficulty::Medium),
        tags: normalize_tags(&tags),
        marks: i32::try_from(kept.whole("marks").unwrap_or(1)).unwrap_or(1),
        options: list
            .iter()
            .map(|o| StoredOption {
                id: o
                    .get("id")
                    .and_then(Value::as_str)
                    .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned),
                text: o
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
                correct: o.get("correct").and_then(Value::as_bool).unwrap_or(false),
            })
            .collect(),
    })
}

/// A blueprint's rules as they are kept: the tag normalised, the difficulty and the count as given.
pub(in crate::questions) fn rules_of(kept: &Kept) -> Vec<BlueprintRule> {
    kept.list("rules").map_or_default(|items| {
        items
            .iter()
            .map(|rule| BlueprintRule {
                tag: rule
                    .get("tag")
                    .and_then(Value::as_str)
                    .and_then(|t| normalize_tags(&[t]).into_iter().next()),
                difficulty: rule
                    .get("difficulty")
                    .and_then(Value::as_str)
                    .and_then(Difficulty::parse),
                count: rule.get("count").and_then(Value::as_i64).unwrap_or(1),
            })
            .collect()
    })
}

/// The name of a blueprint or a paper, trimmed by the pipe already.
pub(in crate::questions) fn name_in(kept: &Kept) -> String {
    kept.text("name").unwrap_or_default().to_owned()
}
