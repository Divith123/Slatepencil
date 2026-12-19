//! Tokens other than API keys: the secret in an invitation link.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// Random bytes as a token for a link: base64 without padding, safe in an address.
///
/// ```
/// use domain_operations::integrations::tokens::link_token;
///
/// assert_eq!(link_token(&[255, 255, 255]), "____");
/// assert_eq!(link_token(&[0; 32]).len(), 43);
/// ```
#[must_use]
pub fn link_token(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}
