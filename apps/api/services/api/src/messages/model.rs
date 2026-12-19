//! What a conversation looks like to the person asking.

use domain_institution::messages::{DeliveryTimes, stage_of};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// The child a conversation is about.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPerson {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class.
    pub class_name: Option<String>,
}

/// A member of staff who holds a conversation.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Participant {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// A conversation as a list shows it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConversationItem {
    /// The conversation.
    pub id: String,
    /// What it is about.
    pub subject: String,
    /// `open` or `closed`.
    pub status: String,
    /// The child.
    pub person: ConversationPerson,
    /// `staff` or `family`.
    pub started_by: String,
    /// Who began it.
    pub created_by_name: String,
    /// Staff who hold it; empty until someone takes it.
    pub participants: Vec<Participant>,
    /// When the last message was sent (UTC, ISO 8601).
    pub last_message_at: String,
    /// The start of the last message.
    pub last_preview: String,
    /// `staff` or `family`.
    pub last_side: String,
    /// How many messages it holds.
    pub message_count: i32,
    /// A message from someone else has come since the caller last opened it.
    pub unread: bool,
    /// Any message in it was marked urgent.
    pub urgent: bool,
}

/// How far one delivery got.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MessageDelivery {
    /// The delivery.
    pub id: String,
    /// The message.
    pub message_id: String,
    /// `app` or `email`.
    pub channel: String,
    /// Who it went to.
    pub recipient_name: String,
    /// `failed`, `sent`, `accepted`, `delivered`, `read` or `acknowledged`.
    pub stage: &'static str,
    /// Why the provider refused it, for a failed delivery.
    pub failure: String,
    /// When it was handed over.
    pub sent_at: Option<String>,
    /// When the mail provider took it.
    pub accepted_at: Option<String>,
    /// When it reached the person.
    pub delivered_at: Option<String>,
    /// When they opened it.
    pub read_at: Option<String>,
    /// When they confirmed it.
    pub acknowledged_at: Option<String>,
    /// When the provider refused it.
    pub failed_at: Option<String>,
}

/// A message with what is known about its deliveries.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConversationMessage {
    /// The message.
    pub id: String,
    /// `staff` or `family`.
    pub side: String,
    /// Who wrote it.
    pub author_name: String,
    /// What it says.
    pub body: String,
    /// When it was sent (UTC, ISO 8601).
    pub created_at: String,
    /// Sent at once by every channel and marked so it is not missed.
    pub urgent: bool,
    /// The sender asked each reader to confirm they have read it.
    pub needs_acknowledgement: bool,
    /// Guardians who had no way to read it because they have no portal account.
    pub unreachable: i32,
    /// When the viewer confirmed it, for a message that asks for it.
    pub acknowledged_at: Option<String>,
    /// The delivery log, shown to staff only.
    pub deliveries: Vec<MessageDelivery>,
}

/// A conversation with its messages.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConversationDetail {
    /// The conversation as the list shows it.
    #[serde(flatten)]
    pub conversation: ConversationItem,
    /// Its messages, oldest first.
    pub messages: Vec<ConversationMessage>,
    /// Whether the viewer may close it and name who holds it.
    pub can_manage: bool,
}

/// `{ "conversation": … }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ConversationEnvelope {
    /// The conversation.
    pub conversation: ConversationDetail,
}

/// How many conversations stand where, among those the caller may see.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ConversationCounts {
    /// With a message the caller has not opened.
    pub unread: i64,
    /// Open, and held by nobody.
    pub unassigned: i64,
    /// Open.
    pub open: i64,
    /// Open, and held by the caller.
    pub mine: i64,
}

/// A page of conversations.
#[derive(Debug, Serialize, ToSchema)]
pub struct ConversationList {
    /// The conversations on this page, newest first.
    pub conversations: Vec<ConversationItem>,
    /// How many match in all.
    pub total: i64,
    /// How many stand where, whatever the filters.
    pub counts: ConversationCounts,
}

/// A person's name as a list shows it: the first name and the last, whichever there are.
pub(super) fn person_name(first: &str, last: &str) -> String {
    [first, last]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A conversation as stored, with the child.
#[derive(Debug, FromRow)]
pub(super) struct ConversationRow {
    pub(super) id: String,
    pub(super) student_id: String,
    pub(super) subject: String,
    pub(super) status: String,
    pub(super) started_by: String,
    pub(super) created_by_name: String,
    pub(super) last_message_at: String,
    pub(super) last_preview: String,
    pub(super) last_side: String,
    pub(super) message_count: i32,
    pub(super) first_name: String,
    pub(super) last_name: String,
    pub(super) admission_number: Option<String>,
    pub(super) class_name: Option<String>,
    pub(super) unread: bool,
    pub(super) urgent: bool,
}

/// The columns of [`ConversationRow`] over `conversation c join student s left join school_class k`;
/// `$user` is the parameter holding the caller's account.
pub(super) fn conversation_columns(user: &str) -> String {
    format!(
        "c.id, c.student_id, c.subject, c.status, c.started_by, c.created_by_name,
         to_char(c.last_message_at, {ISO}) as last_message_at, c.last_preview, c.last_side,
         c.message_count, s.first_name, s.last_name, s.admission_number, k.name as class_name,
         {} as unread, {} as urgent",
        super::delivery::sql::unread_for("c", user),
        super::delivery::sql::has_urgent("c")
    )
}

impl ConversationRow {
    pub(super) fn into_item(self, participants: Vec<Participant>) -> ConversationItem {
        ConversationItem {
            person: ConversationPerson {
                id: self.student_id,
                name: person_name(&self.first_name, &self.last_name),
                admission_number: self.admission_number.unwrap_or_default(),
                class_name: self.class_name,
            },
            id: self.id,
            subject: self.subject,
            status: self.status,
            started_by: self.started_by,
            created_by_name: self.created_by_name,
            participants,
            last_message_at: self.last_message_at,
            last_preview: self.last_preview,
            last_side: self.last_side,
            message_count: self.message_count,
            unread: self.unread,
            urgent: self.urgent,
        }
    }
}

/// A message as stored.
#[derive(Debug, FromRow)]
pub(super) struct MessageRow {
    pub(super) id: String,
    pub(super) side: String,
    pub(super) author_name: String,
    pub(super) body: String,
    pub(super) created_at: String,
    pub(super) urgent: bool,
    pub(super) needs_acknowledgement: bool,
    pub(super) unreachable: i32,
}

/// The columns of [`MessageRow`].
pub(super) fn message_columns() -> String {
    format!(
        "m.id, m.side, m.author_name, m.body, to_char(m.created_at, {ISO}) as created_at,
         m.urgent, m.needs_acknowledgement, m.unreachable"
    )
}

/// A delivery as stored.
#[derive(Debug, FromRow)]
pub(super) struct DeliveryRow {
    id: String,
    message_id: String,
    channel: String,
    recipient_name: String,
    failure: String,
    sent_at: Option<String>,
    accepted_at: Option<String>,
    delivered_at: Option<String>,
    read_at: Option<String>,
    acknowledged_at: Option<String>,
    failed_at: Option<String>,
}

/// The columns of [`DeliveryRow`].
pub(super) fn delivery_columns() -> String {
    let at = |column: &str| format!("to_char(d.{column}, {ISO}) as {column}");
    format!(
        "d.id, d.message_id, d.channel, d.recipient_name, d.failure, {}, {}, {}, {}, {}, {}",
        at("sent_at"),
        at("accepted_at"),
        at("delivered_at"),
        at("read_at"),
        at("acknowledged_at"),
        at("failed_at")
    )
}

impl DeliveryRow {
    /// The message this delivery is of.
    pub(super) fn message_id(&self) -> &str {
        &self.message_id
    }

    fn into_delivery(self) -> MessageDelivery {
        let stage = stage_of(DeliveryTimes {
            acknowledged: self.acknowledged_at.is_some(),
            read: self.read_at.is_some(),
            delivered: self.delivered_at.is_some(),
            accepted: self.accepted_at.is_some(),
            failed: self.failed_at.is_some(),
        });
        MessageDelivery {
            id: self.id,
            message_id: self.message_id,
            channel: self.channel,
            recipient_name: self.recipient_name,
            stage,
            failure: self.failure,
            sent_at: self.sent_at,
            accepted_at: self.accepted_at,
            delivered_at: self.delivered_at,
            read_at: self.read_at,
            acknowledged_at: self.acknowledged_at,
            failed_at: self.failed_at,
        }
    }
}

/// A message with its deliveries; `viewer_acknowledged_at` is the viewer's own confirmation.
pub(super) fn message_of(
    row: MessageRow,
    deliveries: Vec<DeliveryRow>,
    viewer_acknowledged_at: Option<String>,
) -> ConversationMessage {
    ConversationMessage {
        id: row.id,
        side: row.side,
        author_name: row.author_name,
        body: row.body,
        created_at: row.created_at,
        urgent: row.urgent,
        needs_acknowledgement: row.needs_acknowledgement,
        unreachable: row.unreachable,
        acknowledged_at: viewer_acknowledged_at,
        deliveries: deliveries
            .into_iter()
            .map(DeliveryRow::into_delivery)
            .collect(),
    }
}
