//! What the pickups return, and the reads their routes share.

use api_contract::ApiError;
use domain_core::{calendar::Moment, names::full_name};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;
use crate::gate::{
    clock::ISO,
    custody::grants::{GrantRow, holds_now},
};

/// Who may, or may not, collect a child, and when.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PickupPermission {
    /// The permission.
    pub id: String,
    /// The child.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// `allow` or `deny`.
    pub effect: String,
    /// The person it names.
    pub person_name: String,
    /// The guardian record the person was picked from, if they were.
    pub guardian_id: Option<String>,
    /// How they are related to the child.
    pub relation: String,
    /// Their phone.
    pub phone: String,
    /// A hint at the identity document to expect.
    pub id_hint: String,
    /// Why, for a bar; a note otherwise.
    pub note: String,
    /// First day it holds, `YYYY-MM-DD`.
    pub valid_from: Option<String>,
    /// Last day it holds.
    pub valid_until: Option<String>,
    /// The weekdays it holds on (a mask: bit 0 is Sunday); none means every day.
    pub weekdays: Option<i32>,
    /// From this time of day, `HH:MM`.
    pub from_time: Option<String>,
    /// Until this time of day, `HH:MM`.
    pub until_time: Option<String>,
    /// When it was withdrawn (ISO 8601, UTC).
    pub revoked_at: Option<String>,
    /// Holds now, at the institution.
    pub holds_now: bool,
    /// Why it was withdrawn.
    pub revoked_note: String,
    /// When it was made (ISO 8601, UTC).
    pub created_at: String,
}

#[derive(FromRow)]
pub(in crate::gate) struct PermissionRow {
    #[sqlx(flatten)]
    grant: GrantRow,
    first_name: String,
    last_name: Option<String>,
    admission_number: Option<String>,
    class_name: Option<String>,
    note: String,
    revoked_at: Option<String>,
    revoked_note: String,
    created_at: String,
}

impl PermissionRow {
    pub(in crate::gate) fn into_permission(self, now: &Moment) -> PickupPermission {
        let holds = holds_now(&self.grant.grant(), now);
        let g = self.grant;
        PickupPermission {
            id: g.id,
            student_id: g.student_id,
            student_name: full_name(&self.first_name, self.last_name.as_deref()),
            admission_number: self.admission_number.unwrap_or_default(),
            class_name: self.class_name.unwrap_or_default(),
            effect: g.effect,
            person_name: g.person_name,
            guardian_id: g.guardian_id,
            relation: g.relation,
            phone: g.phone,
            id_hint: g.id_hint,
            note: self.note,
            valid_from: g.valid_from,
            valid_until: g.valid_until,
            weekdays: g.weekdays,
            from_time: g.from_time,
            until_time: g.until_time,
            revoked_at: self.revoked_at,
            holds_now: holds,
            revoked_note: self.revoked_note,
            created_at: self.created_at,
        }
    }
}

/// The permission select, with the child and their class; `where` and `order by` are appended.
pub(in crate::gate) fn permission_select() -> String {
    format!(
        "select p.id, p.student_id, p.guardian_id, p.effect, p.person_name, p.relation, p.phone, p.id_hint,
                p.valid_from::text as valid_from, p.valid_until::text as valid_until, p.weekdays,
                left(p.from_time::text, 5) as from_time, left(p.until_time::text, 5) as until_time,
                p.revoked_at is not null as revoked, p.note, to_char(p.revoked_at, {ISO}) as revoked_at,
                p.revoked_note, to_char(p.created_at, {ISO}) as created_at,
                s.first_name, s.last_name, s.admission_number, c.name as class_name
           from gate_pickup_permission p
           join student s on s.id = p.student_id
           left join school_class c on c.id = s.class_id"
    )
}

pub(in crate::gate) fn permission_missing() -> AppError {
    ApiError::not_found("That permission is not in the record.").into()
}

/// One permission of this institution, as it stands at `now`.
pub(in crate::gate) async fn permission(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    now: &Moment,
) -> Result<PickupPermission, AppError> {
    let row: Option<PermissionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where p.workspace_id = $1 and p.id = $2",
        permission_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.ok_or_else(permission_missing)?.into_permission(now))
}

/// A guardian on a child's record.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct PickupGuardian {
    /// The guardian record.
    pub id: String,
    /// Their name.
    pub name: String,
    /// How they are related to the child.
    pub relation: String,
    /// Their phone.
    pub phone: String,
}

/// A child as the permissions screen finds them, with the guardians a permission can be given to.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PickupChild {
    /// The child.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their admission number, or empty.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// The guardians on their record, the primary one first.
    pub guardians: Vec<PickupGuardian>,
}
