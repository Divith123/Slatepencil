//! What the assistant returns, and the reads its routes share.

use api_contract::ApiError;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A conversation.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    /// The conversation.
    pub id: String,
    /// Empty until the first message names it.
    pub title: String,
    /// When it last changed.
    pub updated_at: String,
}

/// One turn, once complete.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    /// The turn.
    pub id: String,
    /// `user` or `assistant`.
    pub role: String,
    /// What was said.
    pub content: String,
    /// When it was stored.
    pub created_at: String,
}

/// A conversation with what was said in it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ThreadRead {
    /// The conversation.
    pub thread: Thread,
    /// Oldest first.
    pub messages: Vec<Message>,
}

pub(super) fn thread_missing() -> AppError {
    ApiError::not_found("Conversation not found.").into()
}

/// The thread when it is this person's own; anyone else's is reported as not found.
pub(super) async fn owned(
    conn: &mut PgConnection,
    user_id: &str,
    id: &str,
) -> Result<Thread, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, title, to_char(updated_at, {ISO}) as updated_at
           from ai_thread where id = $1 and user_id = $2"
    )))
    .bind(id)
    .bind(user_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(thread_missing)
}
