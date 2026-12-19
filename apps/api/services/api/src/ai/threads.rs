//! A person's conversations: listed, started, read, renamed and deleted.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::{cut_utf16, is_js_space};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    Assistant, input,
    model::{ISO, Message, Thread, ThreadRead, owned, thread_missing},
};
use crate::{
    auth::Staffer,
    error::AppError,
    http::{Done, JsonBody, record_id},
    state::AppState,
};

/// The most conversations the list holds.
const THREAD_LIMIT: i64 = 50;
/// The most characters of a title.
pub(super) const MAX_TITLE_CHARS: usize = 80;

/// Whether an assistant is set up here.
#[derive(Debug, Serialize, ToSchema)]
pub struct Status {
    /// Whether a provider is configured on this instance.
    pub configured: bool,
    /// The model it answers with, or `null`.
    pub model: Option<String>,
}

/// The person's recent conversations.
#[derive(Debug, Serialize, ToSchema)]
pub struct ThreadList {
    /// Newest first, at most 50.
    pub threads: Vec<Thread>,
}

/// A conversation just started.
#[derive(Debug, Serialize, ToSchema)]
pub struct Created {
    /// Its id.
    pub id: String,
}

/// Whether an AI provider is configured on this instance.
#[utoipa::path(
    get,
    path = "/v1/ai/status",
    tag = "ai",
    responses(
        (status = 200, body = Status),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn status(_: Staffer, assistant: Assistant) -> Json<Status> {
    let model = assistant.model().map(str::to_owned);
    Json(Status {
        configured: model.is_some(),
        model,
    })
}

/// The signed-in user's recent conversations.
#[utoipa::path(
    get,
    path = "/v1/ai/threads",
    tag = "ai",
    responses(
        (status = 200, body = ThreadList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    user: Staffer,
) -> Result<Json<ThreadList>, AppError> {
    let threads = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, title, to_char(updated_at, {ISO}) as updated_at
           from ai_thread where user_id = $1 order by updated_at desc limit $2"
    )))
    .bind(&user.user.id)
    .bind(THREAD_LIMIT)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(ThreadList { threads }))
}

/// Start an empty conversation.
#[utoipa::path(
    post,
    path = "/v1/ai/threads",
    tag = "ai",
    responses(
        (status = 201, body = Created),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    user: Staffer,
) -> Result<(StatusCode, Json<Created>), AppError> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into ai_thread (id, user_id, created_at, updated_at)
         values ($1, $2, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&user.user.id)
    .execute(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

#[derive(FromRow)]
struct MessageRow {
    id: String,
    role: String,
    content: String,
    created_at: String,
}

/// A conversation with its messages.
#[utoipa::path(
    get,
    path = "/v1/ai/threads/{id}",
    tag = "ai",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = ThreadRead),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such conversation for this user", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn read(
    State(state): State<AppState>,
    user: Staffer,
    Path(id): Path<String>,
) -> Result<Json<ThreadRead>, AppError> {
    record_id(&id)?;
    let mut conn = state.pool.acquire().await?;
    let thread = owned(&mut conn, &user.user.id, &id).await?;
    let rows: Vec<MessageRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, role, content, to_char(created_at, {ISO}) as created_at
           from ai_message where thread_id = $1 order by created_at asc"
    )))
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?;
    let messages = rows
        .into_iter()
        .map(|row| Message {
            id: row.id,
            role: row.role,
            content: row.content,
            created_at: row.created_at,
        })
        .collect();
    Ok(Json(ThreadRead { thread, messages }))
}

/// Rename a conversation.
#[utoipa::path(
    patch,
    path = "/v1/ai/threads/{id}",
    tag = "ai",
    params(("id" = String, Path, description = "The conversation")),
    request_body(content = Value, description = "title?: at most 400 characters; the first 80 are kept"),
    responses(
        (status = 200, body = Done),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn rename(
    State(state): State<AppState>,
    user: Staffer,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let checked = input::rename_body(&body)?;
    let title = cut_utf16(
        checked
            .text("title")
            .unwrap_or_default()
            .trim_matches(is_js_space),
        MAX_TITLE_CHARS,
    );
    let mut conn = state.pool.acquire().await?;
    owned(&mut conn, &user.user.id, &id).await?;
    sqlx::query("update ai_thread set title = $2 where id = $1 and user_id = $3")
        .bind(&id)
        .bind(title)
        .bind(&user.user.id)
        .execute(&mut *conn)
        .await?;
    Ok(Json(Done::ok()))
}

/// Delete a conversation and its messages.
#[utoipa::path(
    delete,
    path = "/v1/ai/threads/{id}",
    tag = "ai",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    user: Staffer,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let deleted = sqlx::query("delete from ai_thread where id = $1 and user_id = $2")
        .bind(&id)
        .bind(&user.user.id)
        .execute(&state.pool)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(thread_missing());
    }
    Ok(Json(Done::ok()))
}
