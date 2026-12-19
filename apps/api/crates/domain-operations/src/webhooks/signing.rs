//! Webhook signatures, in the form of the Standard Webhooks specification (v1).
//!
//! A secret is `whsec_` plus base64 bytes. A delivery's signature is `v1,` plus the base64 of
//! HMAC-SHA256 over `id.timestamp.body` keyed with the secret's bytes. The receiver recomputes it
//! from the headers and the raw body and refuses an old timestamp, so a captured delivery cannot be
//! replayed later. A header may hold one signature per secret still in force, space separated, so a
//! secret can be rotated without dropping deliveries.
//!
//! ```
//! use domain_operations::webhooks::signing::{sign, signature_header, verifies};
//!
//! let secret = "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw";
//! let signature = sign(secret, "msg_1", 1_614_265_330, r#"{"a":1}"#).unwrap();
//! assert!(signature.starts_with("v1,"));
//! let header = signature_header(&[secret], "msg_1", 1_614_265_330, r#"{"a":1}"#);
//! assert!(verifies(secret, &header, "msg_1", 1_614_265_330, r#"{"a":1}"#));
//! assert!(!verifies(secret, &header, "msg_1", 1_614_265_331, r#"{"a":1}"#));
//! ```

use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

/// A new signing secret from 32 random bytes the caller drew: `whsec_` and base64.
///
/// The legacy drew the bytes itself; here the caller does, so this crate stays free of randomness.
///
/// ```
/// use domain_operations::webhooks::signing::secret_from_bytes;
///
/// assert_eq!(secret_from_bytes(&[0; 32]), "whsec_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=");
/// ```
#[must_use]
pub fn secret_from_bytes(bytes: &[u8; 32]) -> String {
    format!("whsec_{}", STANDARD.encode(bytes))
}

/// The last characters of a secret, enough to tell two apart on a page.
///
/// ```
/// use domain_operations::webhooks::signing::hint_of;
///
/// assert_eq!(hint_of("whsec_abcdefgh"), "efgh");
/// assert_eq!(hint_of("ab"), "ab");
/// ```
#[must_use]
pub fn hint_of(secret: &str) -> String {
    let units: Vec<u16> = secret.encode_utf16().collect();
    let tail = units
        .get(units.len().saturating_sub(4)..)
        .unwrap_or_default();
    String::from_utf16_lossy(tail)
}

/// The key bytes behind a secret: the text after an optional `whsec_`, base64 decoded.
///
/// # Differs from the legacy
///
/// Node's `Buffer.from(text, "base64")` never fails: it skips characters that are not base64 and
/// decodes the rest, so a mistyped secret quietly signs with different bytes. Here a secret that is
/// not valid base64 (padded or not) is `None`, and nothing is signed with it.
#[must_use]
pub fn secret_bytes(secret: &str) -> Option<Vec<u8>> {
    let body = secret.strip_prefix("whsec_").unwrap_or(secret);
    STANDARD
        .decode(body)
        .or_else(|_| STANDARD_NO_PAD.decode(body))
        .ok()
}

/// The signature of one delivery: `v1,` and the base64 HMAC-SHA256 of `id.timestamp.body`.
///
/// `None` when the secret is not valid base64 (see [`secret_bytes`]).
#[must_use]
pub fn sign(secret: &str, id: &str, timestamp: i64, body: &str) -> Option<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(&secret_bytes(secret)?).ok()?;
    mac.update(format!("{id}.{timestamp}.{body}").as_bytes());
    Some(format!(
        "v1,{}",
        STANDARD.encode(mac.finalize().into_bytes())
    ))
}

/// The `webhook-signature` header: one signature per secret still in force, space separated.
/// A secret that cannot sign is left out rather than sent as garbage.
#[must_use]
pub fn signature_header(secrets: &[&str], id: &str, timestamp: i64, body: &str) -> String {
    secrets
        .iter()
        .filter_map(|s| sign(s, id, timestamp, body))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a header holds a signature made with this secret. Compared in constant time.
#[must_use]
pub fn verifies(secret: &str, header: &str, id: &str, timestamp: i64, body: &str) -> bool {
    let Some(expected) = sign(secret, id, timestamp, body) else {
        return false;
    };
    header.split(' ').any(|one| {
        one.len() == expected.len() && bool::from(one.as_bytes().ct_eq(expected.as_bytes()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw";

    #[test]
    fn a_signature_the_legacy_produced_is_pinned() {
        // The value is what the legacy `sign` returns for this input (checked with Bun). It is also the
        // sample I remember from Standard Webhooks' own test data; I could not re-fetch that source.
        let signature = sign(
            SECRET,
            "msg_p5jXN8AQM9LWM0D4loKWxJek",
            1_614_265_330,
            r#"{"test": 2432232314}"#,
        );
        assert_eq!(
            signature.as_deref(),
            Some("v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=")
        );
    }

    #[test]
    fn rotation_sends_every_valid_secret_and_any_one_verifies() {
        let old = "whsec_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        let header = signature_header(&[SECRET, old], "id", 1, "body");
        assert_eq!(header.split(' ').count(), 2);
        assert!(
            verifies(SECRET, &header, "id", 1, "body") && verifies(old, &header, "id", 1, "body")
        );
        assert!(!verifies(
            "whsec_BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB=",
            &header,
            "id",
            1,
            "body"
        ));
    }

    #[test]
    fn tampering_with_any_part_breaks_it() {
        let header = signature_header(&[SECRET], "id", 7, "body");
        for (id, ts, body) in [
            ("ID", 7, "body"),
            ("id", 8, "body"),
            ("id", 7, "Body"),
            ("id", 7, "body "),
        ] {
            assert!(!verifies(SECRET, &header, id, ts, body), "{id} {ts} {body}");
        }
        assert!(
            !verifies(SECRET, "", "id", 7, "body") && !verifies(SECRET, "v1,", "id", 7, "body")
        );
    }

    #[test]
    fn a_secret_that_is_not_base64_signs_nothing() {
        assert_eq!(sign("whsec_!!!not base64!!!", "id", 1, "b"), None);
        assert_eq!(
            signature_header(&["whsec_!!!", SECRET], "id", 1, "b")
                .split(' ')
                .count(),
            1
        );
        assert!(!verifies("whsec_!!!", "v1,anything", "id", 1, "b"));
        assert_eq!(
            secret_bytes("whsec_QQ"),
            Some(vec![b'A']),
            "unpadded base64 is accepted, as Node does"
        );
    }

    #[test]
    fn hints_count_utf16_units() {
        assert_eq!(hint_of(""), "");
        assert_eq!(hint_of("abc"), "abc");
    }
}
