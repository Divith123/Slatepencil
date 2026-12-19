//! Telling people that a request needs them or was decided. The legacy mailed them straight after
//! the move; here the move and the announcement commit together, and a worker mails (nothing
//! external happens in a request).

use persistence::outbox::{self, NewEvent};
use serde_json::json;
use sqlx::PgConnection;

use crate::workflows::model::CaseRow;

/// What can be announced about a request.
#[derive(Debug, Clone, Copy)]
pub(in crate::workflows) enum Kind {
    /// It is waiting for these people.
    Waiting,
    /// A step waited too long and was handed on to these people.
    Escalated,
    /// It was approved: told to the person who asked.
    Approved,
    /// It was rejected: told to the person who asked.
    Rejected,
}

impl Kind {
    const fn topic(self) -> &'static str {
        match self {
            Self::Waiting => "approval.waiting",
            Self::Escalated => "approval.escalated",
            Self::Approved => "approval.approved",
            Self::Rejected => "approval.rejected",
        }
    }
}

/// Announces `kind` of `row` to the memberships in `recipients`; nobody to tell, nothing written.
///
/// # Errors
///
/// The database error; the caller's transaction should roll back with it.
pub(in crate::workflows) async fn tell(
    conn: &mut PgConnection,
    workspace: &str,
    kind: Kind,
    row: &CaseRow,
    recipients: &[&str],
) -> Result<(), sqlx::Error> {
    if recipients.is_empty() {
        return Ok(());
    }
    let step = usize::try_from(row.step)
        .ok()
        .and_then(|s| row.route.0.steps.get(s))
        .map_or_default(|s| s.name.as_str());
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: workspace,
            topic: kind.topic(),
            aggregate_type: "workflow_case",
            aggregate_id: &row.id,
            payload: &json!({
                "caseId": row.id,
                "title": row.title,
                "requester": row.requested_by_name,
                "stepName": step,
                "recipients": recipients,
            }),
        },
    )
    .await?;
    Ok(())
}
