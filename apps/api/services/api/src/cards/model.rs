//! What the cards return, and the reads their routes share.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_campus::cards::{card_label, card_state};
use domain_core::names::compare_names;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A zone a card opens, and when.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardAccessWindow {
    /// The zone.
    pub zone_id: String,
    /// Its name.
    pub zone_name: String,
    /// First day the card opens it.
    pub valid_from: Option<String>,
    /// Last day.
    pub valid_until: Option<String>,
    /// The weekdays (a mask; none means every day).
    pub weekdays: Option<i32>,
    /// From this time of day, `HH:MM`.
    pub from_time: Option<String>,
    /// Until this time of day, `HH:MM`.
    pub until_time: Option<String>,
}

/// An ID card.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardCredential {
    /// The card.
    pub id: String,
    /// Its number in the institution.
    pub number: i32,
    /// The number as printed: `ID-000042`.
    pub label: String,
    /// `student` or `staff`.
    pub holder_kind: String,
    /// The student or member of staff, or none once they have been deleted.
    pub holder_id: Option<String>,
    /// Their name when the card was made.
    pub holder_name: String,
    /// Their admission number or employee ID.
    pub holder_number: String,
    /// Their class or designation.
    pub holder_group: String,
    /// The template it was made from.
    pub template_name: String,
    /// Its colour.
    pub accent: String,
    /// `upcoming`, `active`, `expired` or `revoked`.
    pub state: &'static str,
    /// First day it is good.
    pub valid_from: String,
    /// Last day it is good.
    pub valid_until: String,
    /// When it was issued.
    pub issued_at: String,
    /// Who issued it.
    pub issued_by_name: String,
    /// When it was withdrawn.
    pub revoked_at: Option<String>,
    /// Why.
    pub revoked_reason: Option<String>,
    /// The note that came with it.
    pub revoked_note: String,
    /// Who withdrew it.
    pub revoked_by_name: String,
    /// The card this one replaced, if it replaced one.
    pub replaces_label: Option<String>,
    /// The zones it opens.
    pub access: Vec<CardAccessWindow>,
}

/// A template: what a card looks like and how long it is good for.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CardTemplate {
    /// The template.
    pub id: String,
    /// Its name.
    pub name: String,
    /// `student` or `staff`.
    pub holder: String,
    /// Months a card made from it is good for.
    pub valid_months: i32,
    /// The line at the foot of the card.
    pub footer: String,
    /// Its colour.
    pub accent: String,
    /// Whether it is no longer used.
    pub retired: bool,
}

pub(super) const TEMPLATE_COLUMNS: &str =
    "id, name, holder, valid_months, footer, accent, (retired_at is not null) as retired";

/// A door a card can open.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CardZone {
    /// The zone.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Whose cards are given it: `none`, `students`, `staff` or `everyone`.
    pub default_for: String,
    /// False while it is closed to cards; every scan there is turned away.
    pub open: bool,
    /// Whether it is no longer used.
    pub retired: bool,
}

pub(super) const ZONE_COLUMNS: &str =
    "id, name, default_for, open, (retired_at is not null) as retired";

#[derive(FromRow)]
pub(super) struct CredentialRow {
    id: String,
    number: i32,
    holder_kind: String,
    student_id: Option<String>,
    staff_id: Option<String>,
    holder_name: String,
    holder_number: String,
    holder_group: String,
    template_name: String,
    accent: String,
    status: String,
    valid_from: String,
    valid_until: String,
    issued_at: String,
    actor_name: String,
    revoked_at: Option<String>,
    revoked_reason: Option<String>,
    revoked_note: String,
    revoked_by_name: String,
    replaces_number: Option<i32>,
}

/// The card columns every card read selects; `where`, `order by` and paging are appended.
pub(super) const CREDENTIAL_SELECT: &str = r#"select c.id, c.number, c.holder_kind, c.student_id, c.staff_id, c.holder_name,
        c.holder_number, c.holder_group, c.template_name, c.accent, c.status, c.valid_from::text as valid_from,
        c.valid_until::text as valid_until, to_char(c.issued_at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') as issued_at,
        c.actor_name, to_char(c.revoked_at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') as revoked_at, c.revoked_reason,
        c.revoked_note, c.revoked_by_name, r.number as replaces_number
   from card_credential c
   left join card_credential r on r.id = c.replaces_id and r.workspace_id = c.workspace_id"#;

#[derive(FromRow)]
struct AccessRow {
    credential_id: String,
    zone_id: String,
    zone_name: String,
    valid_from: Option<String>,
    valid_until: Option<String>,
    weekdays: Option<i32>,
    from_time: Option<String>,
    until_time: Option<String>,
}

/// The zones each card opens, with the zone's name, for a handful of cards at once.
async fn access_of(
    conn: &mut PgConnection,
    credentials: &[&str],
) -> Result<HashMap<String, Vec<CardAccessWindow>>, sqlx::Error> {
    let rows: Vec<AccessRow> = sqlx::query_as(
        "select a.credential_id, a.zone_id, z.name as zone_name, a.valid_from::text as valid_from,
                a.valid_until::text as valid_until, a.weekdays, to_char(a.from_time, 'HH24:MI') as from_time,
                to_char(a.until_time, 'HH24:MI') as until_time
           from card_access a join card_zone z on z.id = a.zone_id
          where a.credential_id = any($1)",
    )
    .bind(credentials)
    .fetch_all(conn)
    .await?;
    let mut found: HashMap<String, Vec<CardAccessWindow>> = HashMap::new();
    for row in rows {
        found
            .entry(row.credential_id)
            .or_default()
            .push(CardAccessWindow {
                zone_id: row.zone_id,
                zone_name: row.zone_name,
                valid_from: row.valid_from,
                valid_until: row.valid_until,
                weekdays: row.weekdays,
                from_time: row.from_time,
                until_time: row.until_time,
            });
    }
    for list in found.values_mut() {
        list.sort_by(|a, b| {
            compare_names(&a.zone_name, &b.zone_name).then_with(|| a.zone_id.cmp(&b.zone_id))
        });
    }
    Ok(found)
}

/// Cards as the screens show them. `today` is the institution's day, so a card's state is right.
pub(super) async fn credentials(
    conn: &mut PgConnection,
    rows: Vec<CredentialRow>,
    today: &str,
) -> Result<Vec<CardCredential>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut access = access_of(conn, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| CardCredential {
            label: card_label(i64::from(row.number)),
            holder_id: row.student_id.or(row.staff_id),
            state: card_state(&row.status, &row.valid_from, &row.valid_until, today),
            replaces_label: row.replaces_number.map(|n| card_label(i64::from(n))),
            access: access.remove(&row.id).unwrap_or_default(),
            id: row.id,
            number: row.number,
            holder_kind: row.holder_kind,
            holder_name: row.holder_name,
            holder_number: row.holder_number,
            holder_group: row.holder_group,
            template_name: row.template_name,
            accent: row.accent,
            valid_from: row.valid_from,
            valid_until: row.valid_until,
            issued_at: row.issued_at,
            issued_by_name: row.actor_name,
            revoked_at: row.revoked_at,
            revoked_reason: row.revoked_reason,
            revoked_note: row.revoked_note,
            revoked_by_name: row.revoked_by_name,
        })
        .collect())
}

pub(super) fn no_card() -> AppError {
    ApiError::not_found("That card does not exist.").into()
}

/// One card of this institution, as the screens show it on `today`.
pub(super) async fn credential(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    today: &str,
) -> Result<CardCredential, AppError> {
    let rows: Vec<CredentialRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{CREDENTIAL_SELECT} where c.workspace_id = $1 and c.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    credentials(conn, rows, today)
        .await?
        .pop()
        .ok_or_else(no_card)
}

/// Who a card is for, as the card will copy it.
#[derive(Debug, Clone)]
pub(super) struct Holder {
    pub(super) kind: String,
    pub(super) id: String,
    pub(super) name: String,
    pub(super) number: String,
    pub(super) group: String,
}

fn join_name(first: &str, last: &str) -> String {
    [first, last]
        .iter()
        .map(|part| part.trim_matches(domain_core::text::is_js_space))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(FromRow)]
struct StudentHolder {
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    status: String,
}

#[derive(FromRow)]
struct StaffHolder {
    first_name: String,
    last_name: String,
    employee_id: Option<String>,
    designation: String,
    department: String,
    status: String,
}

/// A student on the register, or a member of staff who has not left, with what a card copies of
/// them. Someone who is gone, or in another institution, is not found, so no card is made for them.
pub(super) async fn find_holder(
    conn: &mut PgConnection,
    workspace: &str,
    kind: &str,
    id: &str,
) -> Result<Holder, AppError> {
    let not_found =
        || -> AppError { ApiError::not_found("That person is not on the register.").into() };
    if kind == "student" {
        let row: Option<StudentHolder> = sqlx::query_as(
            "select s.first_name, s.last_name, s.admission_number, c.name as class_name, s.status
               from student s left join school_class c on c.id = s.class_id
              where s.workspace_id = $1 and s.id = $2",
        )
        .bind(workspace)
        .bind(id)
        .fetch_optional(conn)
        .await?;
        let Some(row) = row.filter(|r| r.status == "active") else {
            return Err(not_found());
        };
        return Ok(Holder {
            kind: kind.to_owned(),
            id: id.to_owned(),
            name: join_name(&row.first_name, &row.last_name),
            number: row.admission_number.unwrap_or_default(),
            group: row.class_name.unwrap_or_default(),
        });
    }
    let row: Option<StaffHolder> = sqlx::query_as(
        "select first_name, last_name, employee_id, designation, department, status
           from staff_member where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    let Some(row) = row.filter(|r| r.status != "left") else {
        return Err(not_found());
    };
    Ok(Holder {
        kind: kind.to_owned(),
        id: id.to_owned(),
        name: join_name(&row.first_name, &row.last_name),
        number: row.employee_id.unwrap_or_default(),
        group: if row.designation.is_empty() {
            row.department
        } else {
            row.designation
        },
    })
}
