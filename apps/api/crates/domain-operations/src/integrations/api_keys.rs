//! API keys: how one is made, shown, looked up and read from a request.
//!
//! A key is `slp_` and 256 random bits. Only its SHA-256 is stored, so a copy of the table opens
//! nothing; the first ten characters are kept for display. The caller supplies the random bytes.
//!
//! ```
//! use domain_operations::integrations::api_keys::{bearer_of, key_from_bytes};
//!
//! let made = key_from_bytes(&[7; 32]);
//! assert!(made.key.starts_with("slp_") && made.prefix == made.key[..10]);
//! assert_eq!(bearer_of(Some(&format!("Bearer {}", made.key))).as_deref(), Some(made.key.as_str()));
//! assert_eq!(bearer_of(Some("Bearer not-ours")), None);
//! ```

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use domain_core::text::is_js_space;
use sha2::{Digest, Sha256};

/// What every key starts with, so a leaked one is recognised by secret scanners and by people.
pub const KEY_PREFIX: &str = "slp_";
const SHOWN: usize = KEY_PREFIX.len() + 6;

/// A new key, with the start of it kept for display and the hash kept for lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewKey {
    /// The whole key. Shown once; never stored.
    pub key: String,
    /// The first ten characters, for display.
    pub prefix: String,
    /// The hash a key is looked up by.
    pub hash: String,
}

/// The hash a key is looked up by: SHA-256 as lower-case hex. Keys are 256 random bits, so a plain
/// hash is enough.
#[must_use]
pub fn hash_key(key: &str) -> String {
    hex::encode(Sha256::digest(key.as_bytes()))
}

/// A key made from 32 random bytes the caller drew.
#[must_use]
pub fn key_from_bytes(bytes: &[u8; 32]) -> NewKey {
    let key = format!("{KEY_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes));
    NewKey {
        prefix: key.chars().take(SHOWN).collect(),
        hash: hash_key(&key),
        key,
    }
}

/// The key out of an `Authorization: Bearer …` header, or `None` when there is not one.
///
/// The scheme is matched without regard to case; one or more spaces (only U+0020) separate it from
/// a token with no whitespace in it, and the token must start with [`KEY_PREFIX`]. Whitespace is
/// JavaScript's (`\s`), as in the legacy regex.
#[must_use]
pub fn bearer_of(header: Option<&str>) -> Option<String> {
    let text = header?;
    let (scheme, rest) = (text.get(..6)?, text.get(6..)?);
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = rest.trim_start_matches(' ');
    let spaced = token.len() < rest.len();
    let ok = spaced
        && !token.is_empty()
        && !token.chars().any(is_js_space)
        && token.starts_with(KEY_PREFIX);
    ok.then(|| token.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_prefixed_url_safe_and_hashes_to_what_is_stored() {
        let made = key_from_bytes(&[255; 32]);
        // 32 bytes of 0xFF: 42 characters of '_' (value 63) and a last one carrying four bits ('8' = 60).
        assert_eq!(made.key, format!("slp_{}8", "_".repeat(42)));
        assert_eq!(made.prefix.len(), 10);
        assert_eq!(made.hash.len(), 64);
        assert_eq!(made.hash, hash_key(&made.key));
        assert_ne!(key_from_bytes(&[1; 32]).key, key_from_bytes(&[2; 32]).key);
    }

    #[test]
    fn only_a_well_formed_bearer_header_of_ours_is_read() {
        for (header, want) in [
            ("Bearer slp_abc", Some("slp_abc")),
            ("bearer   slp_abc", Some("slp_abc")),
            ("BEARER slp_abc", Some("slp_abc")),
            ("Bearer slp_abc ", None),
            ("Bearer  slp_a bc", None),
            ("Bearerslp_abc", None),
            ("Bearer", None),
            ("Bearer ", None),
            ("Basic slp_abc", None),
            ("Bearer other_abc", None),
            ("Bearer\tslp_abc", None),
            ("", None),
        ] {
            assert_eq!(bearer_of(Some(header)).as_deref(), want, "{header:?}");
        }
        assert_eq!(bearer_of(None), None);
    }
}
