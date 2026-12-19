//! Moving waiting steps on. A step that has waited past its flow's limit is escalated, up to
//! twice; after that it is left for an administrator and marked stalled. It is safe to run any
//! number of times and from any number of servers: each case is locked while it is looked at, the
//! same escalation cannot be recorded twice (the unique indexes on `workflow_event`), and what a
//! run does depends only on what is stored and the moment it runs. The person who asked is never
//! an escalation target, so escalation never lets anyone approve their own request.

use domain_operations::workflows::ESCALATIONS;
use persistence::tenant::TenantTx;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::workflows::{
    model::CaseRow,
    reading::people::{CASE_SELECT, approvers_before, team_of},
    steps::notify::{Kind, tell},
};

/// Escalates what is due in one institution, and returns how many steps were escalated and how
/// many were left stalled.
///
/// # Errors
///
/// The database error.
pub(in crate::workflows) async fn run(
    pool: &PgPool,
    workspace: &str,
) -> Result<(usize, usize), AppError> {
    let due: Vec<String> = {
        let mut tx = TenantTx::begin(pool, workspace).await?;
        sqlx::query_scalar(
            "select id from workflow_case
              where workspace_id = $1 and state = 'pending' and not stalled
                and (route->>'escalateAfterHours') is not null
                and step_started_at + ((route->>'escalateAfterHours')::int * interval '1 hour') <= (now() at time zone 'utc')
              order by step_started_at, id",
        )
        .bind(workspace)
        .fetch_all(tx.conn())
        .await?
    };
    let (mut escalated, mut stalled) = (0, 0);
    for id in due {
        match one(pool, workspace, &id).await? {
            Some(true) => stalled += 1,
            Some(false) => escalated += 1,
            None => {}
        }
    }
    Ok((escalated, stalled))
}

/// `Some(true)` when the step was left stalled, `Some(false)` when it was escalated, `None` when
/// another run got there first.
async fn one(pool: &PgPool, workspace: &str, id: &str) -> Result<Option<bool>, AppError> {
    let mut tx = TenantTx::begin(pool, workspace).await?;
    let conn = tx.conn();
    // Lock the case in its own statement, then read what is decided on.
    let locked: Option<String> = sqlx::query_scalar(
        "select id from workflow_case where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    if locked.is_none() {
        return Ok(None);
    }
    let row: Option<CaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{CASE_SELECT} where c.id = $1
            and c.state = 'pending' and not c.stalled and (c.route->>'escalateAfterHours') is not null
            and c.step_started_at + ((c.route->>'escalateAfterHours')::int * interval '1 hour') <= (now() at time zone 'utc')"
    )))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else { return Ok(None) };
    if row.escalations >= ESCALATIONS {
        stall(conn, &row).await?;
        tx.commit().await?;
        return Ok(Some(true));
    }
    let number = row.escalations + 1;
    let hours = row.route.0.escalate_after_hours.unwrap_or_default();
    sqlx::query(
        "insert into workflow_event (id, case_id, kind, step, round, escalation_no, actor_name, note, created_at)
         values ($1, $2, 'escalated', $3, $4, $5, 'Automatic', $6, clock_timestamp() at time zone 'utc')
         on conflict do nothing",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(id)
    .bind(row.step)
    .bind(row.round)
    .bind(number)
    .bind(format!("Waited more than {hours} hours."))
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "update workflow_case set escalations = $2, step_started_at = now() at time zone 'utc',
                updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(id)
    .bind(number)
    .execute(&mut *conn)
    .await?;
    let team = team_of(conn, workspace).await?;
    let earlier = approvers_before(conn, &[id.to_owned()]).await?;
    let earlier = earlier.get(id).cloned().unwrap_or_default();
    let targets: Vec<&str> = team
        .iter()
        .filter(|m| {
            Some(m.id.as_str()) != row.requested_by_id.as_deref()
                && !earlier.contains(&m.id)
                && (Some(m.role.as_str()) == row.route.0.escalate_role.as_deref()
                    || Some(m.id.as_str()) == row.route.0.escalate_member_id.as_deref())
        })
        .map(|m| m.id.as_str())
        .collect();
    let moved = CaseRow {
        escalations: number,
        ..row
    };
    tell(conn, workspace, Kind::Escalated, &moved, &targets).await?;
    tx.commit().await?;
    Ok(Some(false))
}

/// Leaves a step for an administrator: it has been escalated as far as it goes.
async fn stall(conn: &mut PgConnection, row: &CaseRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into workflow_event (id, case_id, kind, step, round, actor_name, note, created_at)
         values ($1, $2, 'stalled', $3, $4, 'Automatic', 'Escalated as far as it goes. An administrator has to step in.', clock_timestamp() at time zone 'utc')
         on conflict do nothing",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&row.id)
    .bind(row.step)
    .bind(row.round)
    .execute(&mut *conn)
    .await?;
    sqlx::query("update workflow_case set stalled = true, updated_at = now() at time zone 'utc' where id = $1")
        .bind(&row.id)
        .execute(conn)
        .await?;
    Ok(())
}
