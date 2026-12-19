//! What an institution is registered as, beyond its name and address: the number a government
//! knows it by, the levels it teaches, how it counts a course's weight and how it divides the year.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

/// The answers kept for an institution.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Registration {
    /// The number the government's education registry knows it by.
    pub government_id: String,
    /// The levels it teaches.
    pub levels: Vec<String>,
    /// How a course is weighed; empty where it does not apply.
    pub credit_system: String,
    /// How the year is divided.
    pub term_system: String,
}

const LEVELS: [&str; 9] = [
    "early",
    "primary",
    "lower-secondary",
    "upper-secondary",
    "post-secondary",
    "short-cycle",
    "bachelor",
    "master",
    "doctoral",
];
const CREDIT_SYSTEMS: [&str; 4] = ["none", "credits", "ects", "credit-hours"];
const TERM_SYSTEMS: [&str; 6] = [
    "annual",
    "term",
    "semester",
    "trimester",
    "quarter",
    "module",
];

/// Registry numbers are letters, digits and a few separators; nothing else belongs in one.
static GOVERNMENT_ID: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9 ./-]{0,39}$").ok());

fn government_id_fits(id: &str) -> bool {
    GOVERNMENT_ID.as_ref().is_some_and(|re| re.is_match(id))
}

fn pick(allowed: &[&str], raw: Option<&Value>) -> String {
    raw.and_then(Value::as_str)
        .filter(|text| allowed.contains(text))
        .map_or_default(str::to_owned)
}

/// The answers in a request, reduced to what is valid: a value that is not one of the choices
/// becomes empty. The server keeps only these, so a saved answer is always one the screens can show.
///
/// ```
/// use domain_institution::workspace::sanitize_registration;
/// use serde_json::json;
///
/// let kept = sanitize_registration(&json!({
///     "governmentId": " C-1234 ", "levels": ["primary", "primary", "x"], "termSystem": "semester",
///     "creditSystem": "nope",
/// }));
/// assert_eq!(kept.government_id, "C-1234");
/// assert_eq!(kept.levels, ["primary"]);
/// assert_eq!((kept.term_system.as_str(), kept.credit_system.as_str()), ("semester", ""));
/// ```
#[must_use]
pub fn sanitize_registration(value: &Value) -> Registration {
    let Some(given) = value.as_object() else {
        return Registration::default();
    };
    let id = given
        .get("governmentId")
        .and_then(Value::as_str)
        .map_or_default(|s| s.trim_matches(domain_core::text::is_js_space));
    let mut levels: Vec<String> = Vec::new();
    if let Some(Value::Array(sent)) = given.get("levels") {
        for level in sent.iter().filter_map(Value::as_str) {
            if LEVELS.contains(&level) && !levels.iter().any(|l| l == level) {
                levels.push(level.to_owned());
            }
        }
    }
    Registration {
        government_id: if government_id_fits(id) {
            id.to_owned()
        } else {
            String::new()
        },
        levels,
        credit_system: pick(&CREDIT_SYSTEMS, given.get("creditSystem")),
        term_system: pick(&TERM_SYSTEMS, given.get("termSystem")),
    }
}

/// What is wrong with a registration that was sent, for the person to fix; the rest is simply
/// dropped.
///
/// ```
/// use domain_institution::workspace::registration_problems;
/// use serde_json::json;
///
/// assert!(registration_problems(&json!({"governmentId": "a#b"})).len() == 1);
/// assert!(registration_problems(&json!({"governmentId": "A-1"})).is_empty());
/// ```
#[must_use]
pub fn registration_problems(value: &Value) -> Vec<String> {
    let id = value
        .get("governmentId")
        .and_then(Value::as_str)
        .map(|s| s.trim_matches(domain_core::text::is_js_space));
    match id {
        Some(id) if !id.is_empty() && !government_id_fits(id) => {
            vec!["The registration number has characters it cannot hold.".to_owned()]
        }
        _ => Vec::new(),
    }
}
