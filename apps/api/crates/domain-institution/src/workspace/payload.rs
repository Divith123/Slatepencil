//! What the set-up wizard may send, and what is wrong with it.

use std::sync::LazyLock;

use domain_core::{
    calendar::DateFormat,
    text::{cut_utf16, is_js_space},
};
use regex::Regex;
use serde_json::{Map, Value};

use super::registration::registration_problems;

/// The most bytes the wizard's answers may take (`JSON.stringify(payload).length`).
pub const WORKSPACE_MAX_BYTES: usize = 600 * 1024;

/// The plans an institution may pick; anything else is `free`.
pub const PLAN_IDS: [&str; 3] = ["free", "pro", "max"];

/// The most characters a promo code may hold.
pub const PROMO_MAX: usize = 20;

static SUBDOMAIN: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$").ok());
static PROMO: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9-]{2,19}$").ok());
static COLOUR: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^#?(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$").ok());

/// A DNS label a workspace owns under the root domain.
///
/// ```
/// use domain_institution::workspace::is_subdomain;
///
/// assert!(is_subdomain("green-field"));
/// assert!(!is_subdomain("-green"));
/// assert!(!is_subdomain("Green"));
/// ```
#[must_use]
pub fn is_subdomain(label: &str) -> bool {
    SUBDOMAIN.as_ref().is_some_and(|re| re.is_match(label))
}

/// The address an institution asked for, as it is kept: cut to a label's length, trimmed and
/// lower-cased.
#[must_use]
pub fn subdomain_of(section: Option<&Map<String, Value>>) -> String {
    str_of(section.and_then(|s| s.get("subdomain")), 63)
        .trim_matches(is_js_space)
        .to_lowercase()
}

/// A request's text field: the text cut to `max` UTF-16 units, or empty for anything that is not text.
///
/// ```
/// use domain_institution::workspace::str_of;
/// use serde_json::json;
///
/// assert_eq!(str_of(Some(&json!("abcdef")), 3), "abc");
/// assert_eq!(str_of(Some(&json!(5)), 3), "");
/// assert_eq!(str_of(None, 3), "");
/// ```
#[must_use]
pub fn str_of(value: Option<&Value>, max: usize) -> String {
    value
        .and_then(Value::as_str)
        .map_or_default(|text| cut_utf16(text, max))
}

fn section<'a>(payload: &'a Map<String, Value>, name: &str) -> Option<&'a Map<String, Value>> {
    payload.get(name).and_then(Value::as_object)
}

fn field(section: Option<&Map<String, Value>>, name: &str, max: usize) -> String {
    str_of(section.and_then(|s| s.get(name)), max)
}

/// The server-side mirror of the wizard's required fields: every problem, in the order the legacy
/// listed them.
///
/// ```
/// use domain_institution::workspace::validate;
/// use serde_json::json;
///
/// let problems = validate(json!({"identity": {"name": "A"}}).as_object().unwrap());
/// assert_eq!(problems[0], "Institution name is required.");
/// assert!(problems.contains(&"Country is required.".to_owned()));
/// ```
#[must_use]
pub fn validate(payload: &Map<String, Value>) -> Vec<String> {
    let (identity, location, people) = (
        section(payload, "identity"),
        section(payload, "location"),
        section(payload, "people"),
    );
    let (configuration, branding, plan) = (
        section(payload, "configuration"),
        section(payload, "branding"),
        section(payload, "plan"),
    );
    let trimmed = |text: String| text.trim_matches(is_js_space).to_owned();
    let mut errors = Vec::new();

    let name = trimmed(field(identity, "name", 120));
    if name.encode_utf16().count() < 2 {
        errors.push("Institution name is required.".to_owned());
    }
    if name.encode_utf16().count() > 120 {
        errors.push("Institution name is too long.".to_owned());
    }
    if trimmed(field(location, "countryCode", 8))
        .encode_utf16()
        .count()
        != 2
    {
        errors.push("Country is required.".to_owned());
    }
    let email = trimmed(field(people, "email", 254));
    if !email.is_empty() && !domain_core::loose::is_email(&email) {
        errors.push("Contact email is not valid.".to_owned());
    }
    if let Some(format) = configuration.and_then(|c| c.get("dateFormat")) {
        let known = format
            .as_str()
            .is_some_and(|f| f.parse::<DateFormat>().is_ok());
        if format.as_str() != Some("") && !known {
            let all: Vec<&str> = DateFormat::ALL.iter().map(|f| f.as_str()).collect();
            errors.push(format!("Date format must be one of {}.", all.join(", ")));
        }
    }
    let slug = trimmed(field(identity, "subdomain", 63));
    if slug.is_empty() {
        errors.push("Workspace address is required.".to_owned());
    } else if !is_subdomain(&slug) {
        errors.push("Workspace address is not a valid label.".to_owned());
    }
    let primary = trimmed(field(branding, "primaryColor", 16));
    if !primary.is_empty() && !COLOUR.as_ref().is_some_and(|re| re.is_match(&primary)) {
        errors.push("Brand colour is not a valid hex value.".to_owned());
    }
    errors.extend(
        identity
            .and_then(|i| i.get("registration"))
            .map_or_else(Vec::new, registration_problems),
    );
    let promo = trimmed(field(plan, "promoCode", PROMO_MAX));
    if !promo.is_empty() && !PROMO.as_ref().is_some_and(|re| re.is_match(&promo)) {
        errors.push("Promo code is not a valid label.".to_owned());
    }
    errors
}
