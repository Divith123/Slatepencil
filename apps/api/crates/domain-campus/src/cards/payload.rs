//! The text on a card's QR code: `SP1.<card id>.<signature>`.
//!
//! ```
//! use domain_campus::cards::{payload_text, read_payload, Payload};
//!
//! let payload = Payload {
//!     card_id: "3f2c1a9e-0000-4000-8000-000000000001".into(),
//!     signature: "abcdefghijklmnopqrstuv".into(),
//! };
//! let text = payload_text(&payload);
//! assert_eq!(text, "SP1.3f2c1a9e-0000-4000-8000-000000000001.abcdefghijklmnopqrstuv");
//! assert_eq!(read_payload(&format!("  {text}\n")), Some(payload));
//! assert_eq!(read_payload("SP1.not-a-card.abcdefghijklmnopqrstuv"), None);
//! ```

use domain_core::text::is_js_space;

/// What opens every code a card carries, so a scanner can tell ours from any other QR at a glance.
const PREFIX: &str = "SP1";
/// The longest a scanned code can be before it is refused unread.
pub const CARD_PAYLOAD_MAX: usize = 120;
const SIGNATURE_LEN: usize = 22;

/// A card's id and the signature that proves the server made the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload {
    /// The card (a lower-case hyphenated UUID).
    pub card_id: String,
    /// 22 characters of `A-Za-z0-9_-`.
    pub signature: String,
}

/// The text a card's QR code holds.
#[must_use]
pub fn payload_text(payload: &Payload) -> String {
    format!("{PREFIX}.{}.{}", payload.card_id, payload.signature)
}

fn is_lower_hex_uuid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
            }
        })
}

/// Reads what a scanner sent. Anything that is not exactly a code of ours, or is too long to be
/// one, is `None` and is never looked up: it cannot name a card.
///
/// Surrounding whitespace is trimmed the JavaScript way (`String#trim`), and the length limit counts
/// UTF-16 units, as the legacy did.
#[must_use]
pub fn read_payload(text: &str) -> Option<Payload> {
    let trimmed = text.trim_matches(is_js_space);
    if trimmed.encode_utf16().count() > CARD_PAYLOAD_MAX {
        return None;
    }
    let rest = trimmed.strip_prefix(PREFIX)?.strip_prefix('.')?;
    let (card_id, signature) = rest.split_at_checked(36)?;
    let signature = signature.strip_prefix('.')?;
    let ok = is_lower_hex_uuid(card_id)
        && signature.len() == SIGNATURE_LEN
        && signature
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    ok.then(|| Payload {
        card_id: card_id.to_owned(),
        signature: signature.to_owned(),
    })
}
