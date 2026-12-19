//! A webhook signing secret, sealed for the database.
//!
//! The secret has to be read back to sign each delivery, so it cannot be hashed. Sealing it under a
//! key drawn from the server's own secret means a copy of the database alone does not hold the
//! means to sign as the institution.
//!
//! The form is the legacy's, so what the legacy API stored can be read here: AES-256-GCM, the key
//! from HKDF-SHA-256 over the server secret (empty salt, info `slatepencil:webhook-secrets`), and
//! `nonce.tag.body`, each part in base64.
//!
//! ```
//! use domain_operations::webhooks::secret_box::{open, seal_with_nonce};
//!
//! let server_secret = "a-server-secret-of-at-least-thirty-two-characters";
//! let sealed = seal_with_nonce("whsec_abc", server_secret, &[7; 12]).unwrap();
//! assert_eq!(open(&sealed, server_secret).unwrap(), "whsec_abc");
//! assert!(open(&sealed, "another-server-secret-of-at-least-thirty-two").is_err());
//! ```

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use hkdf::Hkdf;
use sha2::Sha256;

const INFO: &[u8] = b"slatepencil:webhook-secrets";
const TAG_LEN: usize = 16;

/// Why a sealed secret could not be read or made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SealError {
    /// Not three base64 parts, or a part of the wrong size.
    #[error("A sealed secret is malformed.")]
    Malformed,
    /// Altered, or sealed under another server secret.
    #[error("A sealed secret could not be opened.")]
    Unreadable,
}

fn cipher(server_secret: &str) -> Result<Aes256Gcm, SealError> {
    let mut key = [0_u8; 32];
    Hkdf::<Sha256>::new(None, server_secret.as_bytes())
        .expand(INFO, &mut key)
        .map_err(|_| SealError::Malformed)?;
    Aes256Gcm::new_from_slice(&key).map_err(|_| SealError::Malformed)
}

/// The secret a seal held.
///
/// # Errors
///
/// [`SealError::Malformed`] for a value that is not in the sealed form, [`SealError::Unreadable`]
/// when it was altered or sealed under another server secret.
pub fn open(sealed: &str, server_secret: &str) -> Result<String, SealError> {
    let mut parts = sealed.split('.');
    let (Some(nonce), Some(tag), Some(body), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(SealError::Malformed);
    };
    let decode = |part: &str| STANDARD.decode(part).map_err(|_| SealError::Malformed);
    let (nonce, tag, body) = (decode(nonce)?, decode(tag)?, decode(body)?);
    if nonce.len() != 12 || tag.len() != TAG_LEN {
        return Err(SealError::Malformed);
    }
    // The AEAD interface takes the tag after the ciphertext.
    let mut joined = body;
    joined.extend_from_slice(&tag);
    let nonce = Nonce::try_from(nonce.as_slice()).map_err(|_| SealError::Malformed)?;
    let plain = cipher(server_secret)?
        .decrypt(&nonce, joined.as_slice())
        .map_err(|_| SealError::Unreadable)?;
    String::from_utf8(plain).map_err(|_| SealError::Unreadable)
}

/// Seals a secret with a nonce the caller drew (12 random bytes, never reused under one key).
///
/// # Errors
///
/// [`SealError::Malformed`] only if the key cannot be derived.
pub fn seal_with_nonce(
    plain: &str,
    server_secret: &str,
    nonce: &[u8; 12],
) -> Result<String, SealError> {
    let iv = Nonce::try_from(nonce.as_slice()).map_err(|_| SealError::Malformed)?;
    let mut sealed = cipher(server_secret)?
        .encrypt(&iv, plain.as_bytes())
        .map_err(|_| SealError::Malformed)?;
    let tag = sealed.split_off(sealed.len().saturating_sub(TAG_LEN));
    Ok([nonce.as_slice(), tag.as_slice(), sealed.as_slice()]
        .map(|part| STANDARD.encode(part))
        .join("."))
}
