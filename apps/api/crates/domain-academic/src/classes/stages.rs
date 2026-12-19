//! The stages of schooling a class can belong to, in the order a child moves through them.

use serde_json::Value;

/// The stages, in order. A class has at most one; leaving it empty is fine for institutions that do
/// not split things this way.
pub const STAGES: [&str; 5] = [
    "pre-primary",
    "primary",
    "middle",
    "secondary",
    "senior-secondary",
];

/// A stage id from [`STAGES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage(&'static str);

impl Stage {
    /// The id stored in the database.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// Reads a stage from a request: a known id, or `Some(None)` for "none" (`null` or an empty
/// string). Anything else is `None`, which callers treat as invalid, so a missing value and a bad
/// value are told apart by the caller.
///
/// ```
/// use domain_academic::classes::parse_stage;
/// use serde_json::json;
///
/// assert_eq!(parse_stage(&json!("middle")).unwrap().unwrap().as_str(), "middle");
/// assert_eq!(parse_stage(&json!(null)), Some(None));
/// assert_eq!(parse_stage(&json!("college")), None);
/// ```
#[must_use]
pub fn parse_stage(input: &Value) -> Option<Option<Stage>> {
    match input {
        Value::Null => Some(None),
        Value::String(s) if s.is_empty() => Some(None),
        Value::String(s) => STAGES
            .iter()
            .find(|stage| **stage == s)
            .map(|stage| Some(Stage(stage))),
        _ => None,
    }
}
