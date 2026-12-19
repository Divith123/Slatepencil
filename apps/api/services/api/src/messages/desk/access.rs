//! Which conversations a member of staff reaches, and who holds each.

use std::collections::HashMap;

use api_contract::ApiError;
use sqlx::{FromRow, PgConnection};

use crate::messages::{
    delivery::sql::{held_by, unassigned},
    model::Participant,
};
use crate::{error::AppError, extract::access::Access};

pub(in crate::messages) const NOT_HELD: &str =
    "Only someone who holds this conversation, or who may read them all, can do that.";

/// Whoever may delete messages sees every conversation; everyone else sees those they hold and
/// those nobody does.
pub(in crate::messages) fn may_read_all(access: &Access) -> bool {
    authz::roles::can(&access.role, "messages.delete")
}

/// A staff member who holds a conversation.
#[derive(Debug, Clone, FromRow)]
pub(in crate::messages) struct Holder {
    conversation_id: String,
    pub(in crate::messages) id: String,
    pub(in crate::messages) user_id: String,
    pub(in crate::messages) name: String,
}

impl Holder {
    pub(in crate::messages) fn participant(&self) -> Participant {
        Participant {
            id: self.id.clone(),
            name: self.name.clone(),
        }
    }
}

/// The conversation as the rules about it need it.
#[derive(Debug, FromRow)]
pub(in crate::messages) struct Found {
    pub(in crate::messages) id: String,
    pub(in crate::messages) student_id: String,
}

pub(in crate::messages) fn missing() -> AppError {
    ApiError::not_found("That conversation was not found.").into()
}

/// A conversation this member of staff may see, or a 404.
pub(in crate::messages) async fn find(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<Found, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.student_id from conversation c
          where c.id = $1 and c.workspace_id = $2 and ($3 or {} or {})",
        held_by("c", "$4"),
        unassigned("c")
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .bind(may_read_all(access))
    .bind(&access.member_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// The staff who hold each conversation, by name.
pub(in crate::messages) async fn holders_of(
    conn: &mut PgConnection,
    workspace: &str,
    ids: &[&str],
) -> Result<HashMap<String, Vec<Holder>>, sqlx::Error> {
    let rows: Vec<Holder> = sqlx::query_as(
        r#"select cs.conversation_id, m.id, u.id as user_id, u.name
             from conversation_staff cs
             join workspace_member m on m.id = cs.member_id
             join "user" u on u.id = m.user_id
            where cs.conversation_id = any($1) and m.workspace_id = $2
            order by lower(u.name), m.id"#,
    )
    .bind(ids)
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    let mut found: HashMap<String, Vec<Holder>> = HashMap::new();
    for one in rows {
        found
            .entry(one.conversation_id.clone())
            .or_default()
            .push(one);
    }
    Ok(found)
}

/// Whether the caller may change a conversation: they hold it, or may read them all.
pub(in crate::messages) fn may_manage(access: &Access, holders: &[Holder]) -> bool {
    may_read_all(access) || holders.iter().any(|h| h.id == access.member_id)
}
