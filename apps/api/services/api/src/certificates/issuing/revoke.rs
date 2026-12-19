//! Revoking an issued certificate. The certificate is locked for the length of the change, so it
//! cannot be revoked while it is being replaced.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::text::is_js_space;
use persistence::tenant::TenantTx;
use serde_json::json;

use crate::certificates::{
    dto::CertificateEnvelope,
    input,
    issuing::issue::locked,
    model::{detail, find},
    policy::SettingsSigning,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// Revoke an issued certificate, saying why. Anyone who checks its code is told it was revoked.
#[utoipa::path(
    post,
    path = "/v1/certificates/{id}/revoke",
    tag = "certificates",
    params(("id" = String, Path, description = "The certificate")),
    request_body(content = Value, description = "reason"),
    responses(
        (status = 200, body = CertificateEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A draft, or already revoked", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn revoke(
    State(state): State<AppState>,
    access: Permitted<SettingsSigning>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CertificateEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::revoke_body(&body)?;
    let why = kept
        .text("reason")
        .unwrap_or_default()
        .trim_matches(is_js_space);
    if why.is_empty() {
        return Err(ApiError::invalid(
            "Say why it is revoked. It stays on the record beside the certificate.",
        )
        .into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = locked(conn, &access.workspace_id, &id).await?;
    if row.status == "draft" {
        return Err(ApiError::conflict("is-draft", "A draft is discarded, not revoked.").into());
    }
    if row.status == "revoked" {
        return Err(
            ApiError::conflict("already-revoked", "This certificate is already revoked.").into(),
        );
    }
    sqlx::query(
        "update certificate set status = 'revoked', revoked_at = now() at time zone 'utc',
                revoked_by_name = $2, revoke_reason = $3, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(&access.user.name)
    .bind(why)
    .execute(&mut *conn)
    .await?;
    if let Some(student) = &row.student_id {
        let access: &Access = &access;
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "student",
                target_id: student,
                kind: "certificate.revoked",
                summary: format!(
                    "revoked {} {}: {}",
                    esc(row.title.as_deref().unwrap_or_default()),
                    esc(row.number.as_deref().unwrap_or_default()),
                    esc(why)
                ),
                details: json!({"certificateId": id}),
            },
        )
        .await?;
    }
    let revoked = find(conn, &access.workspace_id, &id).await?;
    let certificate = detail(conn, &access, &revoked).await?;
    tx.commit().await?;
    Ok(Json(CertificateEnvelope { certificate }))
}
