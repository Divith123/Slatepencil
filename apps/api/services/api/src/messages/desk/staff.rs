//! Writing to conversations as staff: starting one, replying, taking it, naming who holds it,
//! closing and opening it, and marking it read.
//!
//! Nothing is sent from a request. A message and the log of its deliveries are kept in one
//! transaction; the email rows wait (`accepted_at` and `failed_at` empty) for the worker that mails.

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
    delivery::family::family_of,
    delivery::store::{NewMessage, append_message, mark_read, record_for_family, record_for_staff},
    desk::access,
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

fn refuse(problems: &[String]) -> Result<(), ApiError> {
    match problems.first() {
        Some(problem) => Err(ApiError::invalid(problem.clone())),
        None => Ok(()),
    }
}

/// Sends a message from staff: the family's portal and email, and the portal of the colleagues who
/// hold the conversation.
async fn send_as_staff(
    conn: &mut PgConnection,
    access: &Access,
    conversation: &str,
    student: &str,
    kept: &crate::http::pipe::Kept,
) -> Result<(), AppError> {
    let family = family_of(conn, &access.workspace_id, student).await?;
    let message = append_message(
        conn,
        conversation,
        &NewMessage {
            side: "staff",
            author_user_id: &access.user.id,
            author_name: &access.user.name,
            body: kept.text("body").unwrap_or_default(),
            urgent: kept.flag("urgent") == Some(true),
            needs_acknowledgement: kept.flag("needsAcknowledgement") == Some(true),
            unreachable: family.unreachable,
        },
    )
    .await?;
    record_for_family(conn, &message, &family.members).await?;
    let mut holders = access::holders_of(conn, &access.workspace_id, &[conversation]).await?;
    let holders = holders.remove(conversation).unwrap_or_default();
    let colleagues: Vec<_> = holders
        .iter()
        .filter(|h| h.user_id != access.user.id)
        .collect();
    record_for_staff(conn, &message, &colleagues).await?;
    Ok(())
}

/// Start a conversation with the family of a child, and send the first message.
#[utoipa::path(
    post,
    path = "/v1/messages",
    tag = "messages",
    request_body(content = Value, description = "studentId, subject, body; urgent?, needsAcknowledgement?"),
    responses(
        (status = 201, body = ConversationEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not a student of this institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn start(
    State(state): State<AppState>,
    access: Permitted<MessagesEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ConversationEnvelope>), AppError> {
    let kept = input::start_body(&body)?;
    refuse(&message_problems(
        kept.text("subject"),
        kept.text("body").unwrap_or_default(),
    ))?;
    let student = kept.text("studentId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let found: bool = sqlx::query_scalar(
        "select exists (select 1 from student where id = $1 and workspace_id = $2)",
    )
    .bind(student)
    .bind(&access.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    if !found {
        return Err(ApiError::not_found("That {person} was not found.").into());
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into conversation (id, workspace_id, student_id, subject, started_by, created_by_id,
                created_by_name, last_message_at, last_preview, last_side)
         values ($1, $2, $3, $4, 'staff', $5, $6, clock_timestamp() at time zone 'utc', $7, 'staff')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(student)
    .bind(kept.text("subject").unwrap_or_default().trim())
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(preview_of(kept.text("body").unwrap_or_default()))
    .execute(&mut *conn)
    .await?;
    sqlx::query("insert into conversation_staff (conversation_id, member_id) values ($1, $2)")
        .bind(&id)
        .bind(&access.member_id)
        .execute(&mut *conn)
        .await?;
    send_as_staff(conn, &access, &id, student, &kept).await?;
    mark_read(conn, &id, &access.user.id).await?;
    let conversation = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ConversationEnvelope { conversation }),
    ))
}

/// Reply on a conversation. Replying to one nobody holds takes it.
#[utoipa::path(
    post,
    path = "/v1/messages/{id}/messages",
    tag = "messages",
    params(("id" = String, Path, description = "The conversation")),
    request_body(content = Value, description = "body; urgent?, needsAcknowledgement?"),
    responses(
        (status = 201, body = ConversationEnvelope),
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
    access: Permitted<MessagesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ConversationEnvelope>), AppError> {
    record_id(&id)?;
    let kept = input::reply_body(&body)?;
    refuse(&message_problems(
        None,
        kept.text("body").unwrap_or_default(),
    ))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = access::find(conn, &access, &id).await?;
    sqlx::query(
        "insert into conversation_staff (conversation_id, member_id) values ($1, $2) on conflict do nothing",
    )
    .bind(&id)
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    send_as_staff(conn, &access, &row.id, &row.student_id, &kept).await?;
    mark_read(conn, &id, &access.user.id).await?;
    let conversation = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ConversationEnvelope { conversation }),
    ))
}

/// Hold a conversation.
#[utoipa::path(
    post,
    path = "/v1/messages/{id}/take",
    tag = "messages",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = ConversationEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn take(
    State(state): State<AppState>,
    access: Permitted<MessagesEdit>,
    Path(id): Path<String>,
) -> Result<Json<ConversationEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    access::find(conn, &access, &id).await?;
    sqlx::query(
        "insert into conversation_staff (conversation_id, member_id) values ($1, $2) on conflict do nothing",
    )
    .bind(&id)
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    let conversation = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(ConversationEnvelope { conversation }))
}

/// Note that the caller opened a conversation.
#[utoipa::path(
    post,
    path = "/v1/messages/{id}/read",
    tag = "messages",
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
    access: Permitted<MessagesEdit>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    access::find(conn, &access, &id).await?;
    mark_read(conn, &id, &access.user.id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
