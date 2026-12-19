//! Checking a certificate by the code printed on it: public, since anyone handed a certificate
//! checks it by the unguessable code.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::certificates::{SealedContent, fingerprint_of, read_code, seal_of};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::{error::AppError, state::AppState};

const NOT_FOUND: &str =
    "No certificate has that code. Check it against the one printed on the paper.";

/// A code typed or pasted is never longer than this, spaces and dashes included; anything longer is
/// not looked up at all.
const TYPED_MAX: usize = 64;

/// What anyone with a certificate's code is told about it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CertificateCheck {
    /// `issued` or `revoked`.
    pub status: &'static str,
    /// The wording in the register still matches the hash taken when it was issued.
    pub intact: bool,
    /// The certificate's number.
    pub number: String,
    /// Its heading.
    pub title: String,
    /// Who it was issued to.
    pub holder: String,
    /// Who issued it.
    pub institution: String,
    /// The day it was issued.
    pub issued_on: String,
    /// The day it was revoked, if it was.
    pub revoked_on: Option<String>,
    /// The number of the certificate that replaced it, when it was replaced.
    pub replaced_by: Option<String>,
    /// The start of its hash, to compare with the paper.
    pub fingerprint: String,
}

/// `{ "check": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct CertificateCheckEnvelope {
    /// What is known about the certificate.
    pub check: CertificateCheck,
}

#[derive(FromRow)]
struct Found {
    workspace_id: String,
    id: String,
    kind: String,
    status: String,
    number: Option<String>,
    title: Option<String>,
    body: Option<String>,
    student_name: String,
    issued_on: Option<String>,
    signatory_name: String,
    signatory_title: String,
    template_version_id: Option<String>,
    content_hash: Option<String>,
    institution: String,
    revoked_on: Option<String>,
}

fn not_found() -> AppError {
    ApiError::not_found(NOT_FOUND).into()
}

/// Check a certificate by the code printed on it. Public: no session, the code decides. What it
/// tells is the legacy's: whether the institution issued it, to whom, when, whether it still
/// stands and whether the register still matches the hash taken when it was issued; its wording is
/// not given out, only a fingerprint to compare with the paper.
///
/// Every code that is not a live certificate's gets the same answer: a text that cannot be a code,
/// one too long to be typed, and a well-formed code nobody holds are all the same 404, and each
/// costs one lookup, so the answer says nothing about which it was.
#[utoipa::path(
    get,
    path = "/v1/certificate-checks/{code}",
    tag = "certificates",
    params(("code" = String, Path, description = "The code printed on the certificate, with or without dashes")),
    responses(
        (status = 200, body = CertificateCheckEnvelope),
        (status = 404, description = "No certificate has that code", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, description = "Never returned: the route needs no session", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
)]
pub(super) async fn check(
    State(state): State<AppState>,
    Path(raw): Path<String>,
) -> Result<Json<CertificateCheckEnvelope>, AppError> {
    // An empty code matches no certificate, so a malformed one still costs the same lookup.
    let code = if raw.chars().count() <= TYPED_MAX {
        read_code(&raw)
    } else {
        None
    };
    let looked_up = code.clone().unwrap_or_default();
    // The only place a request reads across institutions: by the code, which row-level security
    // lets through for exactly one certificate (`rls/parts/people/certificates.sql`).
    let mut tx = state.pool.begin().await?;
    sqlx::query("select set_config('app.certificate_code', $1, true)")
        .bind(&looked_up)
        .execute(&mut *tx)
        .await?;
    let found: Option<Found> = sqlx::query_as(
        "select c.workspace_id, c.id, c.kind, c.status, c.number, c.title, c.body, c.student_name,
                c.issued_on::text as issued_on, c.signatory_name, c.signatory_title,
                c.template_version_id, c.content_hash, w.name as institution,
                case when c.revoked_at is null then null
                     else (((c.revoked_at at time zone 'UTC') at time zone
                            case when exists (select 1 from pg_timezone_names z where z.name = w.timezone)
                                 then w.timezone else 'UTC' end)::date)::text end as revoked_on
           from certificate c join workspace w on w.id = c.workspace_id
          where c.verification_code = $1 and c.verification_code <> '' and c.status <> 'draft'
          limit 1",
    )
    .bind(&looked_up)
    .fetch_optional(&mut *tx)
    .await?;
    let (Some(found), Some(code)) = (found, code) else {
        return Err(not_found());
    };
    // The replacement is another certificate, which the code does not unlock: read it as the
    // institution that issued both.
    sqlx::query("select set_config('app.workspace_id', $1, true)")
        .bind(&found.workspace_id)
        .execute(&mut *tx)
        .await?;
    let replaced_by: Option<String> = sqlx::query_scalar(
        "select number from certificate where replaces_id = $1 and workspace_id = $2 and status = 'issued' limit 1",
    )
    .bind(&found.id)
    .bind(&found.workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .flatten();
    let sealed = seal_of(&SealedContent {
        workspace_id: &found.workspace_id,
        number: found.number.as_deref().unwrap_or_default(),
        kind: &found.kind,
        title: found.title.as_deref().unwrap_or_default(),
        body: found.body.as_deref().unwrap_or_default(),
        student_name: &found.student_name,
        issued_on: found.issued_on.as_deref().unwrap_or_default(),
        signatory_name: &found.signatory_name,
        signatory_title: &found.signatory_title,
        template_version_id: found.template_version_id.as_deref().unwrap_or_default(),
        verification_code: &code,
    });
    let hash = found.content_hash.clone().unwrap_or_default();
    Ok(Json(CertificateCheckEnvelope {
        check: CertificateCheck {
            status: if found.status == "revoked" {
                "revoked"
            } else {
                "issued"
            },
            intact: found.content_hash.as_deref() == Some(sealed.as_str()),
            number: found.number.unwrap_or_default(),
            title: found.title.unwrap_or_default(),
            holder: found.student_name,
            institution: found.institution,
            issued_on: found.issued_on.unwrap_or_default(),
            revoked_on: found.revoked_on,
            replaced_by,
            fingerprint: fingerprint_of(&hash),
        },
    }))
}
