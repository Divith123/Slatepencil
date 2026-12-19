//! The hash an issued certificate carries.

use sha2::{Digest, Sha256};

/// What an issued certificate's hash is taken over. Changing any of it shows on the check.
#[derive(Debug, Clone, Copy)]
pub struct SealedContent<'a> {
    /// The institution.
    pub workspace_id: &'a str,
    /// The certificate number.
    pub number: &'a str,
    /// Its kind.
    pub kind: &'a str,
    /// Its heading as issued.
    pub title: &'a str,
    /// Its wording as issued.
    pub body: &'a str,
    /// The holder's name as issued.
    pub student_name: &'a str,
    /// The day it was issued.
    pub issued_on: &'a str,
    /// Who signs it.
    pub signatory_name: &'a str,
    /// Their position.
    pub signatory_title: &'a str,
    /// The version of the template's wording it was issued with.
    pub template_version_id: &'a str,
    /// The code anyone checks it with.
    pub verification_code: &'a str,
}

/// The first field names the layout, so a later change to it can still read the old hashes.
const LAYOUT: &str = "slatepencil-certificate-v1";

/// The SHA-256 of an issued certificate, over its fields in a fixed order, as the hex of
/// `JSON.stringify` of the list of them.
///
/// ```
/// use domain_institution::certificates::{SealedContent, seal_of};
///
/// let content = SealedContent {
///     workspace_id: "w-1", number: "TC-2026-0001", kind: "transfer", title: "Transfer certificate",
///     body: "This is to certify that Asha Rao was a student here.", student_name: "Asha Rao",
///     issued_on: "2026-10-27", signatory_name: "R. Iyer", signatory_title: "Principal",
///     template_version_id: "v-1", verification_code: "7KQ2M9XD0A1B3C4E",
/// };
/// assert_eq!(seal_of(&content).len(), 64);
/// assert_ne!(seal_of(&content), seal_of(&SealedContent { number: "TC-2026-0002", ..content }));
/// ```
#[must_use]
pub fn seal_of(content: &SealedContent<'_>) -> String {
    let fields = [
        LAYOUT,
        content.workspace_id,
        content.number,
        content.kind,
        content.title,
        content.body,
        content.student_name,
        content.issued_on,
        content.signatory_name,
        content.signatory_title,
        content.template_version_id,
        content.verification_code,
    ];
    // A list of strings always serialises.
    let text = serde_json::to_string(&fields).unwrap_or_default();
    hex::encode(Sha256::digest(text.as_bytes()))
}
