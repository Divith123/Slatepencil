//! The permissions of a child as the release rule reads them.

use std::collections::HashMap;

use domain_campus::gate::{PickupEffect, PickupGrant, authorised_now, bars_now};
use domain_core::calendar::{Moment, TimeWindow};
use sqlx::{FromRow, PgConnection};

/// A stored permission.
#[derive(Debug, Clone, FromRow)]
pub(in crate::gate) struct GrantRow {
    pub(in crate::gate) id: String,
    pub(in crate::gate) student_id: String,
    pub(in crate::gate) guardian_id: Option<String>,
    pub(in crate::gate) effect: String,
    pub(in crate::gate) person_name: String,
    pub(in crate::gate) relation: String,
    pub(in crate::gate) phone: String,
    pub(in crate::gate) id_hint: String,
    pub(in crate::gate) valid_from: Option<String>,
    pub(in crate::gate) valid_until: Option<String>,
    pub(in crate::gate) weekdays: Option<i32>,
    pub(in crate::gate) from_time: Option<String>,
    pub(in crate::gate) until_time: Option<String>,
    pub(in crate::gate) revoked: bool,
}

impl GrantRow {
    /// The permission as the release rule reads it. A stored effect that is neither word (the
    /// database refuses one) is read as a bar, the safe way.
    pub(in crate::gate) fn grant(&self) -> PickupGrant {
        PickupGrant {
            id: self.id.clone(),
            effect: PickupEffect::parse(&self.effect).unwrap_or(PickupEffect::Deny),
            person_name: self.person_name.clone(),
            guardian_id: self.guardian_id.clone(),
            revoked: self.revoked,
            window: TimeWindow {
                valid_from: self.valid_from.clone(),
                valid_until: self.valid_until.clone(),
                weekdays: self.weekdays.map(i64::from),
                from_time: self.from_time.clone(),
                until_time: self.until_time.clone(),
            },
        }
    }
}

/// Every permission, withdrawn ones included, of each of these children. The rule needs the
/// withdrawn ones too: it is what lets it tell "never authorised" from "authorised, then
/// withdrawn".
pub(in crate::gate) async fn permissions_of(
    conn: &mut PgConnection,
    workspace: &str,
    students: &[String],
) -> Result<HashMap<String, Vec<GrantRow>>, sqlx::Error> {
    let mut found: HashMap<String, Vec<GrantRow>> = HashMap::new();
    if students.is_empty() {
        return Ok(found);
    }
    let rows: Vec<GrantRow> = sqlx::query_as(
        "select p.id, p.student_id, p.guardian_id, p.effect, p.person_name, p.relation, p.phone, p.id_hint,
                p.valid_from::text as valid_from, p.valid_until::text as valid_until, p.weekdays,
                left(p.from_time::text, 5) as from_time, left(p.until_time::text, 5) as until_time,
                p.revoked_at is not null as revoked
           from gate_pickup_permission p
          where p.workspace_id = $1 and p.student_id = any($2)
          order by p.created_at, p.id",
    )
    .bind(workspace)
    .bind(students)
    .fetch_all(conn)
    .await?;
    for row in rows {
        found.entry(row.student_id.clone()).or_default().push(row);
    }
    Ok(found)
}

/// Whether a stored permission holds at this moment (not withdrawn, and inside its window).
pub(in crate::gate) fn holds_now(grant: &PickupGrant, now: &Moment) -> bool {
    let only = std::slice::from_ref(grant);
    !authorised_now(only, now).is_empty()
        || (grant.effect == PickupEffect::Deny && !bars_now(only, now).is_empty())
}
