//! Who a notice is addressed to: the notices a reader may open, and the people a notice reaches.

use std::collections::HashSet;

use sqlx::{FromRow, PgConnection};

use crate::extract::kinds::Parent;

/// The notices addressed to the institution's own team that are on show (published and not past
/// their end day). `$1` is the institution and `$2` today.
pub(crate) const TO_STAFF: &str = "n.workspace_id = $1 and n.published_at is not null
    and (n.expires_on is null or n.expires_on >= $2::date) and n.audience in ('staff', 'all')";

/// The notices addressed to guardians that a parent may read: for every class, or for a class one of
/// their children is in. `$3` holds the classes of their current children.
pub(crate) const TO_PARENT: &str = "n.workspace_id = $1 and n.published_at is not null
    and (n.expires_on is null or n.expires_on >= $2::date)
    and n.audience in ('guardians', 'all')
    and (n.all_classes or exists (select 1 from notice_class nc where nc.notice_id = n.id and nc.class_id = any($3)))";

/// The classes of a parent's children who are current students, or `None` when none is: a family
/// whose children have all left is addressed by no notice, which a caller tells from "no
/// restriction".
pub(crate) fn classes_of(parent: &Parent) -> Option<Vec<String>> {
    let current: Vec<_> = parent
        .children
        .iter()
        .filter(|c| c.status == "active")
        .collect();
    if current.is_empty() {
        return None;
    }
    let mut ids: Vec<String> = Vec::new();
    for class in current.iter().filter_map(|c| c.class_id.as_ref()) {
        if !ids.contains(class) {
            ids.push(class.clone());
        }
    }
    Some(ids)
}

/// One account a notice reaches.
#[derive(Debug, Clone, FromRow)]
pub(in crate::notices) struct Person {
    pub(in crate::notices) user_id: String,
    pub(in crate::notices) name: String,
}

/// Who a notice is addressed to, as accounts that can open it.
#[derive(Debug, Default)]
pub(in crate::notices) struct Audience {
    pub(in crate::notices) staff: Vec<Person>,
    pub(in crate::notices) families: Vec<Person>,
    /// Guardians addressed who have no verified account in the portal.
    pub(in crate::notices) without_account: usize,
}

#[derive(FromRow)]
struct Addressed {
    email: String,
    id: String,
}

#[derive(FromRow)]
struct Account {
    user_id: String,
    name: String,
    email: String,
}

/// Who a notice is addressed to: the institution's team for a notice to staff, and the parents who
/// hold a verified portal account tied by their address to a current student in its classes for a
/// notice to guardians. Guardians without such an account cannot read the notice, so they are
/// counted but not listed.
pub(in crate::notices) async fn audience_of(
    conn: &mut PgConnection,
    workspace: &str,
    notice: &str,
    audience: &str,
    all_classes: bool,
) -> Result<Audience, sqlx::Error> {
    let to_staff = matches!(audience, "staff" | "all");
    let to_families = matches!(audience, "guardians" | "all");
    let staff: Vec<Person> = if to_staff {
        sqlx::query_as(
            r#"select u.id as user_id, u.name from workspace_member m join "user" u on u.id = m.user_id
                where m.workspace_id = $1 and m.role <> 'guardian'
                order by lower(u.name), u.id"#,
        )
        .bind(workspace)
        .fetch_all(&mut *conn)
        .await?
    } else {
        Vec::new()
    };
    if !to_families {
        return Ok(Audience {
            staff,
            ..Audience::default()
        });
    }
    let addressed: Vec<Addressed> = sqlx::query_as(
        "select lower(trim(g.email)) as email, g.id from guardian g join student s on s.id = g.student_id
          where s.workspace_id = $1 and s.status = 'active'
            and ($2 or s.class_id in (select class_id from notice_class where notice_id = $3))",
    )
    .bind(workspace)
    .bind(all_classes)
    .bind(notice)
    .fetch_all(&mut *conn)
    .await?;
    let mut keys: Vec<&str> = Vec::new();
    for one in addressed.iter().filter(|a| !a.email.is_empty()) {
        if !keys.contains(&one.email.as_str()) {
            keys.push(&one.email);
        }
    }
    let accounts: Vec<Account> = if keys.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            r#"select u.id as user_id, u.name, lower(trim(u.email)) as email
                 from workspace_member m join "user" u on u.id = m.user_id
                where m.workspace_id = $1 and m.role = 'guardian' and u.email_verified
                  and lower(trim(u.email)) = any($2)
                order by lower(u.name), u.id"#,
        )
        .bind(workspace)
        .bind(&keys)
        .fetch_all(&mut *conn)
        .await?
    };
    let reachable: HashSet<&str> = accounts.iter().map(|a| a.email.as_str()).collect();
    let people: HashSet<String> = addressed
        .iter()
        .map(|a| {
            if a.email.is_empty() {
                format!("guardian:{}", a.id)
            } else {
                a.email.clone()
            }
        })
        .collect();
    Ok(Audience {
        staff,
        without_account: people
            .iter()
            .filter(|p| !reachable.contains(p.as_str()))
            .count(),
        families: accounts
            .into_iter()
            .map(|a| Person {
                user_id: a.user_id,
                name: a.name,
            })
            .collect(),
    })
}
