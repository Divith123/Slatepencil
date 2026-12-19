//! The shapes of the certificate routes' answers.

use serde::Serialize;
use utoipa::ToSchema;

/// The template a certificate is made from.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateTemplateRef {
    /// The template.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The version it was issued with, once it has been.
    pub version: Option<i32>,
}

/// Who the certificate is for.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CertificateStudent {
    /// The student, until their record is removed.
    pub id: Option<String>,
    /// Their name as written on the certificate.
    pub name: String,
    /// Their class as written on the certificate.
    pub class_name: String,
}

/// The request a certificate answers.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateRequestRef {
    /// The request.
    pub id: String,
    /// Its number.
    pub number: i32,
}

/// The certificate this one replaces.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateReplaces {
    /// The certificate.
    pub id: String,
    /// Its number.
    pub number: Option<String>,
}

/// The certificate that replaced this one.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateReplacedBy {
    /// The certificate.
    pub id: String,
    /// Its number, once issued.
    pub number: Option<String>,
    /// `draft`, `issued` or `revoked`.
    pub status: String,
}

/// What the person asking may do with a certificate now.
#[allow(clippy::struct_excessive_bools)] // the legacy's wire shape
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateCan {
    /// Change its purpose and remarks.
    pub edit: bool,
    /// Sign and issue it.
    pub issue: bool,
    /// Revoke it.
    pub revoke: bool,
    /// Prepare its replacement.
    pub reissue: bool,
    /// Throw it away.
    pub discard: bool,
}

/// A certificate as it appears in the register.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Certificate {
    /// The certificate.
    pub id: String,
    /// `enrolment`, `transfer`, `character`, `completion` or `letter`.
    pub kind: String,
    /// `draft`, `issued` or `revoked`.
    pub status: String,
    /// Given when it is issued.
    pub number: Option<String>,
    /// Its heading.
    pub title: String,
    /// The template.
    pub template: CertificateTemplateRef,
    /// The holder.
    pub student: CertificateStudent,
    /// What it is for.
    pub purpose: String,
    /// Anything to add.
    pub remarks: String,
    /// The request it answers.
    pub request: Option<CertificateRequestRef>,
    /// Who prepared it.
    pub prepared_by_name: String,
    /// The institution's calendar day it was issued on.
    pub issued_on: Option<String>,
    /// When it was issued (UTC, ISO 8601).
    pub issued_at: Option<String>,
    /// Who signed it.
    pub issued_by_name: String,
    /// When it was revoked.
    pub revoked_at: Option<String>,
    /// Who revoked it.
    pub revoked_by_name: String,
    /// Why.
    pub revoke_reason: String,
    /// The certificate this one replaces.
    pub replaces: Option<CertificateReplaces>,
    /// The one that replaced it.
    pub replaced_by: Option<CertificateReplacedBy>,
    /// When it was prepared.
    pub created_at: String,
    /// What the person asking may do with it now.
    pub can: CertificateCan,
}

/// How a certificate is checked.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateVerification {
    /// The code, in groups of four.
    pub code: String,
    /// Where anyone checks it.
    pub url: String,
    /// The start of its hash, to compare with the paper.
    pub fingerprint: String,
}

/// Who signs.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateSignatory {
    /// Their name.
    pub name: String,
    /// Their position.
    pub title: String,
}

/// A certificate as it opens: its wording and, once issued, how it is checked.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateDetail {
    /// The certificate as the register shows it.
    #[serde(flatten)]
    pub certificate: Certificate,
    /// The wording as issued, or for a draft as it would be issued today.
    pub body: String,
    /// Who signs.
    pub signatory: CertificateSignatory,
    /// Fields the wording needs that the record does not have yet. Always empty once issued.
    pub missing: Vec<&'static str>,
    /// How it is checked, once issued.
    pub verification: Option<CertificateVerification>,
}

/// `{ "certificate": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct CertificateEnvelope {
    /// The certificate.
    pub certificate: CertificateDetail,
}

/// A page of the register.
#[derive(Debug, Serialize, ToSchema)]
pub struct CertificateList {
    /// The certificates on this page, newest first.
    pub certificates: Vec<Certificate>,
    /// How many match in all.
    pub total: i64,
}
