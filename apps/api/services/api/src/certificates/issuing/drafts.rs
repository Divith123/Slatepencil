//! Drafts: preparing one from a template, preparing the replacement of an issued certificate, and
//! changing or throwing away a draft. Only a draft is ever changed here; issuing is `signing`.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::is_js_space;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::certificates::{
    dto::CertificateEnvelope,
    input,
    issuing::holder::holder_of,
    model::{detail, find},
    policy::{CertificatesDelete, CertificatesEdit},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// The request a draft answers must be about a certificate, still open, and about the same person.
async fn check_request(
    conn: &mut PgConnection,
    workspace: &str,
    request: &str,
    student: &str,
) -> Result<(), AppError> {
    let found: Option<(String, String, Option<String>)> = sqlx::query_as(
        "select type, status, student_id from service_request where id = $1 and workspace_id = $2",
    )
    .bind(request)
    .bind(workspace)
    .fetch_optional(conn)
    .await?;
    let Some((kind, status, about)) = found else {
        return Err(ApiError::invalid("That request was not found.").into());
    };
    if kind != "certificate" {
        return Err(ApiError::invalid("That request is not for a certificate.").into());
    }
    if status != "open" && status != "in-progress" {
        return Err(ApiError::invalid("That request is already closed.").into());
    }
    if about.is_some_and(|about| about != student) {
        return Err(ApiError::invalid("That request is about another {person}.").into());
    }
    Ok(())
}

/// The certificate is not a draft: it is not found, or it is issued and so cannot change.
async fn refuse_non_draft(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<AppError, AppError> {
    find(conn, workspace, id).await?;
    Ok(ApiError::conflict(
        "already-issued",
        "This certificate is issued, so it cannot be changed. Revoke it or issue a replacement.",
    )
    .into())
}

/// Prepare a draft from a template, for one person. A draft from a request must be about the
/// person the request is about, and the request must still be open.
#[utoipa::path(
    post,
    path = "/v1/certificates",
    tag = "certificates",
    request_body(content = Value, description = "templateId, studentId; requestId?, purpose?, remarks?"),
    responses(
        (status = 201, body = CertificateEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn prepare(
    State(state): State<AppState>,
    access: Permitted<CertificatesEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CertificateEnvelope>), AppError> {
    let kept = input::prepare_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let template: Option<(String, String, bool)> = sqlx::query_as(
        "select id, kind, archived_at is not null from certificate_template where id = $1 and workspace_id = $2",
    )
    .bind(kept.text("templateId").unwrap_or_default())
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((template, kind, archived)) = template else {
        return Err(ApiError::invalid("That template was not found.").into());
    };
    if archived {
        return Err(ApiError::invalid("That template is archived. Choose one in use.").into());
    }
    let holder = holder_of(
        conn,
        &access.workspace_id,
        kept.text("studentId").unwrap_or_default(),
    )
    .await?
    .ok_or_else(|| ApiError::invalid("That {person} was not found."))?;
    let request = kept.text("requestId");
    if let Some(request) = request {
        check_request(conn, &access.workspace_id, request, &holder.id).await?;
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into certificate (id, workspace_id, template_id, kind, student_id, student_name, class_name,
                purpose, remarks, request_id, prepared_by_member_id, prepared_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&template)
    .bind(&kind)
    .bind(&holder.id)
    .bind(&holder.name)
    .bind(&holder.class_name)
    .bind(kept.text("purpose").unwrap_or_default().trim_matches(is_js_space))
    .bind(kept.text("remarks").unwrap_or_default().trim_matches(is_js_space))
    .bind(request)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let row = find(conn, &access.workspace_id, &id).await?;
    let certificate = detail(conn, &access, &row).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(CertificateEnvelope { certificate }),
    ))
}

/// Prepare a replacement for an issued certificate, with the same template, person, purpose and
/// remarks. The certificate it replaces stays valid until the replacement is issued.
#[utoipa::path(
    post,
    path = "/v1/certificates/{id}/reissue",
    tag = "certificates",
    params(("id" = String, Path, description = "The certificate to replace")),
    responses(
        (status = 201, body = CertificateEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Not issued, the person's record is gone, or it already has a replacement", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn reissue(
    State(state): State<AppState>,
    access: Permitted<CertificatesEdit>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<CertificateEnvelope>), AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    if row.status != "issued" {
        return Err(ApiError::conflict(
            "not-issued",
            "Only an issued certificate can be replaced.",
        )
        .into());
    }
    let Some(student) = &row.student_id else {
        return Err(ApiError::conflict(
            "record-removed",
            "The {person}'s record was removed, so it cannot be issued again.",
        )
        .into());
    };
    let holder = holder_of(conn, &access.workspace_id, student)
        .await?
        .ok_or_else(|| {
            ApiError::conflict("record-removed", "The {person}'s record was removed.")
        })?;
    let next = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into certificate (id, workspace_id, template_id, kind, student_id, student_name, class_name,
                purpose, remarks, replaces_id, prepared_by_member_id, prepared_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(&next)
    .bind(&access.workspace_id)
    .bind(&row.template_id)
    .bind(&row.kind)
    .bind(&holder.id)
    .bind(&holder.name)
    .bind(&holder.class_name)
    .bind(&row.purpose)
    .bind(&row.remarks)
    .bind(&row.id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ApiError::conflict("already-replaced", "This certificate already has a replacement.")
                .into()
        } else {
            AppError::from(error)
        }
    })?;
    let created = find(conn, &access.workspace_id, &next).await?;
    let certificate = detail(conn, &access, &created).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(CertificateEnvelope { certificate }),
    ))
}

/// Change the purpose or remarks of a draft.
#[utoipa::path(
    patch,
    path = "/v1/certificates/{id}",
    tag = "certificates",
    params(("id" = String, Path, description = "The draft")),
    request_body(content = Value, description = "purpose?, remarks?"),
    responses(
        (status = 200, body = CertificateEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already issued", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn change(
    State(state): State<AppState>,
    access: Permitted<CertificatesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CertificateEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::draft_changes(&body)?;
    let tidy = |name: &str| {
        kept.text(name)
            .map(|text| text.trim_matches(is_js_space).to_owned())
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let updated = sqlx::query(
        "update certificate set purpose = coalesce($3, purpose), remarks = coalesce($4, remarks),
                updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2 and status = 'draft'",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(tidy("purpose"))
    .bind(tidy("remarks"))
    .execute(&mut *conn)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(refuse_non_draft(conn, &access.workspace_id, &id).await?);
    }
    let row = find(conn, &access.workspace_id, &id).await?;
    let certificate = detail(conn, &access, &row).await?;
    tx.commit().await?;
    Ok(Json(CertificateEnvelope { certificate }))
}

/// Throw a draft away; an issued certificate is revoked instead.
#[utoipa::path(
    delete,
    path = "/v1/certificates/{id}",
    tag = "certificates",
    params(("id" = String, Path, description = "The draft")),
    responses(
        (status = 204, description = "Thrown away"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already issued", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn discard(
    State(state): State<AppState>,
    access: Permitted<CertificatesDelete>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let removed = sqlx::query(
        "delete from certificate where id = $1 and workspace_id = $2 and status = 'draft'",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .execute(&mut *conn)
    .await?;
    if removed.rows_affected() == 0 {
        return Err(refuse_non_draft(conn, &access.workspace_id, &id).await?);
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
