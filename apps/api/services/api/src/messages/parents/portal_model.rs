//! A parent's conversations as the portal shows them.

use std::collections::HashMap;

use api_contract::ApiError;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::messages::{
    delivery::sql::{has_urgent, unread_for},
    model::{ConversationMessage, ISO, MessageRow, message_columns, message_of, person_name},
};
use crate::{error::AppError, extract::kinds::Parent};

const GONE: &str = "That conversation was not found.";

/// A conversation as a parent's list shows it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalConversation {
    /// The conversation.
    pub id: String,
    /// What it is about.
    pub subject: String,
    /// `open` or `closed`.
    pub status: String,
    /// The child.
    pub person_id: String,
    /// The child's name.
    pub person_name: String,
    /// When the last message was sent (UTC, ISO 8601).
    pub last_message_at: String,
    /// The start of the last message.
    pub last_preview: String,
    /// `staff` or `family`.
    pub last_side: String,
    /// How many messages it holds.
    pub message_count: i32,
    /// A message from someone else has come since the parent last opened it.
    pub unread: bool,
    /// Any message in it was marked urgent.
    pub urgent: bool,
    /// Messages from the institution that still wait for the parent to confirm them.
    pub to_acknowledge: i64,
}

/// A conversation with its messages, for a parent.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalConversationDetail {
    /// The conversation as the list shows it.
    #[serde(flatten)]
    pub conversation: PortalConversation,
    /// Its messages, oldest first, with no delivery log.
    pub messages: Vec<ConversationMessage>,
    /// Whether the conversation is open.
    pub can_reply: bool,
}

/// `{ "conversations": [ … ] }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalConversationList {
    /// The parent's conversations, newest first, at most 100.
    pub conversations: Vec<PortalConversation>,
}

/// `{ "conversation": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalConversationEnvelope {
    /// The conversation.
    pub conversation: PortalConversationDetail,
}

#[derive(FromRow)]
pub(in crate::messages) struct Summary {
    id: String,
    student_id: String,
    subject: String,
    status: String,
    last_message_at: String,
    last_preview: String,
    last_side: String,
    message_count: i32,
    first_name: String,
    last_name: String,
    unread: bool,
    urgent: bool,
    to_acknowledge: i64,
}

impl Summary {
    pub(in crate::messages) fn into_conversation(self) -> PortalConversation {
        PortalConversation {
            person_name: person_name(&self.first_name, &self.last_name),
            id: self.id,
            subject: self.subject,
            status: self.status,
            person_id: self.student_id,
            last_message_at: self.last_message_at,
            last_preview: self.last_preview,
            last_side: self.last_side,
            message_count: self.message_count,
            unread: self.unread,
            urgent: self.urgent,
            to_acknowledge: self.to_acknowledge,
        }
    }
}

/// The select of a parent's conversation summaries. `$1` is the institution, `$2` the children and
/// `$3` the parent's account.
pub(in crate::messages) fn summary_select() -> String {
    format!(
        "select c.id, c.student_id, c.subject, c.status, to_char(c.last_message_at, {ISO}) as last_message_at,
                c.last_preview, c.last_side, c.message_count, s.first_name, s.last_name,
                {} as unread, {} as urgent,
                (select count(*) from conversation_message m join message_delivery d on d.message_id = m.id
                  where m.conversation_id = c.id and m.needs_acknowledgement
                    and d.recipient_user_id = $3 and d.channel = 'app' and d.acknowledged_at is null) as to_acknowledge
           from conversation c join student s on s.id = c.student_id
          where c.workspace_id = $1 and c.student_id = any($2)",
        unread_for("c", "$3"),
        has_urgent("c")
    )
}

pub(in crate::messages) fn children(parent: &Parent) -> Vec<&str> {
    parent.children.iter().map(|c| c.id.as_str()).collect()
}

/// A conversation about one of the parent's children, or a 404.
pub(in crate::messages) async fn find(
    conn: &mut PgConnection,
    parent: &Parent,
    id: &str,
) -> Result<(), AppError> {
    let found: bool = sqlx::query_scalar(
        "select exists (select 1 from conversation where id = $1 and workspace_id = $2 and student_id = any($3))",
    )
    .bind(id)
    .bind(&parent.workspace_id)
    .bind(children(parent))
    .fetch_one(conn)
    .await?;
    if found {
        Ok(())
    } else {
        Err(ApiError::not_found(GONE).into())
    }
}

pub(in crate::messages) async fn detail(
    conn: &mut PgConnection,
    parent: &Parent,
    id: &str,
) -> Result<PortalConversationDetail, AppError> {
    find(conn, parent, id).await?;
    let summary: Summary = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} and c.id = $4",
        summary_select()
    )))
    .bind(&parent.workspace_id)
    .bind(children(parent))
    .bind(&parent.user.id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found(GONE))?;
    let messages: Vec<MessageRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from conversation_message m where m.conversation_id = $1 order by m.created_at, m.id",
        message_columns()
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<&str> = messages.iter().map(|m| m.id.as_str()).collect();
    let confirmed: Vec<(String, Option<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select message_id, to_char(acknowledged_at, {ISO}) from message_delivery
          where recipient_user_id = $1 and channel = 'app' and message_id = any($2)"
    )))
    .bind(&parent.user.id)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let confirmed: HashMap<String, Option<String>> = confirmed.into_iter().collect();
    let can_reply = summary.status == "open";
    Ok(PortalConversationDetail {
        conversation: summary.into_conversation(),
        can_reply,
        messages: messages
            .into_iter()
            .map(|m| {
                let when = confirmed.get(&m.id).cloned().flatten();
                let mut shown = message_of(m, Vec::new(), when);
                // How many guardians could not be reached is the institution's business.
                shown.unreachable = 0;
                shown
            })
            .collect(),
    })
}
