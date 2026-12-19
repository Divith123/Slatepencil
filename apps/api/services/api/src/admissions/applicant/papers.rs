//! The papers an applicant brings: adding one, marking it received or verified, and taking it away.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::escape_braces;
use domain_institution::admissions::clean_paper_name;
use persistence::tenant::TenantTx;
use serde_json::json;
use uuid::Uuid;

use crate::admissions::{
    input::{self, PAPER_STATUSES},
    model::{self, ApplicantEnvelope},
    policy::AdmissionsEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    state::AppState,
};

/// Add a paper to the checklist.
#[utoipa::path(
    post,
    path = "/v1/admissions/{id}/papers",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    request_body(content = Value, description = "name"),
    responses(
        (status = 201, body = ApplicantEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is on the list already", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn add(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ApplicantEnvelope>), AppError> {
    record_id(&id)?;
    let checked = input::paper_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::lock(conn, &access.workspace_id, &id).await?;
    let name = clean_paper_name(checked.text("name").unwrap_or_default())
        .ok_or_else(|| ApiError::invalid("Enter the name of the paper."))?;
    let inserted = sqlx::query(
        "insert into applicant_document (id, applicant_id, name, created_at, updated_at)
         values ($1, $2, $3, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&id)
    .bind(&name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        if is_unique_violation(&error) {
            return Err(ApiError::conflict(
                "paper-listed",
                format!("{} is already on the list.", escape_braces(&name)),
            )
            .into());
        }
        return Err(error.into());
    }
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ApplicantEnvelope { applicant })))
}

/// Mark a paper as required, received or verified.
#[utoipa::path(
    patch,
    path = "/v1/admissions/{id}/papers/{paperId}",
    tag = "admissions",
    params(
        ("id" = String, Path, description = "The applicant"),
        ("paperId" = String, Path, description = "The paper"),
    ),
    request_body(content = Value, description = "status: required, received or verified"),
    responses(
        (status = 200, body = ApplicantEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn set(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path((id, paper_id)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<ApplicantEnvelope>, AppError> {
    record_id(&id)?;
    record_id(&paper_id)?;
    let checked = input::paper_status_body(&body)?;
    let status = PAPER_STATUSES
        .iter()
        .find(|s| Some(**s) == checked.text("status"))
        .ok_or_else(|| ApiError::invalid("A paper is required, received or verified."))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::lock(conn, &access.workspace_id, &id).await?;
    let name: String = sqlx::query_scalar(
        "update applicant_document set status = $3, updated_at = now() at time zone 'utc'
          where id = $1 and applicant_id = $2 returning name",
    )
    .bind(&paper_id)
    .bind(&id)
    .bind(status)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That paper was not found."))?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "applicant",
            target_id: &id,
            kind: "applicant.paper",
            summary: format!("marked {} as {status}", escape_braces(&name)),
            details: json!({}),
        },
    )
    .await?;
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ApplicantEnvelope { applicant }))
}

/// Take a paper off the checklist.
#[utoipa::path(
    delete,
    path = "/v1/admissions/{id}/papers/{paperId}",
    tag = "admissions",
    params(
        ("id" = String, Path, description = "The applicant"),
        ("paperId" = String, Path, description = "The paper"),
    ),
    responses(
        (status = 200, body = ApplicantEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn remove(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path((id, paper_id)): Path<(String, String)>,
) -> Result<Json<ApplicantEnvelope>, AppError> {
    record_id(&id)?;
    record_id(&paper_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::lock(conn, &access.workspace_id, &id).await?;
    let removed = sqlx::query("delete from applicant_document where id = $1 and applicant_id = $2")
        .bind(&paper_id)
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::not_found("That paper was not found.").into());
    }
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ApplicantEnvelope { applicant }))
}
