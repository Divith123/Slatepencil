//! Naming who holds a conversation, and opening and closing it.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::messages::MESSAGE_LIMITS;
use persistence::tenant::TenantTx;

use crate::messages::{
    desk::access::{self, NOT_HELD, may_manage, may_read_all},
    desk::list::detail,
    input,
    model::ConversationEnvelope,
    policy::MessagesEdit,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
};

/// Name who holds a conversation. Only someone who holds it, or may read them all, may; only the
/// latter may leave it unheld. Someone who names others and not themselves has passed it on and is
/// then told it was not found.
#[utoipa::path(
    put,
    path = "/v1/messages/{id}/participants",
    tag = "messages",
    params(("id" = String, Path, description = "The conversation")),
    request_body(content = Value, description = "memberIds: up to 20 members of staff"),
    responses(
        (status = 200, body = ConversationEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Neither holds it nor may read them all", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn participants(
    State(state): State<AppState>,
    access: Permitted<MessagesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ConversationEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::participants_body(&body)?;
    let mut ids: Vec<String> = Vec::new();
    for member in kept
        .list("memberIds")
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
    {
        if !ids.iter().any(|seen| seen == member) {
            ids.push(member.to_owned());
        }
    }
    if ids.len() > MESSAGE_LIMITS.participants {
        return Err(ApiError::invalid(format!(
            "A conversation is held by at most {} people.",
            MESSAGE_LIMITS.participants
        ))
        .into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    access::find(conn, &access, &id).await?;
    // Held, so two people naming holders at once leave one list, not a mixture.
    sqlx::query("select 1 from conversation where id = $1 for update")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    let mut now = access::holders_of(conn, &access.workspace_id, &[id.as_str()]).await?;
    if !may_manage(&access, &now.remove(&id).unwrap_or_default()) {
        return Err(ApiError::Forbidden(NOT_HELD.to_owned()).into());
    }
    if ids.is_empty() && !may_read_all(&access) {
        return Err(ApiError::invalid("Name at least one person to hold it.").into());
    }
    if !ids.is_empty() {
        let found: Vec<String> = sqlx::query_scalar(
            "select role from workspace_member where workspace_id = $1 and id = any($2)",
        )
        .bind(&access.workspace_id)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;
        if found.len() != ids.len() || found.iter().any(|r| authz::roles::is_portal_role(r)) {
            return Err(ApiError::not_found("One of those people was not found.").into());
        }
    }
    sqlx::query("delete from conversation_staff where conversation_id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "insert into conversation_staff (conversation_id, member_id) select $1, m from unnest($2::text[]) as m",
    )
    .bind(&id)
    .bind(&ids)
    .execute(&mut *conn)
    .await?;
    tx.commit().await?;
    // The change is kept before the answer is read, as the legacy did: someone who passes a
    // conversation on and leaves themselves out is told it was not found, but it has been passed.
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conversation = detail(tx.conn(), &access, &id).await?;
    Ok(Json(ConversationEnvelope { conversation }))
}

/// Opens or closes a conversation for someone who may manage it.
async fn set_status(
    state: &AppState,
    access: &Access,
    id: &str,
    status: &'static str,
) -> Result<Json<ConversationEnvelope>, AppError> {
    record_id(id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = access::find(conn, access, id).await?;
    sqlx::query("select 1 from conversation where id = $1 for update")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    let mut holders = access::holders_of(conn, &access.workspace_id, &[id]).await?;
    if !may_manage(access, &holders.remove(id).unwrap_or_default()) {
        return Err(ApiError::Forbidden(NOT_HELD.to_owned()).into());
    }
    let current: String = sqlx::query_scalar("select status from conversation where id = $1")
        .bind(&row.id)
        .fetch_one(&mut *conn)
        .await?;
    if current == status {
        return Err(if status == "closed" {
            ApiError::conflict("already-closed", "It is already closed.")
        } else {
            ApiError::conflict("already-open", "It is already open.")
        }
        .into());
    }
    sqlx::query(
        "update conversation set status = $2,
                closed_at = case when $2 = 'closed' then now() at time zone 'utc' end,
                updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(status)
    .execute(&mut *conn)
    .await?;
    let conversation = detail(conn, access, id).await?;
    tx.commit().await?;
    Ok(Json(ConversationEnvelope { conversation }))
}

/// Close a conversation. Only someone who holds it, or may read them all.
#[utoipa::path(
    post,
    path = "/v1/messages/{id}/close",
    tag = "messages",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = ConversationEnvelope),
        (status = 403, description = "Neither holds it nor may read them all", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn close(
    State(state): State<AppState>,
    access: Permitted<MessagesEdit>,
    Path(id): Path<String>,
) -> Result<Json<ConversationEnvelope>, AppError> {
    set_status(&state, &access, &id, "closed").await
}

/// Open a closed conversation again. Only someone who holds it, or may read them all.
#[utoipa::path(
    post,
    path = "/v1/messages/{id}/reopen",
    tag = "messages",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = ConversationEnvelope),
        (status = 403, description = "Neither holds it nor may read them all", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already open", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn reopen(
    State(state): State<AppState>,
    access: Permitted<MessagesEdit>,
    Path(id): Path<String>,
) -> Result<Json<ConversationEnvelope>, AppError> {
    set_status(&state, &access, &id, "open").await
}
