//! Ids in an address.

use api_contract::ApiError;
use serde_json::Value;

/// Whether text looks like a UUID of any version, hyphenated (what `class-validator`'s
/// `@IsUUID("all")` accepted).
///
/// ```
/// use api::http::is_uuid;
///
/// assert!(is_uuid("3f2c1a9e-0000-4000-8000-000000000001"));
/// assert!(!is_uuid("nope"));
/// ```
#[must_use]
pub fn is_uuid(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                *c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

/// The id of a record in the address. An id that cannot belong to any record is answered as a
/// record that does not exist (404), the answer an unknown id has always had, so the screens that
/// turn a 404 into "not found" keep working.
///
/// # Errors
///
/// A 404 when `text` is not an id.
pub fn record_id(text: &str) -> Result<&str, ApiError> {
    if is_uuid(text) {
        Ok(text)
    } else {
        Err(ApiError::not_found("That record was not found."))
    }
}

/// The ids a bulk action names: at least one, at most 500, each a UUID.
///
/// # Errors
///
/// The legacy `IdsDto` sentence for a missing, oversized or malformed list.
pub fn ids_of(body: &Value) -> Result<Vec<String>, ApiError> {
    let list = body
        .get("ids")
        .and_then(Value::as_array)
        .filter(|l| !l.is_empty())
        .ok_or_else(|| ApiError::invalid("Choose at least one."))?;
    if list.len() > 500 {
        return Err(ApiError::invalid("Choose at most 500 at a time."));
    }
    list.iter()
        .map(|v| {
            v.as_str()
                .filter(|s| is_uuid(s))
                .map(str::to_owned)
                .ok_or_else(|| ApiError::invalid("One of those is not a valid id."))
        })
        .collect()
}

#[cfg(test)]
mod ids_of_tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_bulk_action_names_between_one_and_five_hundred_real_ids() {
        let id = "3f2c1a9e-0000-4000-8000-000000000001";
        assert_eq!(ids_of(&json!({"ids": [id]})).unwrap(), [id]);
        for (body, message) in [
            (json!({}), "Choose at least one."),
            (json!({"ids": []}), "Choose at least one."),
            (json!({"ids": "x"}), "Choose at least one."),
            (
                json!({"ids": [id, "nope"]}),
                "One of those is not a valid id.",
            ),
            (json!({"ids": [1]}), "One of those is not a valid id."),
            (
                json!({"ids": vec![id; 501]}),
                "Choose at most 500 at a time.",
            ),
        ] {
            assert_eq!(ids_of(&body).unwrap_err().to_string(), message, "{body}");
        }
    }
}
