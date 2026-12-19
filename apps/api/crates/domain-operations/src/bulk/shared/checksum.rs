//! The fingerprint of a file's rows, which the import log uses to notice the same file sent twice.

use serde_json::Value;
use sha2::{Digest, Sha256};

/// SHA-256, in lower-case hex, of the rows written as compact JSON.
///
/// # Differs from the legacy
///
/// The legacy hashed `JSON.stringify(rows)`, which keeps each row's keys in the order the client
/// sent them. A parsed body here keeps them sorted, so the same file has the same fingerprint every
/// time it is sent to this API, but a file first imported through the legacy API is not recognised
/// as a repeat unless its keys were already in alphabetical order.
///
/// ```
/// use domain_operations::bulk::file_checksum;
/// use serde_json::json;
///
/// let a = file_checksum(&json!([{"name": "Maths"}]));
/// assert_eq!(a.len(), 64);
/// assert_eq!(a, file_checksum(&json!([{"name": "Maths"}])));
/// assert_ne!(a, file_checksum(&json!([{"name": "Art"}])));
/// ```
#[must_use]
pub fn file_checksum(rows: &Value) -> String {
    let text = serde_json::to_string(rows).unwrap_or_default();
    hex::encode(Sha256::digest(text.as_bytes()))
}
