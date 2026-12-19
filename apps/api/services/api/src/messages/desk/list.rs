//! Reading conversations as staff: the list and one conversation with its delivery log.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::text::{cut_utf16, is_js_space};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use crate::messages::{
    delivery::sql::{held_by, unassigned, unread_for},
    desk::access::{self, may_manage, may_read_all},
    input,
    model::{
        ConversationCounts, ConversationDetail, ConversationEnvelope, ConversationItem,
        ConversationList, ConversationRow, DeliveryRow, MessageRow, conversation_columns,
        delivery_columns, message_columns, message_of,
    },
    policy::MessagesView,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Page, PageBounds, Params, like_pattern, record_id},
    state::AppState,
};

const FROM: &str = "from conversation c join student s on s.id = c.student_id
    left join school_class k on k.id = s.class_id";

/// The conversation as a member of staff reads it, with its messages and every delivery.
pub(in crate::messages) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<ConversationDetail, AppError> {
    access::find(conn, access, id).await?;
    let row: ConversationRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} {FROM} where c.id = $1 and c.workspace_id = $2",
        conversation_columns("$3")
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .bind(&access.user.id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(access::missing)?;
    let mut holders = access::holders_of(conn, &access.workspace_id, &[id]).await?;
    let holders = holders.remove(id).unwrap_or_default();
    let messages: Vec<MessageRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from conversation_message m where m.conversation_id = $1 order by m.created_at, m.id",
        message_columns()
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<&str> = messages.iter().map(|m| m.id.as_str()).collect();
    let mut deliveries: Vec<DeliveryRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from message_delivery d where d.message_id = any($1)
          order by d.recipient_name, d.channel",
        delivery_columns()
    )))
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let messages = messages
        .into_iter()
        .map(|message| {
            let (own, rest): (Vec<_>, Vec<_>) = deliveries
                .drain(..)
                .partition(|d| d.message_id() == message.id);
            deliveries = rest;
            message_of(message, own, None)
        })
        .collect();
    Ok(ConversationDetail {
        can_manage: may_manage(access, &holders),
        conversation: row.into_item(holders.iter().map(access::Holder::participant).collect()),
        messages,
    })
}

/// The part of every list query that keeps to the conversations this member of staff may see
/// (`$1` institution, `$2` reads all, `$3` member), and the whole filter (`$4` account, `$5` scope,
/// `$6` status, `$7` unread only, `$8` search pattern).
fn filters() -> (String, String) {
    let visible = format!(
        "c.workspace_id = $1 and ($2 or {} or {})",
        held_by("c", "$3"),
        unassigned("c")
    );
    let filter = format!(
        "{visible}
         and ($5::text is distinct from 'mine' or {})
         and ($5::text is distinct from 'unassigned' or {})
         and ($6::text is null or c.status = $6)
         and (not $7 or {})
         and ($8::text is null or c.subject ilike $8 or s.first_name ilike $8 or s.last_name ilike $8)",
        held_by("c", "$3"),
        unassigned("c"),
        unread_for("c", "$4")
    );
    (visible, filter)
}

/// How many conversations stand where, among those the caller may see.
async fn counts_of(
    conn: &mut PgConnection,
    access: &Access,
    visible: &str,
) -> Result<ConversationCounts, AppError> {
    let (unread, unassigned_open, open, mine): (i64, i64, i64, i64) =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select count(*) filter (where {}), count(*) filter (where {} and c.status = 'open'),
                    count(*) filter (where c.status = 'open'),
                    count(*) filter (where {} and c.status = 'open')
               from conversation c where {visible}",
            unread_for("c", "$4"),
            unassigned("c"),
            held_by("c", "$3")
        )))
        .bind(&access.workspace_id)
        .bind(may_read_all(access))
        .bind(&access.member_id)
        .bind(&access.user.id)
        .fetch_one(conn)
        .await?;
    Ok(ConversationCounts {
        unread,
        unassigned: unassigned_open,
        open,
        mine,
    })
}

/// Conversations with families, the newest first. Anyone who may view messages sees the ones
/// nobody holds yet and those they hold; whoever may delete messages sees every one.
#[utoipa::path(
    get,
    path = "/v1/messages",
    tag = "messages",
    params(
        ("scope" = Option<String>, Query, description = "mine, unassigned or all"),
        ("status" = Option<String>, Query, description = "open or closed"),
        ("unread" = Option<String>, Query, description = "1 for conversations with something unread"),
        ("q" = Option<String>, Query, description = "Part of a topic or the child's name (at most 80 characters)"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = ConversationList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn list(
    State(state): State<AppState>,
    access: Permitted<MessagesView>,
    params: Params,
) -> Result<Json<ConversationList>, AppError> {
    let query = input::query(&params)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let words = cut_utf16(
        query
            .text("q")
            .unwrap_or_default()
            .trim_matches(is_js_space),
        80,
    );
    let pattern = (!words.is_empty()).then(|| like_pattern(&words));
    let (visible, filter) = filters();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<ConversationRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} {FROM} where {filter} order by c.last_message_at desc, c.id limit $9 offset $10",
        conversation_columns("$4")
    )))
    .bind(&access.workspace_id)
    .bind(may_read_all(&access))
    .bind(&access.member_id)
    .bind(&access.user.id)
    .bind(query.text("scope"))
    .bind(query.text("status"))
    .bind(query.text("unread").is_some())
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from conversation c join student s on s.id = c.student_id where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(may_read_all(&access))
    .bind(&access.member_id)
    .bind(&access.user.id)
    .bind(query.text("scope"))
    .bind(query.text("status"))
    .bind(query.text("unread").is_some())
    .bind(&pattern)
    .fetch_one(&mut *conn)
    .await?;
    let counts = counts_of(conn, &access, &visible).await?;
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut holders = access::holders_of(conn, &access.workspace_id, &ids).await?;
    let conversations: Vec<ConversationItem> = rows
        .into_iter()
        .map(|row| {
            let held = holders.remove(&row.id).unwrap_or_default();
            row.into_item(held.iter().map(access::Holder::participant).collect())
        })
        .collect();
    Ok(Json(ConversationList {
        conversations,
        total,
        counts,
    }))
}

/// One conversation with its messages and the delivery log.
#[utoipa::path(
    get,
    path = "/v1/messages/{id}",
    tag = "messages",
    params(("id" = String, Path, description = "The conversation")),
    responses(
        (status = 200, body = ConversationEnvelope),
        (status = 404, description = "Not this institution's, or held by others", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::messages) async fn get(
    State(state): State<AppState>,
    access: Permitted<MessagesView>,
    Path(id): Path<String>,
) -> Result<Json<ConversationEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conversation = detail(tx.conn(), &access, &id).await?;
    Ok(Json(ConversationEnvelope { conversation }))
}
