//! Pieces of SQL about a conversation, written against its alias so they read the same in a query
//! that joins and in one that does not. Each takes the number of the parameter it reads.

/// Held by this member of staff (`member` is a parameter such as `$3`).
pub(in crate::messages) fn held_by(alias: &str, member: &str) -> String {
    format!(
        "exists (select 1 from conversation_staff cs where cs.conversation_id = {alias}.id and cs.member_id = {member})"
    )
}

/// Nobody holds it yet.
pub(in crate::messages) fn unassigned(alias: &str) -> String {
    format!(
        "not exists (select 1 from conversation_staff cs where cs.conversation_id = {alias}.id)"
    )
}

/// A message from someone else has come since this account last opened it.
pub(in crate::messages) fn unread_for(alias: &str, user: &str) -> String {
    format!(
        "exists (
            select 1 from conversation_message m
             where m.conversation_id = {alias}.id
               and m.author_user_id <> {user}
               and m.created_at > coalesce(
                   (select r.read_at from conversation_reader r
                     where r.conversation_id = {alias}.id and r.user_id = {user}),
                   'epoch'::timestamp))"
    )
}

/// Any message in it was marked urgent.
pub(in crate::messages) fn has_urgent(alias: &str) -> String {
    format!(
        "exists (select 1 from conversation_message u where u.conversation_id = {alias}.id and u.urgent)"
    )
}
