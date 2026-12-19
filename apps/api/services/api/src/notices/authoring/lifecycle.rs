//! Putting a notice on show and taking it back to a draft.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde_json::json;

use crate::notices::{
    model::{self, GONE, NoticeEnvelope, require_manage},
    policy::CommunicationEdit,
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// Put a notice on show. Publishing a published notice changes nothing; a draft gets its day and
/// the event integrations hear about it.
#[utoipa::path(
    post,
    path = "/v1/notices/{id}/publish",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 200, body = NoticeEnvelope),
        (status = 400, description = "There is no message to publish", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author or an administrator", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn publish(
    State(state): State<AppState>,
    access: Permitted<CommunicationEdit>,
    Path(id): Path<String>,
) -> Result<Json<NoticeEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query("select 1 from notice where id = $1 and workspace_id = $2 for update")
        .bind(&id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(GONE))?;
    let current = model::get(conn, &access, &id).await?;
    require_manage(&current)?;
    if current.body.is_empty() {
        return Err(ApiError::invalid("Write the message before publishing it.").into());
    }
    if current.status == "draft" {
        sqlx::query(
            "update notice set published_at = now() at time zone 'utc', updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(&id)
        .execute(&mut *conn)
        .await?;
        outbox::enqueue(
            conn,
            &NewEvent {
                workspace_id: &access.workspace_id,
                topic: "notice.published",
                aggregate_type: "notice",
                aggregate_id: &id,
                payload: &json!({"noticeId": id, "title": current.title}),
            },
        )
        .await?;
    }
    let notice = model::get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(NoticeEnvelope { notice }))
}

/// Take a notice off show, back to a draft.
#[utoipa::path(
    post,
    path = "/v1/notices/{id}/unpublish",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 200, body = NoticeEnvelope),
        (status = 403, description = "Not its author or an administrator", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn unpublish(
    State(state): State<AppState>,
    access: Permitted<CommunicationEdit>,
    Path(id): Path<String>,
) -> Result<Json<NoticeEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query("select 1 from notice where id = $1 and workspace_id = $2 for update")
        .bind(&id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(GONE))?;
    let current = model::get(conn, &access, &id).await?;
    require_manage(&current)?;
    if current.status != "draft" {
        sqlx::query(
            "update notice set published_at = null, updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    }
    let notice = model::get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(NoticeEnvelope { notice }))
}
