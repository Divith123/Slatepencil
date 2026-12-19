//! The certificate register: the list, the counts, one certificate as it opens or as it is printed.
//! Every read is kept to the institution of the person asking.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    dto::{CertificateEnvelope, CertificateList},
    input,
    model::{FROM, Row, columns, detail, find},
    policy::CertificatesView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id},
    questions::{PaperLetterhead, letterhead_of},
    shared::workspace_now,
    state::AppState,
};

/// How many certificates stand where.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CertificateCounts {
    /// Drafts waiting to be signed.
    pub drafts: i64,
    /// Issued (or since revoked) this year, on the institution's calendar.
    pub issued_this_year: i64,
    /// Revoked.
    pub revoked: i64,
}

/// The institution's letterhead and the heading picture it uploaded for its certificates.
#[derive(Debug, Serialize, ToSchema)]
pub struct PaperInstitution {
    /// Its name, address, contacts and logo.
    #[serde(flatten)]
    pub letterhead: PaperLetterhead,
    /// The heading picture it uploaded for its certificates.
    pub header: Option<String>,
}

/// A certificate and its letterhead, set out to print.
#[derive(Debug, Serialize, ToSchema)]
pub struct CertificatePaper {
    /// The certificate.
    pub certificate: super::dto::CertificateDetail,
    /// Who issued it.
    pub institution: PaperInstitution,
}

/// The register: drafts, issued and revoked certificates, newest first.
#[utoipa::path(
    get,
    path = "/v1/certificates",
    tag = "certificates",
    params(
        ("q" = Option<String>, Query, description = "Part of a number or a holder's name (at most 80 characters)"),
        ("status" = Option<String>, Query, description = "draft, issued or revoked"),
        ("kind" = Option<String>, Query, description = "enrolment, transfer, character, completion or letter"),
        ("studentId" = Option<String>, Query, description = "One holder's certificates"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CertificateList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<CertificatesView>,
    params: Params,
) -> Result<Json<CertificateList>, AppError> {
    let query = input::register_query(&params)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let words = query.text("q").unwrap_or_default().trim().to_owned();
    let pattern = (!words.is_empty()).then(|| like_pattern(&words));
    let filter = "c.workspace_id = $1 and ($2::text is null or c.status = $2)
        and ($3::text is null or c.kind = $3) and ($4::text is null or c.student_id = $4)
        and ($5::text is null or c.number ilike $5 or c.student_name ilike $5)";
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} {FROM} where {filter} order by c.created_at desc, c.id limit $6 offset $7",
        columns()
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .bind(query.text("kind"))
    .bind(query.text("studentId"))
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from certificate c where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .bind(query.text("kind"))
    .bind(query.text("studentId"))
    .bind(&pattern)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Json(CertificateList {
        certificates: rows.iter().map(|row| row.present(&access)).collect(),
        total,
    }))
}

/// Drafts waiting to be signed, what was issued this year, and what was revoked.
#[utoipa::path(
    get,
    path = "/v1/certificates/counts",
    tag = "certificates",
    responses(
        (status = 200, body = CertificateCounts),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn counts(
    State(state): State<AppState>,
    access: Permitted<CertificatesView>,
) -> Result<Json<CertificateCounts>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let (drafts, issued_this_year, revoked): (i64, i64, i64) = sqlx::query_as(
        "select count(*) filter (where status = 'draft'),
                count(*) filter (where status <> 'draft' and to_char(issued_on, 'YYYY') = $2),
                count(*) filter (where status = 'revoked')
           from certificate where workspace_id = $1",
    )
    .bind(&access.workspace_id)
    .bind(today.get(..4).unwrap_or_default())
    .fetch_one(conn)
    .await?;
    Ok(Json(CertificateCounts {
        drafts,
        issued_this_year,
        revoked,
    }))
}

/// One certificate with its wording and how it is checked.
#[utoipa::path(
    get,
    path = "/v1/certificates/{id}",
    tag = "certificates",
    params(("id" = String, Path, description = "The certificate")),
    responses(
        (status = 200, body = CertificateEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn get(
    State(state): State<AppState>,
    access: Permitted<CertificatesView>,
    Path(id): Path<String>,
) -> Result<Json<CertificateEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    let certificate = detail(conn, &access, &row).await?;
    Ok(Json(CertificateEnvelope { certificate }))
}

/// One certificate with the letterhead it is printed under.
#[utoipa::path(
    get,
    path = "/v1/certificates/{id}/paper",
    tag = "certificates",
    params(("id" = String, Path, description = "The certificate")),
    responses(
        (status = 200, body = CertificatePaper),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn paper(
    State(state): State<AppState>,
    access: Permitted<CertificatesView>,
    Path(id): Path<String>,
) -> Result<Json<CertificatePaper>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    let certificate = detail(conn, &access, &row).await?;
    let letterhead = letterhead_of(conn, &access.workspace_id).await?;
    let header: Option<String> =
        sqlx::query_scalar("select branding ->> 'certificateHeader' from workspace where id = $1")
            .bind(&access.workspace_id)
            .fetch_optional(conn)
            .await?
            .flatten();
    Ok(Json(CertificatePaper {
        certificate,
        institution: PaperInstitution { letterhead, header },
    }))
}
