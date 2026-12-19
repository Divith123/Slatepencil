//! Password hashes in the form the sign-in library keeps them (`better-auth` 1.7:
//! `{salt hex}:{scrypt key hex}`, N = 16384, r = 16, p = 1, 64 bytes, the salt's hex text as the
//! salt), so an account made here signs in there.
//!
//! The sign-in library normalises the password with Unicode NFKC first (`String.prototype.normalize`),
//! and so does this module, so a password typed with a ligature, a full-width letter or a combining
//! accent signs in the same way wherever the account was made.

use scrypt::Params;
use subtle::ConstantTimeEq;
use unicode_normalization::UnicodeNormalization;

const N: usize = 16384;
const R: usize = 16;
const DK_LEN: usize = 64;

/// Why a password could not be hashed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PasswordError {
    /// The hash could not be computed.
    #[error("the hash could not be computed")]
    Failed,
}

/// `scrypt(password, salt, N, r, 1, dk_len)` (RFC 7914) for a power-of-two `n`.
///
/// ```
/// use domain_institution::password::scrypt;
///
/// let key = scrypt(b"", b"", 16, 1, 64).unwrap();
/// assert_eq!(&key[..8], &[0x77, 0xd6, 0x57, 0x62, 0x38, 0x65, 0x7b, 0x20]);
/// ```
#[must_use]
pub fn scrypt(password: &[u8], salt: &[u8], n: usize, r: usize, dk_len: usize) -> Option<Vec<u8>> {
    let log_n = u8::try_from(n.checked_ilog2()?).ok()?;
    if !n.is_power_of_two() || dk_len == 0 {
        return None;
    }
    let params = Params::new(log_n, u32::try_from(r).ok()?, 1).ok()?;
    let mut key = vec![0; dk_len];
    scrypt::scrypt(password, salt, &params, &mut key).ok()?;
    Some(key)
}

/// The key of a password under the sign-in library's parameters, as hex.
fn key_hex(password: &str, salt: &str) -> Result<String, PasswordError> {
    let normal: String = password.nfkc().collect();
    let key =
        scrypt(normal.as_bytes(), salt.as_bytes(), N, R, DK_LEN).ok_or(PasswordError::Failed)?;
    Ok(hex::encode(key))
}

/// The hash the sign-in library would keep for `password`, given 16 random bytes for the salt.
///
/// ```
/// use domain_institution::password::{hash_password, verify_password};
///
/// let hash = hash_password("ﬁsh and chips 123", &[3; 16]).unwrap();
/// assert!(hash.starts_with("03030303030303030303030303030303:"));
/// // NFKC folds the ligature, so the plain spelling opens the same hash.
/// assert_eq!(verify_password(&hash, "fish and chips 123"), Some(true));
/// ```
///
/// # Errors
///
/// [`PasswordError::Failed`] if the key cannot be derived.
pub fn hash_password(password: &str, salt: &[u8; 16]) -> Result<String, PasswordError> {
    let salt = hex::encode(salt);
    Ok(format!("{salt}:{}", key_hex(password, &salt)?))
}

/// Whether `password` is the one `hash` was made from, or `None` when the hash is not in the form
/// `salt:key`.
#[must_use]
pub fn verify_password(hash: &str, password: &str) -> Option<bool> {
    let (salt, key) = hash.split_once(':')?;
    if salt.is_empty() || key.is_empty() {
        return None;
    }
    key_hex(password, salt)
        .ok()
        .map(|made| bool::from(made.as_bytes().ct_eq(key.as_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_rfc_7914_and_node_crypto() {
        let first = scrypt(b"", b"", 16, 1, 64).unwrap();
        assert_eq!(
            hex::encode(first),
            "77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906"
        );
        let second = scrypt(b"password", b"NaCl", 1024, 8, 64).unwrap();
        assert_eq!(
            hex::encode(second),
            "27b418c674c769d12501fbb1f53bac32df6514c0f28d043872b148b348961a79057a6861cc3553246aa0ddb63bc074450b924022547a799538d603396835dd62"
        );
    }

    #[test]
    fn a_hash_verifies_only_its_own_password_and_refuses_what_it_cannot_judge() {
        let hash = hash_password("correct horse", &[7; 16]).unwrap();
        assert!(hash.starts_with("07070707070707070707070707070707:"));
        assert_eq!(verify_password(&hash, "correct horse"), Some(true));
        assert_eq!(verify_password(&hash, "wrong horse"), Some(false));
        assert_eq!(verify_password("nocolon", "x"), None);
        assert_eq!(verify_password(":abc", "x"), None);
        assert_eq!(verify_password("abc:", "x"), None);
    }

    #[test]
    fn a_password_is_normalised_like_the_sign_in_library_does() {
        let composed = hash_password("p\u{e4}ssword1234", &[1; 16]).unwrap();
        // The same word with the accent as a combining mark, and a full-width letter, fold together.
        assert_eq!(
            verify_password(&composed, "pa\u{308}ssword1234"),
            Some(true)
        );
        let wide = hash_password("\u{ff21}bcdefghij1", &[2; 16]).unwrap();
        assert_eq!(verify_password(&wide, "Abcdefghij1"), Some(true));
        assert_eq!(verify_password(&wide, "abcdefghij1"), Some(false));
    }
}
