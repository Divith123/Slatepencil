//! Finding the invitation a link names, for the two public routes that follow a link.
//!
//! The link's token is the only authority those routes have. Only its SHA-256 is stored, and
//! row-level security shows a request exactly the row that hash names (`rls/parts/people/workspace.sql`),
//! so a request that has no valid token sees no invitation at all.

use domain_operations::integrations::api_keys::hash_key;
use sqlx::{FromRow, PgConnection};

/// The shortest and longest link, in the UTF-16 units the legacy counted.
const TOKEN_LENGTH: std::ops::RangeInclusive<usize> = 20..=200;

/// An open invitation.
#[derive(FromRow)]
pub(in crate::workspace) struct Found {
    pub id: String,
    pub workspace_id: String,
    pub email: String,
    pub role: String,
    pub invited_by: Option<String>,
    pub expired: bool,
}

/// The hash a link is stored under, or `None` for text that cannot be a link.
pub(in crate::workspace) fn hash_of(token: &str) -> Option<String> {
    TOKEN_LENGTH
        .contains(&token.encode_utf16().count())
        .then(|| hash_key(token))
}

/// Lets the hash through row-level security for the rest of the transaction.
pub(in crate::workspace) async fn allow(
    conn: &mut PgConnection,
    hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("select set_config('app.invitation_token_hash', $1, true)")
        .bind(hash)
        .execute(conn)
        .await?;
    Ok(())
}

/// The invitation a hash names, as it stands now.
pub(in crate::workspace) async fn read(
    conn: &mut PgConnection,
    hash: &str,
) -> Result<Option<Found>, sqlx::Error> {
    sqlx::query_as(
        "select id, workspace_id, email, role, invited_by,
                expires_at <= (now() at time zone 'utc') as expired
           from workspace_invitation where token_hash = $1",
    )
    .bind(hash)
    .fetch_optional(conn)
    .await
}

/// Holds the invitation against anyone else using it, taking it back or sending it again, then
/// reads it as it stands once the hold is won. `None` when it is gone, or when a new link has
/// replaced this one.
pub(in crate::workspace) async fn hold(
    conn: &mut PgConnection,
    id: &str,
    hash: &str,
) -> Result<Option<Found>, sqlx::Error> {
    let held = sqlx::query(
        "select 1 from workspace_invitation where id = $1 and token_hash = $2 for update",
    )
    .bind(id)
    .bind(hash)
    .fetch_optional(&mut *conn)
    .await?;
    if held.is_none() {
        return Ok(None);
    }
    read(conn, hash).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_text_of_a_links_length_is_hashed() {
        assert!(hash_of(&"a".repeat(19)).is_none());
        assert_eq!(hash_of(&"a".repeat(20)).map(|h| h.len()), Some(64));
        assert!(hash_of(&"a".repeat(200)).is_some());
        assert!(hash_of(&"a".repeat(201)).is_none());
        // 101 emoji are 202 UTF-16 units, as the legacy counted them.
        assert!(hash_of(&"😀".repeat(101)).is_none());
        assert!(hash_of(&"😀".repeat(100)).is_some());
    }
}
