//! The shapes of the template routes' answers, and the reads and checks they share.

use api_contract::ApiError;
use domain_core::text::{escape_braces, is_js_space};
use domain_institution::certificates::{fields_in, unknown_fields};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::certificates::model::ISO;
use crate::{
    error::{AppError, is_unique_violation},
    http::pipe::Kept,
};

pub(in crate::certificates) const GONE: &str = "That template was not found.";

/// One version of a template's wording. Versions are never changed, only added.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVersion {
    /// The version.
    pub id: String,
    /// Its number, from 1.
    pub version: i32,
    /// The heading.
    pub title: String,
    /// The wording, with `{{field}}`s.
    pub body: String,
    /// Who signs.
    pub signatory_name: String,
    /// Their position.
    pub signatory_title: String,
    /// Who wrote this version.
    pub created_by_name: String,
    /// When (UTC, ISO 8601).
    pub created_at: String,
}

/// A template with the wording certificates are issued with now.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CertificateTemplate {
    /// The template.
    pub id: String,
    /// `enrolment`, `transfer`, `character`, `completion` or `letter`.
    pub kind: String,
    /// Its name.
    pub name: String,
    /// What starts each number.
    pub prefix: String,
    /// Out of the list new certificates are prepared from.
    pub archived: bool,
    /// The wording certificates are issued with now.
    pub current: TemplateVersion,
    /// How many certificates were issued from it, in any version.
    pub issued_count: i64,
}

/// A template with every version of its wording.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CertificateTemplateDetail {
    /// The template.
    #[serde(flatten)]
    pub template: CertificateTemplate,
    /// Every version, newest first.
    pub versions: Vec<TemplateVersion>,
}

/// `{ "template": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct TemplateEnvelope {
    /// The template.
    pub template: CertificateTemplateDetail,
}

/// `{ "templates": [ … ] }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct TemplateList {
    /// The templates, by kind and name.
    pub templates: Vec<CertificateTemplate>,
}

#[derive(FromRow)]
pub(in crate::certificates) struct Head {
    pub(in crate::certificates) id: String,
    pub(in crate::certificates) kind: String,
    pub(in crate::certificates) name: String,
    pub(in crate::certificates) prefix: String,
    pub(in crate::certificates) archived: bool,
    pub(in crate::certificates) current_version: i32,
    pub(in crate::certificates) issued_count: i64,
}

pub(in crate::certificates) fn version_columns() -> String {
    format!(
        "v.id, v.version, v.title, v.body, v.signatory_name, v.signatory_title, v.created_by_name,
         to_char(v.created_at, {ISO}) as created_at"
    )
}

pub(in crate::certificates) const HEAD: &str = "t.id, t.kind, t.name, t.prefix, t.archived_at is not null as archived, t.current_version,
    (select count(*) from certificate c where c.template_id = t.id and c.status <> 'draft') as issued_count";

pub(in crate::certificates) fn present(
    head: Head,
    current: TemplateVersion,
) -> CertificateTemplate {
    CertificateTemplate {
        id: head.id,
        kind: head.kind,
        name: head.name,
        prefix: head.prefix,
        archived: head.archived,
        current,
        issued_count: head.issued_count,
    }
}

/// One template with every version of its wording.
pub(in crate::certificates) async fn get_template(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<CertificateTemplateDetail, AppError> {
    let head: Head = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {HEAD} from certificate_template t where t.id = $1 and t.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found(GONE))?;
    let versions: Vec<TemplateVersion> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from certificate_template_version v where v.template_id = $1 order by v.version desc",
        version_columns()
    )))
    .bind(id)
    .fetch_all(conn)
    .await?;
    let current = versions
        .iter()
        .find(|v| v.version == head.current_version)
        .cloned()
        .ok_or_else(|| ApiError::not_found(GONE))?;
    Ok(CertificateTemplateDetail {
        template: present(head, current),
        versions,
    })
}

/// The wording a version holds, checked.
pub(in crate::certificates) struct Wording {
    pub(in crate::certificates) title: String,
    pub(in crate::certificates) body: String,
    pub(in crate::certificates) signatory_name: String,
    pub(in crate::certificates) signatory_title: String,
}

/// The wording a version holds, checked: fields it names must exist, and it must name the holder.
pub(in crate::certificates) fn wording_of(kept: &Kept) -> Result<Wording, ApiError> {
    let trimmed = |name: &str| {
        kept.text(name)
            .unwrap_or_default()
            .trim_matches(is_js_space)
            .to_owned()
    };
    let (title, body) = (trimmed("title"), trimmed("body"));
    if title.is_empty() {
        return Err(ApiError::invalid("Give the certificate a heading."));
    }
    if body.is_empty() {
        return Err(ApiError::invalid("Write the wording of the certificate."));
    }
    let unknown = unknown_fields(&format!("{title}\n{body}"));
    if !unknown.is_empty() {
        let names: Vec<String> = unknown.iter().map(|n| format!("{{{{{n}}}}}")).collect();
        // The message is said as a phrase template, so the braces it quotes are escaped.
        return Err(ApiError::invalid(format!(
            "{} {} a certificate can use.",
            escape_braces(&names.join(", ")),
            if unknown.len() == 1 {
                "is not a field"
            } else {
                "are not fields"
            }
        )));
    }
    if !fields_in(&body).contains(&"name") {
        return Err(ApiError::invalid(
            "The wording must name the person, with {{{{name}}}}.",
        ));
    }
    Ok(Wording {
        title,
        body,
        signatory_name: trimmed("signatoryName"),
        signatory_title: trimmed("signatoryTitle"),
    })
}

pub(in crate::certificates) fn name_of(kept: &Kept) -> Result<String, ApiError> {
    let name = kept
        .text("name")
        .unwrap_or_default()
        .trim_matches(is_js_space);
    if name.is_empty() {
        Err(ApiError::invalid("Give the template a name."))
    } else {
        Ok(name.to_owned())
    }
}

pub(in crate::certificates) fn refuse_duplicate(error: sqlx::Error) -> AppError {
    if is_unique_violation(&error) {
        ApiError::conflict("name-taken", "Another template already has that name.").into()
    } else {
        error.into()
    }
}

pub(in crate::certificates) async fn add_version(
    conn: &mut PgConnection,
    workspace: &str,
    template: &str,
    number: i32,
    wording: &Wording,
    by: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into certificate_template_version (id, workspace_id, template_id, version, title, body,
                signatory_name, signatory_title, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(template)
    .bind(number)
    .bind(&wording.title)
    .bind(&wording.body)
    .bind(&wording.signatory_name)
    .bind(&wording.signatory_title)
    .bind(by)
    .execute(conn)
    .await?;
    Ok(())
}
