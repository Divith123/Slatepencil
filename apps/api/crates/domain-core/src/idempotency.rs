//! Idempotency keys.
//!
//! A write may carry a key the caller chose for one attempt. Sending the same key again with the
//! same content returns the first result; sending it with different content is a conflict, because
//! the second request is not a retry of the first. The content is fingerprinted with SHA-256 over a
//! canonical form that does not depend on the order of keys or on whitespace.
//!
//! ```
//! use domain_core::idempotency::{payload_hash, IdempotencyKey};
//! use serde_json::json;
//!
//! assert!(IdempotencyKey::parse("attempt-0001").is_ok());
//! assert!(IdempotencyKey::parse("short").is_err());
//! assert_eq!(payload_hash(&json!({"a": 1, "b": 2})), payload_hash(&json!({"b": 2, "a": 1})));
//! assert_ne!(payload_hash(&json!({"a": 1})), payload_hash(&json!({"a": 2})));
//! ```

use serde_json::Value;
use sha2::{Digest, Sha256};

/// The shortest and longest key accepted.
pub const KEY_LEN: std::ops::RangeInclusive<usize> = 8..=64;

/// A caller's key for one attempt: 8 to 64 of `A-Z a-z 0-9 . _ : -`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdempotencyKey(String);

/// Why a key was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("That request id is not in a usable form.")]
pub struct BadKey;

impl IdempotencyKey {
    /// Accepts a well-formed key.
    ///
    /// # Errors
    ///
    /// [`BadKey`] when it is too short, too long or holds another character.
    pub fn parse(text: &str) -> Result<Self, BadKey> {
        let ok = KEY_LEN.contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'));
        if ok {
            Ok(Self(text.to_owned()))
        } else {
            Err(BadKey)
        }
    }

    /// The key as sent.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, key) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(key.clone()).to_string());
                out.push(':');
                if let Some(v) = map.get(key) {
                    canonical(v, out);
                }
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(item, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// The fingerprint of a request's content: hex SHA-256 of its canonical JSON.
#[must_use]
pub fn payload_hash(value: &Value) -> String {
    let mut text = String::new();
    canonical(value, &mut text);
    hex::encode(Sha256::digest(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::json;

    #[test]
    fn keys_must_be_the_right_length_and_alphabet() {
        for ok in ["12345678", "a.b_c:d-e1", &"x".repeat(64)] {
            assert!(IdempotencyKey::parse(ok).is_ok(), "{ok}");
        }
        for bad in [
            "",
            "1234567",
            &"x".repeat(65),
            "has space",
            "slash/slash",
            "ünïcode12",
        ] {
            assert!(IdempotencyKey::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn key_order_and_nesting_do_not_change_the_hash_but_values_do() {
        let a = json!({"x": [1, {"b": 1, "a": 2}], "y": null});
        let b = json!({"y": null, "x": [1, {"a": 2, "b": 1}]});
        assert_eq!(payload_hash(&a), payload_hash(&b));
        assert_ne!(
            payload_hash(&a),
            payload_hash(&json!({"x": [1, {"a": 2, "b": 2}], "y": null}))
        );
        assert_ne!(payload_hash(&json!([1, 2])), payload_hash(&json!([2, 1])));
        assert_ne!(payload_hash(&json!("1")), payload_hash(&json!(1)));
    }

    proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn hashing_is_stable_and_hex(a in any::<i64>(), s in ".{0,20}") {
            let v = json!({"a": a, "s": s});
            let h = payload_hash(&v);
            prop_assert_eq!(h.len(), 64);
            prop_assert_eq!(h, payload_hash(&v));
        }
    }
}
