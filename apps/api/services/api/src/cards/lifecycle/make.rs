//! Making a card: its number, the card itself and the zones it opens.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::cards::model::Holder;
use crate::extract::access::Access;

/// A zone given to a new card, and the window it is given for.
#[derive(Debug, Clone, Default)]
pub(in crate::cards) struct Given {
    pub(in crate::cards) zone_id: String,
    pub(in crate::cards) valid_from: Option<String>,
    pub(in crate::cards) valid_until: Option<String>,
    pub(in crate::cards) weekdays: Option<i32>,
    pub(in crate::cards) from_time: Option<String>,
    pub(in crate::cards) until_time: Option<String>,
}

/// What a new card copies of its template, or of the card it replaces.
pub(in crate::cards) struct Look<'a> {
    pub(in crate::cards) template_id: Option<&'a str>,
    pub(in crate::cards) template_name: &'a str,
    pub(in crate::cards) accent: &'a str,
    pub(in crate::cards) footer: &'a str,
}

/// The next card number of an institution, with none skipped when an issue is rolled back.
async fn next_number(conn: &mut PgConnection, workspace: &str) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar(
        "insert into card_counter (workspace_id, last) values ($1, 1)
         on conflict (workspace_id) do update set last = card_counter.last + 1
         returning last",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await
}

/// Makes the card and opens the zones it is given. The unique index on a holder's card in force
/// speaks here: a holder has one.
pub(in crate::cards) async fn insert_card(
    conn: &mut PgConnection,
    access: &Access,
    holder: &Holder,
    look: &Look<'_>,
    validity: (&str, &str),
    zones: &[Given],
    replaces: Option<&str>,
) -> Result<(String, i32), sqlx::Error> {
    let number = next_number(conn, &access.workspace_id).await?;
    let id = Uuid::new_v4().to_string();
    let (student, staff) = if holder.kind == "student" {
        (Some(holder.id.as_str()), None)
    } else {
        (None, Some(holder.id.as_str()))
    };
    sqlx::query(
        "insert into card_credential (id, workspace_id, number, holder_kind, student_id, staff_id, holder_name,
                                      holder_number, holder_group, template_id, template_name, accent, footer,
                                      valid_from, valid_until, issued_at, replaces_id, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14::date, $15::date,
                 now() at time zone 'utc', $16, $17, $18)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(number)
    .bind(&holder.kind)
    .bind(student)
    .bind(staff)
    .bind(&holder.name)
    .bind(&holder.number)
    .bind(&holder.group)
    .bind(look.template_id)
    .bind(look.template_name)
    .bind(look.accent)
    .bind(look.footer)
    .bind(validity.0)
    .bind(validity.1)
    .bind(replaces)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    for zone in zones {
        sqlx::query(
            "insert into card_access (id, credential_id, zone_id, valid_from, valid_until, weekdays, from_time, until_time)
             values ($1, $2, $3, $4::date, $5::date, $6, $7::time, $8::time)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&id)
        .bind(&zone.zone_id)
        .bind(zone.valid_from.as_deref())
        .bind(zone.valid_until.as_deref())
        .bind(zone.weekdays)
        .bind(zone.from_time.as_deref())
        .bind(zone.until_time.as_deref())
        .execute(&mut *conn)
        .await?;
    }
    Ok((id, number))
}
