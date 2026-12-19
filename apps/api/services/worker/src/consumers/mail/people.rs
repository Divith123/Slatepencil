//! Who a message is for, and in whose words it is written.

use std::collections::HashMap;

use domain_institution::vocabulary::terms_of_workspace;
use domain_operations::mail::Words;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, types::Json};

use crate::consumers::mail::mailing::Addressee;
use crate::words::words_of;

/// The institution a message comes from.
pub(in crate::consumers) struct Institution {
    pub name: String,
    pub words: Words,
    pub absence_alerts: bool,
}

/// The institution `workspace`, with its words. `None` when it no longer exists.
pub(in crate::consumers) async fn institution(
    pool: &PgPool,
    workspace: &str,
) -> Result<Option<Institution>, sqlx::Error> {
    let row: Option<(String, String, String, String, Json<Value>, bool)> = sqlx::query_as(
        "select name, type, institution_kind, country_code, registration, absence_alerts
           from workspace where id = $1",
    )
    .bind(workspace)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(
        |(name, kind, institution_kind, country, registration, absence_alerts)| {
            let terms = terms_of_workspace(&kind, &institution_kind, &country, &registration.0);
            Institution {
                name,
                words: words_of(&terms, &kind),
                absence_alerts,
            }
        },
    ))
}

/// A short, one-way name for something personal (an address), so a list of who was served can sit
/// in an event without holding the address. Not a secret: it only tells entries apart.
///
/// ```
/// use worker::consumers::fingerprint;
///
/// assert_eq!(fingerprint("a@b.test"), fingerprint("a@b.test"));
/// assert_ne!(fingerprint("a@b.test"), fingerprint("c@b.test"));
/// assert_eq!(fingerprint("a@b.test").len(), 16);
/// ```
#[must_use]
pub fn fingerprint(text: &str) -> String {
    let digest = hex::encode(Sha256::digest(text.as_bytes()));
    digest.get(..16).unwrap_or_default().to_owned()
}

/// The members of `workspace` among `ids` that have an address, by member id.
pub(in crate::consumers) async fn members(
    pool: &PgPool,
    workspace: &str,
    ids: &[String],
) -> Result<Vec<Addressee>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"select m.id, trim(u.email) from workspace_member m join "user" u on u.id = m.user_id
            where m.workspace_id = $1 and m.id = any($2) and trim(u.email) <> ''
            order by m.id"#,
    )
    .bind(workspace)
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(key, to)| Addressee { key, to })
        .collect())
}

/// The users among `ids` who are members of `workspace` and have an address, by user id.
pub(in crate::consumers) async fn users(
    pool: &PgPool,
    workspace: &str,
    ids: &[String],
) -> Result<HashMap<String, String>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"select u.id, trim(u.email) from "user" u
            where u.id = any($2) and trim(u.email) <> ''
              and exists (select 1 from workspace_member m where m.user_id = u.id and m.workspace_id = $1)"#,
    )
    .bind(workspace)
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}
