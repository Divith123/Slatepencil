//! Cases as one person sees them: who decides each, and what this person may do with it.

use sqlx::PgConnection;

use crate::extract::access::Access;
use crate::workflows::{
    model::{Can, Case, CaseDetail, CaseRow, Event, Member, Person},
    reading::people::{approvers_before, approvers_now, may_decide_now, oversees},
};

fn case_of(row: &CaseRow, approvers: Vec<Person>, can: Can) -> Case {
    let steps = &row.route.0.steps;
    let at = usize::try_from(row.step).unwrap_or(0);
    Case {
        id: row.id.clone(),
        flow_name: row.route.0.name.clone(),
        title: row.title.clone(),
        details: row.details.clone(),
        amount: row.amount,
        state: row.state.clone(),
        requested_by: Person {
            id: row.requested_by_id.clone().unwrap_or_default(),
            name: row.requested_by_name.clone(),
        },
        step: (at + 1).min(steps.len()),
        step_count: steps.len(),
        step_name: steps.get(at).map_or_default(|s| s.name.clone()),
        approvers: if row.state == "pending" {
            approvers
        } else {
            Vec::new()
        },
        escalations: row.escalations,
        stalled: row.stalled,
        started_at: row.created_at.clone(),
        step_started_at: row.step_started_at.clone(),
        decided_at: row.decided_at.clone(),
        can,
    }
}

/// These cases as `access` sees them.
///
/// # Errors
///
/// The database error.
pub(in crate::workflows) async fn present_cases(
    conn: &mut PgConnection,
    access: &Access,
    rows: &[CaseRow],
    team: &[Member],
) -> Result<Vec<Case>, sqlx::Error> {
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let earlier = approvers_before(conn, &ids).await?;
    let overseer = oversees(access);
    Ok(rows
        .iter()
        .map(|row| {
            let before = earlier.get(&row.id).map_or(&[][..], Vec::as_slice);
            let pending = row.state == "pending";
            let can = Can {
                decide: may_decide_now(&access.member_id, &access.role, row, before),
                cancel: pending
                    && (row.requested_by_id.as_deref() == Some(&access.member_id) || overseer),
                reassign: pending && overseer,
                retry: pending && row.stalled && overseer,
            };
            let approvers = approvers_now(team, row, before)
                .into_iter()
                .map(|m| Person {
                    id: m.id.clone(),
                    name: m.name.clone(),
                })
                .collect();
            case_of(row, approvers, can)
        })
        .collect())
}

/// One case with its route and everything that happened to it.
///
/// # Errors
///
/// The database error.
pub(in crate::workflows) async fn present_detail(
    conn: &mut PgConnection,
    access: &Access,
    row: &CaseRow,
    team: &[Member],
) -> Result<CaseDetail, sqlx::Error> {
    let mut cases = present_cases(conn, access, std::slice::from_ref(row), team).await?;
    let events: Vec<(String, String, Option<i32>, String, String, String)> = sqlx::query_as(
        "select id, kind, step, actor_name, note,
                to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')
           from workflow_event where case_id = $1 order by created_at, id",
    )
    .bind(&row.id)
    .fetch_all(conn)
    .await?;
    let events = events
        .into_iter()
        .map(|(id, kind, step, actor_name, note, at)| Event {
            id,
            kind,
            step: step.map(|s| s + 1),
            step_name: step
                .and_then(|s| usize::try_from(s).ok())
                .and_then(|s| row.route.0.steps.get(s))
                .map_or_default(|s| s.name.clone()),
            actor_name,
            note,
            at,
        })
        .collect();
    let case = cases.pop().ok_or(sqlx::Error::RowNotFound)?;
    Ok(CaseDetail {
        case,
        route: row.route.0.clone(),
        events,
    })
}
