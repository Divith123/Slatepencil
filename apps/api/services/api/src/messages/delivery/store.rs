//! Keeping a message and the log of what became of it for each person.
//!
//! A delivery row says how far a delivery got and only that: the portal delivers at once, an email
//! row waits with no `accepted_at` and no `failed_at` until the worker that sends mail has handed
//! it to the provider, and nothing is marked delivered, read or confirmed until that is known.

use api_contract::ApiError;
use domain_institution::messages::{MESSAGE_LIMITS, preview_of};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::error::AppError;
use crate::messages::{delivery::family::FamilyMember, desk::access::Holder};

/// A message about to be kept.
pub(in crate::messages) struct NewMessage<'a> {
    pub(in crate::messages) side: &'static str,
    pub(in crate::messages) author_user_id: &'a str,
    pub(in crate::messages) author_name: &'a str,
    pub(in crate::messages) body: &'a str,
    pub(in crate::messages) urgent: bool,
    pub(in crate::messages) needs_acknowledgement: bool,
    pub(in crate::messages) unreachable: i32,
}

/// What the message was kept as.
pub(in crate::messages) struct Kept {
    pub(in crate::messages) id: String,
    /// The moment it was kept, as text PostgreSQL reads back as a timestamp.
    pub(in crate::messages) at: String,
}

/// Adds a message to a conversation that is open and not full, and moves the conversation's last
/// message on. The conversation row is locked first, so two replies at once cannot both slip under
/// the limit or leave the count wrong.
pub(in crate::messages) async fn append_message(
    conn: &mut PgConnection,
    conversation: &str,
    message: &NewMessage<'_>,
) -> Result<Kept, AppError> {
    let row: Option<(String, i32)> =
        sqlx::query_as("select status, message_count from conversation where id = $1 for update")
            .bind(conversation)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((status, count)) = row else {
        return Err(ApiError::conflict("conversation-gone", "That conversation is gone.").into());
    };
    if status == "closed" {
        return Err(
            ApiError::conflict("conversation-closed", "This conversation is closed.").into(),
        );
    }
    if count >= MESSAGE_LIMITS.per_conversation {
        return Err(ApiError::conflict(
            "conversation-full",
            format!(
                "A conversation holds at most {} messages. Start a new one.",
                MESSAGE_LIMITS.per_conversation
            ),
        )
        .into());
    }
    let at: String = sqlx::query_scalar("select (clock_timestamp() at time zone 'utc')::text")
        .fetch_one(&mut *conn)
        .await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into conversation_message (id, conversation_id, side, author_user_id, author_name, body,
                urgent, needs_acknowledgement, unreachable, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::timestamp)",
    )
    .bind(&id)
    .bind(conversation)
    .bind(message.side)
    .bind(message.author_user_id)
    .bind(message.author_name)
    .bind(message.body.trim_matches(domain_core::text::is_js_space))
    .bind(message.urgent)
    .bind(message.needs_acknowledgement)
    .bind(message.unreachable)
    .bind(&at)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "update conversation set last_message_at = $2::timestamp, last_preview = $3, last_side = $4,
                message_count = message_count + 1, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(conversation)
    .bind(&at)
    .bind(preview_of(message.body))
    .bind(message.side)
    .execute(conn)
    .await?;
    Ok(Kept { id, at })
}

/// In the portal at once, and an email on its way for each adult who can read it there.
pub(in crate::messages) async fn record_for_family(
    conn: &mut PgConnection,
    message: &Kept,
    members: &[FamilyMember],
) -> Result<(), sqlx::Error> {
    if members.is_empty() {
        return Ok(());
    }
    let users: Vec<&str> = members.iter().map(|m| m.user_id.as_str()).collect();
    let names: Vec<&str> = members.iter().map(|m| m.name.as_str()).collect();
    for (channel, delivered) in [("app", true), ("email", false)] {
        sqlx::query(
            "insert into message_delivery (id, message_id, recipient_user_id, recipient_name, channel,
                    sent_at, accepted_at, delivered_at)
             select gen_random_uuid()::text, $1, r.user_id, r.name, $2, $3::timestamp,
                    case when $4 then $3::timestamp end, case when $4 then $3::timestamp end
               from unnest($5::text[], $6::text[]) as r(user_id, name)
             on conflict do nothing",
        )
        .bind(&message.id)
        .bind(channel)
        .bind(&message.at)
        .bind(delivered)
        .bind(&users)
        .bind(&names)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// In the portal of each member of staff who holds the conversation.
pub(in crate::messages) async fn record_for_staff(
    conn: &mut PgConnection,
    message: &Kept,
    recipients: &[&Holder],
) -> Result<(), sqlx::Error> {
    if recipients.is_empty() {
        return Ok(());
    }
    let users: Vec<&str> = recipients.iter().map(|m| m.user_id.as_str()).collect();
    let names: Vec<&str> = recipients.iter().map(|m| m.name.as_str()).collect();
    sqlx::query(
        "insert into message_delivery (id, message_id, recipient_user_id, recipient_name, channel,
                sent_at, accepted_at, delivered_at)
         select gen_random_uuid()::text, $1, r.user_id, r.name, 'app', $2::timestamp, $2::timestamp, $2::timestamp
           from unnest($3::text[], $4::text[]) as r(user_id, name)
         on conflict do nothing",
    )
    .bind(&message.id)
    .bind(&message.at)
    .bind(&users)
    .bind(&names)
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that this person opened the conversation: what they were sent there now counts as read.
pub(in crate::messages) async fn mark_read(
    conn: &mut PgConnection,
    conversation: &str,
    user: &str,
) -> Result<(), sqlx::Error> {
    let now: String = sqlx::query_scalar("select (clock_timestamp() at time zone 'utc')::text")
        .fetch_one(&mut *conn)
        .await?;
    sqlx::query(
        "insert into conversation_reader (conversation_id, user_id, read_at) values ($1, $2, $3::timestamp)
         on conflict (conversation_id, user_id) do update set read_at = excluded.read_at",
    )
    .bind(conversation)
    .bind(user)
    .bind(&now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "update message_delivery set read_at = $3::timestamp
          where recipient_user_id = $2 and channel = 'app' and read_at is null
            and message_id in (select id from conversation_message where conversation_id = $1)",
    )
    .bind(conversation)
    .bind(user)
    .bind(&now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Confirms a message that asks to be confirmed. Confirming again changes nothing.
pub(in crate::messages) async fn acknowledge(
    conn: &mut PgConnection,
    user: &str,
    conversation: &str,
    message: &str,
) -> Result<(), AppError> {
    let needs: Option<bool> = sqlx::query_scalar(
        "select needs_acknowledgement from conversation_message where id = $1 and conversation_id = $2",
    )
    .bind(message)
    .bind(conversation)
    .fetch_optional(&mut *conn)
    .await?;
    let gone = || ApiError::not_found("That message was not found.");
    match needs {
        None => return Err(gone().into()),
        Some(false) => {
            return Err(ApiError::conflict(
                "does-not-ask",
                "That message does not ask to be confirmed.",
            )
            .into());
        }
        Some(true) => {}
    }
    let delivery: Option<(String, bool)> = sqlx::query_as(
        "select id, acknowledged_at is not null from message_delivery
          where message_id = $1 and recipient_user_id = $2 and channel = 'app'",
    )
    .bind(message)
    .bind(user)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, confirmed)) = delivery else {
        return Err(gone().into());
    };
    if !confirmed {
        sqlx::query(
            "update message_delivery
                set acknowledged_at = clock_timestamp() at time zone 'utc',
                    read_at = coalesce(read_at, clock_timestamp() at time zone 'utc')
              where id = $1 and acknowledged_at is null",
        )
        .bind(&id)
        .execute(conn)
        .await?;
    }
    Ok(())
}
