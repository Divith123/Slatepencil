//! The certificate request bodies and query strings, judged as `certificates.dto.ts` declared them.
//! `tests/parity/people/certificates_dto.rs` holds each one to the legacy pipe on seeded input.

use api_contract::ApiError;
use domain_institution::certificates::{CERTIFICATE_KIND_IDS, is_prefix};
use serde_json::Value;

use crate::http::{
    Params,
    pipe::{Check, Kept, Prop, Test, check},
    query_object,
};

const KINDS: [&str; 5] = CERTIFICATE_KIND_IDS;
const STATUSES: [&str; 3] = ["draft", "issued", "revoked"];
const PREFIX_SAID: &str = "Use one to eight capital letters or digits.";

const LIMIT: Prop = Prop::new(
    "limit",
    &[
        Check::said(Test::Int, "The page size must be a whole number."),
        Check::new(Test::Min(1)),
        Check::new(Test::Max(200)),
    ],
)
.optional()
.number();
const OFFSET: Prop = Prop::new(
    "offset",
    &[
        Check::said(Test::Int, "The offset must be a whole number."),
        Check::new(Test::Min(0)),
    ],
)
.optional()
.number();

static REGISTER: [Prop; 6] = [
    Prop::new("status", &[Check::new(Test::IsIn(&STATUSES))])
        .optional()
        .blank_absent(),
    Prop::new("kind", &[Check::new(Test::IsIn(&KINDS))])
        .optional()
        .blank_absent(),
    Prop::new(
        "studentId",
        &[Check::said(Test::Uuid, "That is not a valid id.")],
    )
    .optional()
    .blank_absent(),
    LIMIT,
    OFFSET,
    Prop::new(
        "q",
        &[
            Check::new(Test::IsString),
            Check::said(Test::MaxLength(80), "Search for at most 80 characters."),
        ],
    )
    .optional()
    .trim(),
];

const TITLE: Prop = Prop::new(
    "title",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(120),
            "Keep the heading under 120 characters.",
        ),
    ],
)
.trim();
const BODY: Prop = Prop::new(
    "body",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(6000),
            "Keep the wording under 6,000 characters.",
        ),
    ],
)
.trim();
const SIGNATORY_NAME: Prop = Prop::new(
    "signatoryName",
    &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(120), "Keep the name under 120 characters."),
    ],
)
.optional()
.trim();
const SIGNATORY_TITLE: Prop = Prop::new(
    "signatoryTitle",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(120),
            "Keep the position under 120 characters.",
        ),
    ],
)
.optional()
.trim();
const NAME: Prop = Prop::new(
    "name",
    &[
        Check::new(Test::IsString),
        Check::said(Test::MaxLength(80), "Keep the name under 80 characters."),
    ],
)
.trim();
const PREFIX: Prop = Prop::new(
    "prefix",
    &[Check::said(Test::Matches(is_prefix), PREFIX_SAID)],
)
.trim();

static TEMPLATE: [Prop; 7] = [
    Prop::new(
        "kind",
        &[Check::said(
            Test::IsIn(&KINDS),
            "Choose the kind of certificate.",
        )],
    ),
    NAME,
    PREFIX,
    TITLE,
    BODY,
    SIGNATORY_NAME,
    SIGNATORY_TITLE,
];
static CHANGES: [Prop; 6] = [NAME, PREFIX, TITLE, BODY, SIGNATORY_NAME, SIGNATORY_TITLE];
static ARCHIVE: [Prop; 1] = [Prop::new("archived", &[Check::new(Test::Boolean)])];

const PURPOSE: Prop = Prop::new(
    "purpose",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(300),
            "Keep the purpose under 300 characters.",
        ),
    ],
)
.optional()
.trim();
const REMARKS: Prop = Prop::new(
    "remarks",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(2000),
            "Keep the remarks under 2,000 characters.",
        ),
    ],
)
.optional()
.trim();

static PREPARE: [Prop; 5] = [
    Prop::new(
        "templateId",
        &[Check::said(Test::Uuid, "Choose a template.")],
    ),
    Prop::new(
        "studentId",
        &[Check::said(Test::Uuid, "Choose {a person}.")],
    ),
    Prop::new(
        "requestId",
        &[Check::said(Test::Uuid, "That request was not found.")],
    )
    .optional()
    .blank_absent(),
    PURPOSE,
    REMARKS,
];
static DRAFT: [Prop; 2] = [PURPOSE, REMARKS];
static REVOKE: [Prop; 1] = [Prop::new(
    "reason",
    &[
        Check::new(Test::IsString),
        Check::said(
            Test::MaxLength(500),
            "Keep the reason under 500 characters.",
        ),
    ],
)
.trim()];

/// A new template (`TemplateBody`).
pub(super) fn template_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &TEMPLATE)
}

/// A change to a template (`TemplateChanges`).
pub(super) fn template_changes(body: &Value) -> Result<Kept, ApiError> {
    check(body, &CHANGES)
}

/// Archiving a template, or bringing it back (`ArchiveBody`).
pub(super) fn archive_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &ARCHIVE)
}

/// What a draft is made from (`PrepareBody`).
pub(super) fn prepare_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &PREPARE)
}

/// What may change on a draft (`DraftChanges`).
pub(super) fn draft_changes(body: &Value) -> Result<Kept, ApiError> {
    check(body, &DRAFT)
}

/// Why a certificate is revoked (`RevokeBody`).
pub(super) fn revoke_body(body: &Value) -> Result<Kept, ApiError> {
    check(body, &REVOKE)
}

/// The register's query string (`CertificatesQueryDto`).
pub(super) fn register_query(params: &Params) -> Result<Kept, ApiError> {
    check(&query_object(params), &REGISTER)
}

/// Judges the named DTO; for the parity test.
///
/// # Errors
///
/// The sentence of the first field that is wrong.
pub fn judged(dto: &str, body: &Value) -> Result<Value, ApiError> {
    match dto {
        "template" => template_body(body),
        "changes" => template_changes(body),
        "archive" => archive_body(body),
        "prepare" => prepare_body(body),
        "draft" => draft_changes(body),
        "revoke" => revoke_body(body),
        _ => check(body, &REGISTER),
    }
    .map(Kept::into_value)
}
