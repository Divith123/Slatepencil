//! The signature on a card's code: a keyed hash of the institution and the card, cut to 22 letters.
//!
//! The key is the server's secret and is not in the database, so a copy of the tables forges no
//! card, and the institution is part of what is signed, so one institution's card is nothing in
//! another. The code holds no personal data, only the card's id.
//!
//! ```
//! use domain_campus::cards::{code_of, is_signed, read_payload};
//!
//! let code = code_of("server-secret", "w-1", "3f2c1a9e-0000-4000-8000-000000000001");
//! let payload = read_payload(&code).unwrap();
//! assert!(is_signed("server-secret", "w-1", &payload));
//! assert!(!is_signed("server-secret", "w-2", &payload)); // another institution
//! assert!(!is_signed("another-secret", "w-1", &payload));
//! ```

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::payload::{Payload, payload_text};

/// The 22-character signature of a card: the first 22 characters of the unpadded base64url of
/// HMAC-SHA256 over `id-card:<workspace>:<card>`.
#[must_use]
pub fn sign_card(secret: &str, workspace_id: &str, card_id: &str) -> String {
    // HMAC accepts a key of any length, so `new_from_slice` cannot fail.
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(format!("id-card:{workspace_id}:{card_id}").as_bytes());
    URL_SAFE_NO_PAD
        .encode(mac.finalize().into_bytes())
        .chars()
        .take(22)
        .collect()
}

/// The text on a card's QR code.
#[must_use]
pub fn code_of(secret: &str, workspace_id: &str, card_id: &str) -> String {
    payload_text(&Payload {
        card_id: card_id.to_owned(),
        signature: sign_card(secret, workspace_id, card_id),
    })
}

/// Whether the server signed this code for this institution. A wrong guess takes the same time as a
/// right one.
#[must_use]
pub fn is_signed(secret: &str, workspace_id: &str, payload: &Payload) -> bool {
    let expected = sign_card(secret, workspace_id, &payload.card_id);
    expected.len() == payload.signature.len()
        && bool::from(expected.as_bytes().ct_eq(payload.signature.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::read_payload;

    const CARD: &str = "3f2c1a9e-0000-4000-8000-000000000001";

    #[test]
    fn a_code_round_trips_and_is_bound_to_its_institution_and_secret() {
        let payload = read_payload(&code_of("s", "w-1", CARD)).unwrap();
        assert_eq!(payload.signature.len(), 22);
        assert!(is_signed("s", "w-1", &payload));
        assert!(!is_signed("s", "w-2", &payload) && !is_signed("t", "w-1", &payload));
    }

    #[test]
    fn any_altered_signature_is_refused() {
        let mut payload = read_payload(&code_of("s", "w-1", CARD)).unwrap();
        for i in 0..22 {
            let original = payload.signature.clone();
            let mut bytes = original.clone().into_bytes();
            bytes[i] = if bytes[i] == b'A' { b'B' } else { b'A' };
            payload.signature = String::from_utf8(bytes).unwrap();
            assert!(!is_signed("s", "w-1", &payload), "position {i}");
            payload.signature = original;
        }
        payload.signature.pop();
        assert!(!is_signed("s", "w-1", &payload));
    }

    #[test]
    fn a_secret_of_any_length_signs() {
        assert_eq!(sign_card("", "w", CARD).len(), 22);
        assert_eq!(sign_card(&"x".repeat(1000), "w", CARD).len(), 22);
    }
}
