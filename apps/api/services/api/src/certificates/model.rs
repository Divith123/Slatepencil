//! What a certificate looks like to the person asking, and the reads the register routes share.

use api_contract::ApiError;
use domain_institution::certificates::{
    Values, fill_certificate, fingerprint_of, format_code, long_date, missing_fields,
};
use sqlx::{FromRow, PgConnection};

use super::{
    dto::{
        Certificate, CertificateCan, CertificateDetail, CertificateReplacedBy, CertificateReplaces,
        CertificateRequestRef, CertificateSignatory, CertificateStudent, CertificateTemplateRef,
        CertificateVerification,
    },
    issuing::holder::holder_of,
};
use crate::{error::AppError, extract::access::Access, shared::workspace_now};

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

pub(super) fn missing() -> AppError {
    ApiError::not_found("That certificate was not found.").into()
}

/// The columns of a certificate as the register reads it, over [`FROM`].
pub(super) fn columns() -> String {
    format!(
        "c.id, c.kind, c.status, c.number, c.title, c.body, c.template_id,
         t.name as template_name, t.prefix as template_prefix, v.version as template_version,
         c.student_id, c.student_name, c.class_name, c.purpose, c.remarks,
         c.request_id, r.number as request_number, c.prepared_by_name, c.issued_on::text as issued_on,
         to_char(c.issued_at, {ISO}) as issued_at, c.issued_by_name,
         to_char(c.revoked_at, {ISO}) as revoked_at, c.revoked_by_name, c.revoke_reason,
         c.replaces_id, p.number as prior_number, s.id as successor_id, s.number as successor_number,
         s.status as successor_status, c.signatory_name, c.signatory_title, c.verification_code,
         c.content_hash, to_char(c.created_at, {ISO}) as created_at"
    )
}

/// The certificate joined to its template, version, request and the certificates around it.
pub(super) const FROM: &str = "from certificate c
    left join certificate_template t on t.id = c.template_id
    left join certificate_template_version v on v.id = c.template_version_id
    left join service_request r on r.id = c.request_id
    left join certificate p on p.id = c.replaces_id
    left join certificate s on s.replaces_id = c.id";

/// A certificate as stored, with what it is joined to.
#[derive(Debug, FromRow)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) status: String,
    pub(super) number: Option<String>,
    pub(super) title: Option<String>,
    pub(super) body: Option<String>,
    pub(super) template_id: String,
    template_name: Option<String>,
    pub(super) template_prefix: Option<String>,
    template_version: Option<i32>,
    pub(super) student_id: Option<String>,
    pub(super) student_name: String,
    class_name: String,
    pub(super) purpose: String,
    pub(super) remarks: String,
    request_id: Option<String>,
    request_number: Option<i32>,
    prepared_by_name: String,
    issued_on: Option<String>,
    issued_at: Option<String>,
    issued_by_name: String,
    revoked_at: Option<String>,
    revoked_by_name: String,
    revoke_reason: String,
    replaces_id: Option<String>,
    prior_number: Option<String>,
    pub(super) successor_id: Option<String>,
    successor_number: Option<String>,
    successor_status: Option<String>,
    signatory_name: String,
    signatory_title: String,
    pub(super) verification_code: Option<String>,
    content_hash: Option<String>,
    created_at: String,
}

fn can(access: &Access, permission: &str) -> bool {
    authz::roles::can(&access.role, permission)
}

impl Row {
    /// The certificate as the person asking sees it in the register.
    pub(super) fn present(&self, access: &Access) -> Certificate {
        let draft = self.status == "draft";
        let issued = self.status == "issued";
        let prepares = can(access, "certificates.edit");
        let signs = can(access, "settings.signing");
        Certificate {
            id: self.id.clone(),
            kind: self.kind.clone(),
            status: self.status.clone(),
            number: self.number.clone(),
            title: self
                .title
                .clone()
                .or_else(|| self.template_name.clone())
                .unwrap_or_default(),
            template: CertificateTemplateRef {
                id: self.template_id.clone(),
                name: self.template_name.clone().unwrap_or_default(),
                version: self.template_version,
            },
            student: CertificateStudent {
                id: self.student_id.clone(),
                name: self.student_name.clone(),
                class_name: self.class_name.clone(),
            },
            purpose: self.purpose.clone(),
            remarks: self.remarks.clone(),
            request: self
                .request_id
                .clone()
                .zip(self.request_number)
                .map(|(id, number)| CertificateRequestRef { id, number }),
            prepared_by_name: self.prepared_by_name.clone(),
            issued_on: self.issued_on.clone(),
            issued_at: self.issued_at.clone(),
            issued_by_name: self.issued_by_name.clone(),
            revoked_at: self.revoked_at.clone(),
            revoked_by_name: self.revoked_by_name.clone(),
            revoke_reason: self.revoke_reason.clone(),
            replaces: self.replaces_id.clone().map(|id| CertificateReplaces {
                id,
                number: self.prior_number.clone(),
            }),
            replaced_by: self
                .successor_id
                .clone()
                .zip(self.successor_status.clone())
                .map(|(id, status)| CertificateReplacedBy {
                    id,
                    number: self.successor_number.clone(),
                    status,
                }),
            created_at: self.created_at.clone(),
            can: CertificateCan {
                edit: draft && prepares,
                issue: draft && signs,
                revoke: issued && signs,
                reissue: issued
                    && prepares
                    && self.successor_id.is_none()
                    && self.student_id.is_some(),
                discard: draft && can(access, "certificates.delete"),
            },
        }
    }
}

/// A certificate of this institution, or a 404 that does not say whether it exists elsewhere.
pub(super) async fn find(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Row, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} {FROM} where c.id = $1 and c.workspace_id = $2",
        columns()
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// The record's facts with what the person preparing the draft wrote added to them.
pub(super) fn with_draft(mut values: Values, purpose: &str, remarks: &str) -> Values {
    if !purpose.is_empty() {
        values.set("purpose", purpose);
    }
    if !remarks.is_empty() {
        values.set("remarks", remarks);
    }
    values
}

/// The wording a template is issued with now.
#[derive(Debug, FromRow)]
pub(super) struct Version {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) signatory_name: String,
    pub(super) signatory_title: String,
}

/// The current wording of a template of this institution.
pub(super) async fn current_version(
    conn: &mut PgConnection,
    workspace: &str,
    template: &str,
) -> Result<Version, AppError> {
    sqlx::query_as(
        "select v.title, v.body, v.signatory_name, v.signatory_title
           from certificate_template t
           join certificate_template_version v on v.template_id = t.id and v.version = t.current_version
          where t.id = $1 and t.workspace_id = $2",
    )
    .bind(template)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That template was not found.").into())
}

/// The address of the web app, without a path (`WEB_URL`, `http://localhost:3000` when unset).
pub(super) fn web_origin() -> String {
    let value = std::env::var("WEB_URL").unwrap_or_default();
    origin_of(&value)
}

/// `scheme://host[:port]` of an address, the way `new URL(address).origin` reads it.
pub(super) fn origin_of(address: &str) -> String {
    let address = address.trim();
    let address = if address.is_empty() {
        "http://localhost:3000"
    } else {
        address
    };
    match address.split_once("://") {
        Some((scheme, rest)) => {
            let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
            format!("{}://{}", scheme.to_lowercase(), host.to_lowercase())
        }
        None => address.to_owned(),
    }
}

/// The certificate as it opens. An issued one reads as it was issued; a draft as it would be
/// issued today, with the fields the record still lacks.
pub(super) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    row: &Row,
) -> Result<CertificateDetail, AppError> {
    let mut base = row.present(access);
    if row.status != "draft" {
        let code = row.verification_code.clone().unwrap_or_default();
        return Ok(CertificateDetail {
            certificate: base,
            body: row.body.clone().unwrap_or_default(),
            signatory: CertificateSignatory {
                name: row.signatory_name.clone(),
                title: row.signatory_title.clone(),
            },
            missing: Vec::new(),
            verification: Some(CertificateVerification {
                url: format!("{}/verify-certificate/{}", web_origin(), format_code(&code)),
                code: format_code(&code),
                fingerprint: fingerprint_of(row.content_hash.as_deref().unwrap_or_default()),
            }),
        });
    }
    let version = current_version(conn, &access.workspace_id, &row.template_id).await?;
    let holder = match &row.student_id {
        Some(student) => holder_of(conn, &access.workspace_id, student).await?,
        None => None,
    };
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let mut values = with_draft(
        holder.map_or_default(|h| h.values),
        &row.purpose,
        &row.remarks,
    );
    values.set("issuedOn", long_date(&today));
    // The count is only taken when it is issued.
    values.set(
        "number",
        format!(
            "{}-{}-····",
            row.template_prefix.as_deref().unwrap_or_default(),
            today.get(..4).unwrap_or_default()
        ),
    );
    base.title = fill_certificate(&version.title, &values);
    Ok(CertificateDetail {
        certificate: base,
        body: fill_certificate(&version.body, &values),
        signatory: CertificateSignatory {
            name: version.signatory_name.clone(),
            title: version.signatory_title.clone(),
        },
        missing: missing_fields(&format!("{}\n{}", version.title, version.body), &values),
        verification: None,
    })
}
