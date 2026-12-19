//! Random bytes for keys, secrets and nonces, and the sealing of a secret for the database.
//!
//! The API has no random-number dependency of its own; the only source it carries is the one that
//! makes UUIDs (the operating system's generator). A version 4 UUID holds 13 whole random bytes
//! (its version and variant bits are fixed), and those are what is used here.

use domain_operations::webhooks::secret_box::{SealError, seal_with_nonce};
use uuid::Uuid;

/// `n` random bytes.
pub(crate) fn random_bytes(n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n + 13);
    while out.len() < n {
        let id = Uuid::new_v4().into_bytes();
        out.extend_from_slice(id.get(..6).unwrap_or_default());
        out.extend_from_slice(id.get(9..).unwrap_or_default());
    }
    out.truncate(n);
    out
}

/// 32 random bytes, for a key or a signing secret.
pub(crate) fn bytes32() -> [u8; 32] {
    let mut out = [0_u8; 32];
    out.copy_from_slice(&random_bytes(32));
    out
}

/// Seals `plain` under the server's secret with a fresh nonce.
///
/// # Errors
///
/// [`SealError`] only if the key cannot be derived.
pub(crate) fn seal(plain: &str, server_secret: &str) -> Result<String, SealError> {
    let mut nonce = [0_u8; 12];
    nonce.copy_from_slice(&random_bytes(12));
    seal_with_nonce(plain, server_secret, &nonce)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_are_the_length_asked_for_and_do_not_repeat() {
        assert_eq!(random_bytes(0).len(), 0);
        assert_eq!(random_bytes(12).len(), 12);
        assert_eq!(random_bytes(40).len(), 40);
        assert_ne!(bytes32(), bytes32());
    }
}
