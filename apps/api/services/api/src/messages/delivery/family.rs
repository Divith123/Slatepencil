//! Who a message to a child's family reaches.

use std::collections::HashSet;

use sqlx::{FromRow, PgConnection};

/// An adult who can read a message in the portal.
#[derive(Debug, Clone, FromRow)]
pub(in crate::messages) struct FamilyMember {
    pub(in crate::messages) user_id: String,
    pub(in crate::messages) name: String,
    email: String,
}

/// Who a message to a child's family reaches.
#[derive(Debug, Default)]
pub(in crate::messages) struct Family {
    /// The adults who can read a message in the portal.
    pub(in crate::messages) members: Vec<FamilyMember>,
    /// Guardians with no account in the portal, who therefore cannot read it.
    pub(in crate::messages) unreachable: i32,
}

#[derive(FromRow)]
struct Guardian {
    id: String,
    email: String,
}

/// The form an address is compared in (`emailKey`).
fn email_key(email: &str) -> String {
    email.trim().to_lowercase()
}

/// Who a message to a child's family reaches. A guardian is tied to a portal account by the address
/// the institution holds for them, as everywhere else in the portal, and only a verified account
/// counts. One address is one adult, however many of their children are on the register.
pub(in crate::messages) async fn family_of(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
) -> Result<Family, sqlx::Error> {
    let guardians: Vec<Guardian> = sqlx::query_as(
        "select g.id, g.email from guardian g join student s on s.id = g.student_id
          where g.student_id = $1 and s.workspace_id = $2",
    )
    .bind(student)
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let mut addresses: Vec<String> = Vec::new();
    for key in guardians.iter().map(|g| email_key(&g.email)) {
        if !key.is_empty() && !addresses.contains(&key) {
            addresses.push(key);
        }
    }
    let members: Vec<FamilyMember> = if addresses.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            r#"select u.id as user_id, u.name, u.email from workspace_member m join "user" u on u.id = m.user_id
                where m.workspace_id = $1 and m.role = 'guardian' and u.email_verified
                  and lower(trim(u.email)) = any($2)
                order by u.id"#,
        )
        .bind(workspace)
        .bind(&addresses)
        .fetch_all(conn)
        .await?
    };
    let reachable: HashSet<String> = members.iter().map(|m| email_key(&m.email)).collect();
    let people: HashSet<String> = guardians
        .iter()
        .map(|g| {
            let key = email_key(&g.email);
            if key.is_empty() {
                format!("guardian:{}", g.id)
            } else {
                key
            }
        })
        .collect();
    let unreachable = people.iter().filter(|p| !reachable.contains(*p)).count();
    Ok(Family {
        members,
        unreachable: i32::try_from(unreachable).unwrap_or(i32::MAX),
    })
}
