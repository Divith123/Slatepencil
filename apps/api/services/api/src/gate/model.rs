//! What the gate returns for visitors and passes, and the reads their routes share.

use api_contract::ApiError;
use domain_campus::gate::overstayed;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::clock::ISO;
use crate::error::AppError;

/// Someone who came in, and may still be inside.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateVisit {
    /// The visit.
    pub id: String,
    /// Who came.
    pub visitor_name: String,
    /// Their phone, or empty.
    pub visitor_phone: String,
    /// Where they come from, or empty.
    pub organisation: String,
    /// What the visit is for.
    pub purpose: String,
    /// Whom they came to see, or empty.
    pub host_name: String,
    /// The badge they carry, or empty.
    pub badge_no: String,
    /// What identity document the officer saw, or empty.
    pub id_seen: String,
    /// Notes, or empty.
    pub notes: String,
    /// When they came in (ISO 8601, UTC).
    pub arrived_at: String,
    /// When they went out, if they have.
    pub left_at: Option<String>,
    /// Arrived on an appointment with a pass.
    pub with_pass: bool,
    /// Still inside from an earlier day: nobody checked them out.
    pub overstayed: bool,
}

/// A visit as the database holds it.
#[derive(FromRow)]
pub(super) struct VisitRow {
    id: String,
    visitor_name: String,
    visitor_phone: String,
    organisation: String,
    purpose: String,
    host_name: String,
    badge_no: String,
    id_seen: String,
    notes: String,
    arrived_at: String,
    left_at: Option<String>,
    with_pass: bool,
    arrived_day: String,
}

impl VisitRow {
    /// The visit as it is shown on `today`.
    pub(super) fn into_visit(self, today: &str) -> GateVisit {
        GateVisit {
            overstayed: self.left_at.is_none() && overstayed(&self.arrived_day, today),
            id: self.id,
            visitor_name: self.visitor_name,
            visitor_phone: self.visitor_phone,
            organisation: self.organisation,
            purpose: self.purpose,
            host_name: self.host_name,
            badge_no: self.badge_no,
            id_seen: self.id_seen,
            notes: self.notes,
            arrived_at: self.arrived_at,
            left_at: self.left_at,
            with_pass: self.with_pass,
        }
    }
}

/// The visit select; `zone` is the placeholder holding the institution's time zone. `where` and
/// `order by` are appended.
pub(super) fn visit_select(zone: &str) -> String {
    format!(
        "select v.id, v.visitor_name, v.visitor_phone, v.organisation, v.purpose, v.host_name, v.badge_no,
                v.id_seen, v.notes, to_char(v.arrived_at, {ISO}) as arrived_at, to_char(v.left_at, {ISO}) as left_at,
                v.appointment_id is not null as with_pass,
                (v.arrived_at at time zone 'utc' at time zone {zone})::date::text as arrived_day
           from gate_visit v"
    )
}

pub(super) fn visit_missing() -> AppError {
    ApiError::not_found("That visit is not in the gate's record.").into()
}

/// One visit of this institution, as it is shown on `today`.
pub(super) async fn visit(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    zone: &str,
    today: &str,
) -> Result<GateVisit, AppError> {
    let row: Option<VisitRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where v.workspace_id = $2 and v.id = $3",
        visit_select("$1")
    )))
    .bind(zone)
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.ok_or_else(visit_missing)?.into_visit(today))
}

/// A visit planned ahead, and the pass it brings.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GateAppointment {
    /// The appointment.
    pub id: String,
    /// Who is coming.
    pub visitor_name: String,
    /// Their phone, or empty.
    pub visitor_phone: String,
    /// Where they come from, or empty.
    pub organisation: String,
    /// What the visit is for.
    pub purpose: String,
    /// Whom they come to see, or empty.
    pub host_name: String,
    /// The day, `YYYY-MM-DD`.
    pub expected_on: String,
    /// From when, `HH:MM`.
    pub expected_from: Option<String>,
    /// Until when, `HH:MM`.
    pub expected_until: Option<String>,
    /// `expected`, `used` or `cancelled`.
    pub status: String,
    /// The last four letters of the pass, to tell two apart. The pass itself is shown once, when it
    /// is issued.
    pub pass_tail: String,
    /// When the pass was used (ISO 8601, UTC).
    pub used_at: Option<String>,
}

/// The pass of a visit, shown once.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssuedPass {
    /// The visit.
    pub appointment: GateAppointment,
    /// The pass in groups of four, `7KQ2-M9XD-0123`. Only a keyed hash of it is kept.
    pub pass: String,
}

/// The appointment select; `where` and `order by` are appended.
pub(super) fn appointment_select() -> String {
    format!(
        "select a.id, a.visitor_name, a.visitor_phone, a.organisation, a.purpose, a.host_name,
                a.expected_on::text as expected_on, left(a.expected_from::text, 5) as expected_from,
                left(a.expected_until::text, 5) as expected_until, a.status, a.pass_tail,
                to_char(a.used_at, {ISO}) as used_at
           from gate_appointment a"
    )
}

/// One appointment of this institution.
pub(super) async fn appointment(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<GateAppointment, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where a.workspace_id = $1 and a.id = $2",
        appointment_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That visit is not in the gate's record.").into())
}

/// One line of the gate's security log.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GateEvent {
    /// The line.
    pub id: String,
    /// When (ISO 8601, UTC).
    pub at: String,
    /// What kind of line.
    pub kind: String,
    /// What happened, as a sentence.
    pub summary: String,
    /// Who did it.
    pub actor_name: String,
}

/// The figures of the gate today.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateToday {
    /// The day at the institution.
    pub day: String,
    /// Visitors on the premises now.
    pub inside: i64,
    /// Of those, the ones still inside from an earlier day.
    pub overstayed: i64,
    /// Visits expected today that have not come.
    pub expected_today: i64,
    /// Children handed over today who have not come back.
    pub children_out: i64,
    /// Holds waiting for a supervisor.
    pub open_holds: i64,
    /// Barred people who tried to collect a child today.
    pub barred_attempts: i64,
}
