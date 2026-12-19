//! Noting that a child who was handed over is back.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;

use crate::gate::{
    clock::STAMP,
    handover::release_model::{self, GateRelease, release_missing},
    handover::students::name_of,
    history::log::log_event,
    policy::GateEdit,
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// Note that a child who was handed over is back, so they can be handed over again later.
#[utoipa::path(
    post,
    path = "/v1/gate/releases/{id}/return",
    tag = "gate",
    params(("id" = String, Path, description = "The release")),
    responses(
        (status = 200, body = GateRelease),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "That is not a handover that is still out", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn returned(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    Path(id): Path<String>,
) -> Result<Json<GateRelease>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let back: Option<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update gate_release set returned_at = {STAMP}, updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and outcome = 'released' and returned_at is null
          returning student_id, released_to"
    )))
    .bind(&access.workspace_id)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((student_id, to)) = back else {
        let known: bool = sqlx::query_scalar(
            "select exists (select 1 from gate_release where workspace_id = $1 and id = $2)",
        )
        .bind(&access.workspace_id)
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
        return Err(if known {
            ApiError::conflict("not-out", "That is not a handover that is still out.").into()
        } else {
            release_missing()
        });
    };
    let child = name_of(conn, &student_id)
        .await?
        .unwrap_or_else(|| "They".to_owned());
    let summary = format!("{child}, handed to {to}, is back.");
    log_event(
        conn,
        &access,
        "release.returned",
        &summary,
        Some(&student_id),
    )
    .await?;
    let done = release_model::release(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(done))
}
