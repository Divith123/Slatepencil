//! Who is on the team, who approved what, and who may decide the step a request is at.

use std::collections::HashMap;

use authz::roles::can;
use domain_operations::workflows::{DecideInput, Decider, may_decide_step};
use sqlx::PgConnection;

use crate::extract::access::Access;
use crate::workflows::model::{CaseRow, Member};

/// How a stored case is read; the columns the rules and the screens need.
pub(in crate::workflows) const CASE_SELECT: &str = "select c.id, c.route, c.title, c.details, c.amount, c.state,
        c.requested_by_id, c.requested_by_name, c.step, c.escalations, c.round, c.stalled, c.handed_to,
        to_char(c.step_started_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as step_started_at,
        to_char(c.decided_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as decided_at,
        to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') as created_at
   from workflow_case c";

/// The institution's team: everyone who belongs to it except parents.
///
/// # Errors
///
/// The database error.
pub(in crate::workflows) async fn team_of(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<Vec<Member>, sqlx::Error> {
    sqlx::query_as(
        "select m.id, u.name, m.role
           from workspace_member m join \"user\" u on u.id = m.user_id
          where m.workspace_id = $1 and m.role <> 'guardian'
          order by u.name, m.id",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await
}

/// Who approved an earlier step of each of these cases, by case.
///
/// # Errors
///
/// The database error.
pub(in crate::workflows) async fn approvers_before(
    conn: &mut PgConnection,
    cases: &[String],
) -> Result<HashMap<String, Vec<String>>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select case_id, actor_id from workflow_event
          where case_id = any($1) and kind = 'approved' and actor_id is not null
          order by created_at, id",
    )
    .bind(cases)
    .fetch_all(conn)
    .await?;
    let mut found: HashMap<String, Vec<String>> = HashMap::new();
    for (case, actor) in rows {
        found.entry(case).or_default().push(actor);
    }
    Ok(found)
}

/// Whoever may look at every case and step in when one is stuck: those who run the institution.
pub(in crate::workflows) fn oversees(access: &Access) -> bool {
    can(&access.role, "settings.workspace")
}

/// Whether a member may decide the step a case is at now.
pub(in crate::workflows) fn may_decide_now(
    member_id: &str,
    role: &str,
    row: &CaseRow,
    earlier: &[String],
) -> bool {
    let Some(step) = usize::try_from(row.step)
        .ok()
        .and_then(|i| row.route.0.steps.get(i))
    else {
        return false;
    };
    if row.state != "pending" {
        return false;
    }
    let handed = row
        .handed_to
        .0
        .get(&row.step.to_string())
        .cloned()
        .unwrap_or_default();
    may_decide_step(&DecideInput {
        member: Decider { member_id, role },
        step,
        escalate_role: row.route.0.escalate_role.as_deref(),
        escalate_member_id: row.route.0.escalate_member_id.as_deref(),
        escalations: row.escalations,
        handed_to: &handed,
        requester_id: row.requested_by_id.as_deref(),
        earlier_approvers: earlier,
    })
}

/// The team members who may decide the step a case is at now.
pub(in crate::workflows) fn approvers_now<'a>(
    team: &'a [Member],
    row: &CaseRow,
    earlier: &[String],
) -> Vec<&'a Member> {
    team.iter()
        .filter(|m| may_decide_now(&m.id, &m.role, row, earlier))
        .collect()
}
