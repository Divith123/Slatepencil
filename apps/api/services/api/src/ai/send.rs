//! `POST /v1/ai/threads/{id}/messages`: say something to the assistant and read its reply.
//!
//! What goes to the provider is the system prompt (which names the institution and says the
//! assistant cannot see its records), the last 40 turns of this conversation, and the new message,
//! each as the person typed it. No record of the institution is ever added: that is the legacy's
//! own guard, kept. The risk it leaves is that a member of staff may type personal data of a
//! student into the box, and it then travels to the provider; a deployment that must prevent it
//! installs no provider.

use axum::{
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use domain_core::text::{cut_utf16, is_js_space};
use sqlx::FromRow;
use uuid::Uuid;

use super::{Assistant, Role, Turn, input, model::owned};
use crate::{
    auth::Staffer,
    error::AppError,
    http::{JsonBody, record_id},
    state::AppState,
    storage::Failure,
};

/// The most characters of one message.
const MAX_MESSAGE_CHARS: usize = 8000;
/// The turns of history a reply is given.
const HISTORY_TURNS: i64 = 40;
/// The most characters of a title taken from the first message.
const MAX_TITLE_CHARS: usize = 80;

const SYSTEM_PROMPT: &str = "You are the assistant inside Slatepencil, school and college administration software. Answer briefly and plainly, using Markdown only when it helps. You cannot see the institution's records or change anything in the product yet, so never invent data or claim to have done something. When asked how to do something in Slatepencil, explain the steps instead.";

#[derive(FromRow)]
struct TurnRow {
    role: String,
    content: String,
}

/// What the provider is told: the system prompt and the turns, nothing else.
struct Prompt {
    system: String,
    turns: Vec<Turn>,
}

/// `replace(/\s+/g, " ")`: every run of whitespace becomes one space.
fn collapse_runs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for c in text.chars() {
        if is_js_space(c) {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out
}

async fn institution_name(
    conn: &mut sqlx::PgConnection,
    workspace_id: &str,
) -> Result<Option<String>, AppError> {
    Ok(
        sqlx::query_scalar("select name from workspace where id = $1")
            .bind(workspace_id)
            .fetch_optional(conn)
            .await?,
    )
}

/// The last turns of the conversation, oldest first, then what was just said. The system prompt
/// names the institution and nothing else about it.
async fn prompt_for(
    conn: &mut sqlx::PgConnection,
    thread: &str,
    content: &str,
    institution: Option<String>,
) -> Result<Prompt, AppError> {
    let earlier: Vec<TurnRow> = sqlx::query_as(
        "select role, content from ai_message where thread_id = $1 order by created_at desc limit $2",
    )
    .bind(thread)
    .bind(HISTORY_TURNS)
    .fetch_all(conn)
    .await?;
    let mut turns: Vec<Turn> = earlier
        .into_iter()
        .rev()
        .map(|row| Turn {
            role: if row.role == "assistant" {
                Role::Assistant
            } else {
                Role::User
            },
            content: row.content,
        })
        .collect();
    turns.push(Turn {
        role: Role::User,
        content: content.to_owned(),
    });
    let system = match institution {
        Some(name) => format!("{SYSTEM_PROMPT} The institution is {name}."),
        None => SYSTEM_PROMPT.to_owned(),
    };
    Ok(Prompt { system, turns })
}

/// Send a message and read the reply as plain text.
///
/// The finished reply is stored on the conversation together with the message. The reply is sent
/// whole, not chunk by chunk.
#[utoipa::path(
    post,
    path = "/v1/ai/threads/{id}/messages",
    tag = "ai",
    params(("id" = String, Path, description = "The conversation")),
    request_body(content = Value, description = "content: what to say (at most 8000 characters)"),
    responses(
        (status = 200, description = "The reply, text/plain", body = String, content_type = "text/plain"),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The tab shows another institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 413, description = "The message is too long", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 502, description = "The provider refused or failed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 503, description = "No AI provider is configured", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn send(
    State(state): State<AppState>,
    active: Staffer,
    assistant: Assistant,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Response, Failure> {
    record_id(&id)?;
    let sent = input::message_body(&body)?;
    let mut conn = state.pool.acquire().await.map_err(AppError::from)?;
    let thread = owned(&mut conn, &active.user.id, &id).await?;

    let content = sent
        .text("content")
        .unwrap_or_default()
        .trim_matches(is_js_space)
        .to_owned();
    if content.is_empty() {
        return Err(api_contract::ApiError::invalid("Write a message first.").into());
    }
    if content.encode_utf16().count() > MAX_MESSAGE_CHARS {
        return Err(Failure::too_large("That message is too long."));
    }
    if assistant.model().is_none() {
        return Err(Failure::not_set_up(
            "No AI provider is configured on this instance.",
        ));
    }
    let institution = match &active.membership {
        Some(m) => institution_name(&mut conn, &m.workspace_id).await?,
        None => None,
    };
    let prompt = prompt_for(&mut conn, &id, &content, institution).await?;
    // The connection goes back to the pool before the provider is called: nothing is held open
    // while a slow network call is made.
    drop(conn);

    let reply = assistant
        .reply(&prompt.system, &prompt.turns)
        .await
        .map_err(|error| Failure::bad_gateway(error.sentence()))?;

    let title = cut_utf16(&collapse_runs(&content), MAX_TITLE_CHARS);
    let mut tx = state.pool.begin().await.map_err(AppError::from)?;
    record(
        &mut tx,
        &thread.id,
        thread.title.is_empty().then_some(title),
        &content,
        &reply,
    )
    .await
    .map_err(AppError::from)?;
    tx.commit().await.map_err(AppError::from)?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
            (header::HeaderName::from_static("x-accel-buffering"), "no"),
        ],
        reply,
    )
        .into_response())
}

/// Stores what the person said and what was answered, names an untitled conversation after the
/// first message and moves the conversation to the top. An empty reply is not stored.
async fn record(
    conn: &mut sqlx::PgConnection,
    thread: &str,
    title: Option<String>,
    said: &str,
    reply: &str,
) -> Result<(), sqlx::Error> {
    let insert = "insert into ai_message (id, thread_id, role, content, created_at)
                  values ($1, $2, $3, $4, clock_timestamp() at time zone 'utc')";
    sqlx::query(insert)
        .bind(Uuid::new_v4().to_string())
        .bind(thread)
        .bind("user")
        .bind(said)
        .execute(&mut *conn)
        .await?;
    if !reply.trim_matches(is_js_space).is_empty() {
        sqlx::query(insert)
            .bind(Uuid::new_v4().to_string())
            .bind(thread)
            .bind("assistant")
            .bind(reply)
            .execute(&mut *conn)
            .await?;
    }
    sqlx::query(
        "update ai_thread set updated_at = clock_timestamp() at time zone 'utc',
                title = coalesce($2, title)
          where id = $1",
    )
    .bind(thread)
    .bind(title)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
