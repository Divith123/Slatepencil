//! The addresses an invitation names.

use domain_core::{loose::is_email, text::is_js_space};
use serde_json::Value;

/// The addresses of an invitation, sorted into those that can be invited and those that cannot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Invitees {
    /// Lower case, once each, in the order sent.
    pub valid: Vec<String>,
    /// As typed, trimmed.
    pub invalid: Vec<String>,
}

/// Splits, trims, lower-cases and de-duplicates a list of addresses; the rest are invalid. Entries
/// that are not text and entries that are blank are skipped.
///
/// ```
/// use domain_institution::workspace::parse_emails;
/// use serde_json::json;
///
/// let sorted = parse_emails(&json!([" A@x.io ", "a@x.io", "nope", "", 5]));
/// assert_eq!(sorted.valid, ["a@x.io"]);
/// assert_eq!(sorted.invalid, ["nope"]);
/// ```
#[must_use]
pub fn parse_emails(input: &Value) -> Invitees {
    let mut sorted = Invitees::default();
    let Some(items) = input.as_array() else {
        return sorted;
    };
    for item in items.iter().filter_map(Value::as_str) {
        let trimmed = item.trim_matches(is_js_space);
        let email = trimmed.to_lowercase();
        if email.is_empty() {
            continue;
        }
        if is_email(&email) {
            if !sorted.valid.contains(&email) {
                sorted.valid.push(email);
            }
        } else {
            sorted.invalid.push(trimmed.to_owned());
        }
    }
    sorted
}
