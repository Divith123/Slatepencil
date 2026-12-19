//! The people of an institution, and what the members screens read about them.

use authz::roles::{PORTAL_ROLE, find_role};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;
use api_contract::ApiError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A member of the team.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TeamMember {
    /// The membership (not the account).
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their address.
    pub email: String,
    /// Their picture, if they have one.
    pub image: Option<String>,
    /// The role id.
    pub role: String,
    /// What the role is called, so a list can show it to someone who cannot see the roles.
    pub role_label: String,
    /// When they joined.
    pub joined_at: String,
    /// Whether this is the person asking.
    pub is_current_user: bool,
}

#[derive(FromRow)]
pub(super) struct MemberRow {
    id: String,
    user_id: String,
    role: String,
    joined_at: String,
    name: String,
    email: String,
    image: Option<String>,
}

impl MemberRow {
    pub(super) fn into_member(self, me: &str) -> TeamMember {
        TeamMember {
            role_label: find_role(&self.role)
                .map_or_else(|| self.role.clone(), |r| r.label.to_owned()),
            is_current_user: self.user_id == me,
            id: self.id,
            name: self.name,
            email: self.email,
            image: self.image,
            role: self.role,
            joined_at: self.joined_at,
        }
    }
}

fn select() -> String {
    format!(
        "select m.id, m.user_id, m.role, to_char(m.created_at, {ISO}) as joined_at, u.name, u.email, u.image
           from workspace_member m join \"user\" u on u.id = m.user_id
          where m.workspace_id = $1 and m.role <> $2"
    )
}

/// Everyone on the team, parents left out (they are looked after from the student's record), in the
/// order they joined.
pub(super) async fn team(
    conn: &mut PgConnection,
    workspace: &str,
    me: &str,
) -> Result<Vec<TeamMember>, sqlx::Error> {
    let rows: Vec<MemberRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} order by m.created_at asc",
        select()
    )))
    .bind(workspace)
    .bind(PORTAL_ROLE)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(|row| row.into_member(me)).collect())
}

pub(super) fn member_missing() -> AppError {
    ApiError::not_found("That member was not found.").into()
}

/// One member of the team; a parent is not one.
pub(super) async fn member(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    me: &str,
) -> Result<TeamMember, AppError> {
    let row: Option<MemberRow> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!("{} and m.id = $3", select())))
            .bind(workspace)
            .bind(PORTAL_ROLE)
            .bind(id)
            .fetch_optional(conn)
            .await?;
    row.map(|row| row.into_member(me))
        .ok_or_else(member_missing)
}

/// The name an account goes by, for an entry that is about them or made by them.
pub(super) async fn name_of(conn: &mut PgConnection, user_id: &str) -> Result<String, sqlx::Error> {
    let found: Option<String> = sqlx::query_scalar(r#"select name from "user" where id = $1"#)
        .bind(user_id)
        .fetch_optional(conn)
        .await?;
    Ok(found.unwrap_or_else(|| "A member".to_owned()))
}
