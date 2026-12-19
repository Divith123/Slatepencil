//! What the gate returns for a handover, and the reads its routes share.

use api_contract::ApiError;
use domain_campus::gate::{HoldReason, hold_message};
use domain_core::names::full_name;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;
use crate::gate::clock::ISO;

/// A child handed over, held for a supervisor or turned away.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateRelease {
    /// The release.
    pub id: String,
    /// The child.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// Their class, or empty.
    pub class_name: String,
    /// Who collected, or tried to.
    pub released_to: String,
    /// How they are related to the child, or empty.
    pub relation: String,
    /// `released`, `held` or `refused`.
    pub outcome: String,
    /// Why a release was held or refused.
    pub reason: Option<String>,
    /// What the reason says, in words for the officer; empty when there is none.
    pub message: String,
    /// Whether the officer checked who they are.
    pub id_checked: bool,
    /// What the officer noted of their identity.
    pub id_note: String,
    /// The officer.
    pub officer_name: String,
    /// When (ISO 8601, UTC).
    pub at: String,
    /// When the child came back, if they have.
    pub returned_at: Option<String>,
    /// When the hold was decided.
    pub resolved_at: Option<String>,
    /// Who decided it.
    pub resolved_by_name: String,
    /// Why.
    pub resolution_note: String,
}

#[derive(FromRow)]
pub(in crate::gate) struct ReleaseRow {
    id: String,
    student_id: String,
    first_name: String,
    last_name: Option<String>,
    class_name: Option<String>,
    released_to: String,
    relation: String,
    outcome: String,
    reason: Option<String>,
    id_checked: bool,
    id_note: String,
    actor_name: String,
    at: String,
    returned_at: Option<String>,
    resolved_at: Option<String>,
    resolved_by_name: String,
    resolution_note: String,
}

impl ReleaseRow {
    pub(in crate::gate) fn into_release(self) -> GateRelease {
        let message = self
            .reason
            .as_deref()
            .and_then(HoldReason::parse)
            .map_or_default(|reason| hold_message(reason, &self.released_to));
        GateRelease {
            student_name: full_name(&self.first_name, self.last_name.as_deref()),
            class_name: self.class_name.unwrap_or_default(),
            id: self.id,
            student_id: self.student_id,
            released_to: self.released_to,
            relation: self.relation,
            outcome: self.outcome,
            reason: self.reason,
            message,
            id_checked: self.id_checked,
            id_note: self.id_note,
            officer_name: self.actor_name,
            at: self.at,
            returned_at: self.returned_at,
            resolved_at: self.resolved_at,
            resolved_by_name: self.resolved_by_name,
            resolution_note: self.resolution_note,
        }
    }
}

fn release_select() -> String {
    format!(
        "select r.id, r.student_id, s.first_name, s.last_name, c.name as class_name, r.released_to, r.relation,
                r.outcome, r.reason, r.id_checked, r.id_note, r.actor_name, to_char(r.at, {ISO}) as at,
                to_char(r.returned_at, {ISO}) as returned_at, to_char(r.resolved_at, {ISO}) as resolved_at,
                r.resolved_by_name, r.resolution_note
           from gate_release r
           join student s on s.id = r.student_id
           left join school_class c on c.id = s.class_id"
    )
}

/// One release, with the child it is about, in this institution only.
pub(in crate::gate) async fn release(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<GateRelease, AppError> {
    let row: Option<ReleaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where r.workspace_id = $1 and r.id = $2",
        release_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.ok_or_else(release_missing)?.into_release())
}

pub(in crate::gate) fn release_missing() -> AppError {
    ApiError::not_found("That release is not in the gate's record.").into()
}

/// The holds waiting for a supervisor, oldest first, or everything that happened at the gate on a
/// day, newest first. At most 200.
pub(in crate::gate) async fn releases(
    conn: &mut PgConnection,
    workspace: &str,
    open: bool,
    day: &str,
) -> Result<Vec<GateRelease>, sqlx::Error> {
    let (filter, order) = if open {
        ("r.outcome = 'held'", "asc")
    } else {
        ("r.day = $2::date", "desc")
    };
    let sql = format!(
        "{} where r.workspace_id = $1 and {filter} order by r.seq {order} limit 200",
        release_select()
    );
    let query = sqlx::query_as::<_, ReleaseRow>(sqlx::AssertSqlSafe(sql)).bind(workspace);
    let rows = if open {
        query.fetch_all(conn).await?
    } else {
        query.bind(day).fetch_all(conn).await?
    };
    Ok(rows.into_iter().map(ReleaseRow::into_release).collect())
}

/// What a handover came to.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateReleaseResult {
    /// The release, or the hold that was already waiting.
    pub release_id: String,
    /// `released`, `held`, or `refused` (a barred person turned away by rule: nothing waits for a
    /// supervisor to decide).
    pub outcome: &'static str,
    /// What the officer says or does next.
    pub message: String,
    /// Why it was held or refused.
    pub reason: Option<&'static str>,
}

/// Someone who may collect the child now, with what the officer needs to check them.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateAuthorised {
    /// The permission.
    pub grant_id: String,
    /// Their name.
    pub name: String,
    /// How they are related to the child.
    pub relation: String,
    /// Their phone.
    pub phone: String,
    /// A hint at the identity document to expect.
    pub id_hint: String,
    /// Until when this permission holds today, if it ends today: `15:30`.
    pub until_time: Option<String>,
}

/// A child handed over today and not back yet.
#[derive(Debug, Serialize, ToSchema)]
pub struct GateOut {
    /// Who collected them.
    pub to: String,
    /// When (ISO 8601, UTC).
    pub at: String,
}

/// What the officer reads before handing a child over.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateLookup {
    /// The child.
    pub student_id: String,
    /// Their name.
    pub name: String,
    /// Tells two with the same name apart.
    pub admission_number: String,
    /// Their class, or empty.
    pub class_name: String,
    /// Released today and not back yet.
    pub out: Option<GateOut>,
    /// Another release for them is waiting for a supervisor.
    pub hold_open: bool,
    /// Who may collect them now.
    pub authorised_now: Vec<GateAuthorised>,
    /// Who must not be handed them now. Names only: why is for the people who manage permissions.
    pub barred_now: Vec<String>,
}
