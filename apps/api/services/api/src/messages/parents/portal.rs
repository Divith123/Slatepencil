//! A parent's side of messages. A parent reaches the conversations about their own children, and
//! every guardian of a child sees the same conversation. They never see the delivery log, which is
//! the institution's record, only whether they have confirmed a message that asks them to.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_institution::messages::{message_problems, preview_of};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::messages::{
    delivery::store::{NewMessage, acknowledge, append_message, mark_read, record_for_staff},
    desk::access,
    input,
    parents::portal_model::{
        PortalConversationEnvelope, PortalConversationList, Summary, children, detail, find,
        summary_select,
    },
};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    http::{JsonBody, record_id},
    state::AppState,
};

const LIST_MAX: i64 = 100;

/// Keeps a parent's message and tells the staff who hold the conversation.
async fn send(
    conn: &mut PgConnection,
    parent: &Parent,
    conversation: &str,
    body: &str,
) -> Result<(), AppError> {
    let message = append_message(
        conn,
        conversation,
        &NewMessage {
            side: "family",
            author_user_id: &parent.user.id,
            author_name: &parent.user.name,
            body,
            urgent: false,
            needs_acknowledgement: false,
            unreachable: 0,
        },
    )
    .await?;
    let mut holders = access::holders_of(conn, &parent.workspace_id, &[conversation]).await?;
    let holders = holders.remove(conversation).unwrap_or_default();
    let all: Vec<_> = holders.iter().collect();
    record_for_staff(conn, &message, &all).await?;
    Ok(())
}

/// The conversations about this parent's children.
#[utoipa::path(
    get,
    path = "/v1/portal/messages",
    tag = "portal",
    responses(
        (status = 200, body = PortalConversationList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn list(
    State(state): State<AppState>,
    parent: Parent,
) -> Result<Json<PortalConversationList>, AppError> {
    if parent.children.is_empty() {
        return Ok(Json(PortalConversationList {
            conversations: Vec::new(),
        }));
    }
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let rows: Vec<Summary> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} order by c.last_message_at desc, c.id limit $4",
        summary_select()
    )))
    .bind(&parent.workspace_id)
    .bind(children(&parent))
    .bind(&parent.user.id)
    .bind(LIST_MAX)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(PortalConversationList {
        conversations: rows.into_iter().map(Summary::into_conversation).collect(),
    }))
}

/// One conversation.
#[utoipa::path(
    get,
    path = "/v1/portal/messages/{id}",
    tag = "portal",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = PortalConversationEnvelope),
        (status = 404, description = "Not about one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn get(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalConversationEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conversation = detail(tx.conn(), &parent, &id).await?;
    Ok(Json(PortalConversationEnvelope { conversation }))
}

/// Start a conversation with the institution about a child.
#[utoipa::path(
    post,
    path = "/v1/portal/messages",
    tag = "portal",
    request_body(content = Value, description = "childId, subject, body"),
    responses(
        (status = 201, body = PortalConversationEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn start(
    State(state): State<AppState>,
    parent: Parent,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PortalConversationEnvelope>), AppError> {
    let kept = input::portal_start_body(&body)?;
    let (subject, text) = (
        kept.text("subject").unwrap_or_default(),
        kept.text("body").unwrap_or_default(),
    );
    if let Some(problem) = message_problems(Some(subject), text).into_iter().next() {
        return Err(ApiError::invalid(problem).into());
    }
    let child = kept.text("childId").unwrap_or_default();
    if !parent.children.iter().any(|c| c.id == child) {
        return Err(ApiError::not_found("Choose your child.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into conversation (id, workspace_id, student_id, subject, started_by, created_by_name,
                last_message_at, last_preview, last_side)
         values ($1, $2, $3, $4, 'family', $5, clock_timestamp() at time zone 'utc', $6, 'family')",
    )
    .bind(&id)
    .bind(&parent.workspace_id)
    .bind(child)
    .bind(subject.trim())
    .bind(&parent.user.name)
    .bind(preview_of(text))
    .execute(&mut *conn)
    .await?;
    send(conn, &parent, &id, text).await?;
    mark_read(conn, &id, &parent.user.id).await?;
    let conversation = detail(conn, &parent, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(PortalConversationEnvelope { conversation }),
    ))
}

/// Reply on a conversation.
#[utoipa::path(
    post,
    path = "/v1/portal/messages/{id}/messages",
    tag = "portal",
    params(("id" = String, Path, description = "The conversation")),
    request_body(content = Value, description = "body"),
    responses(
        (status = 201, body = PortalConversationEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Closed, or full", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn reply(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PortalConversationEnvelope>), AppError> {
    record_id(&id)?;
    let kept = input::portal_reply_body(&body)?;
    let text = kept.text("body").unwrap_or_default();
    if let Some(problem) = message_problems(None, text).into_iter().next() {
        return Err(ApiError::invalid(problem).into());
    }
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    find(conn, &parent, &id).await?;
    send(conn, &parent, &id, text).await?;
    mark_read(conn, &id, &parent.user.id).await?;
    let conversation = detail(conn, &parent, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(PortalConversationEnvelope { conversation }),
    ))
}

/// Note that the parent opened a conversation.
#[utoipa::path(
    post,
    path = "/v1/portal/messages/{id}/read",
    tag = "portal",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 204, description = "Noted"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn read(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    find(conn, &parent, &id).await?;
    mark_read(conn, &id, &parent.user.id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Confirm a message that asks to be confirmed. Confirming again changes nothing.
#[utoipa::path(
    post,
    path = "/v1/portal/messages/{id}/messages/{messageId}/acknowledge",
    tag = "portal",
    params(
        ("id" = String, Path, description = "The conversation"),
        ("messageId" = String, Path, description = "The message"),
    ),
    responses(
        (status = 200, body = PortalConversationEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It does not ask to be confirmed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn acknowledge_message(
    State(state): State<AppState>,
    parent: Parent,
    Path((id, message_id)): Path<(String, String)>,
) -> Result<Json<PortalConversationEnvelope>, AppError> {
    record_id(&id)?;
    record_id(&message_id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    find(conn, &parent, &id).await?;
    acknowledge(conn, &parent.user.id, &id, &message_id).await?;
    let conversation = detail(conn, &parent, &id).await?;
    tx.commit().await?;
    Ok(Json(PortalConversationEnvelope { conversation }))
}
