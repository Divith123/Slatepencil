//! Provider reconciliation: a payment provider's event is accounted for once.

use domain_finance::ledger::{Journal, ProviderEvent};
use sqlx::PgConnection;

use super::{
    PostError, Posted,
    lock::{lock_workspace, require_bound_to},
    post::post,
};

/// Posts the entry for a verified provider event, unless that event was already accounted for.
///
/// This is the whole of the reconciliation step the finance architecture describes: *check whether
/// the event was already accounted for, post the balanced entry, mark the provider reference
/// reconciled*, in the caller's one transaction. The caller has already verified the provider's
/// signature and read the event from its durable inbox; nothing here calls out.
///
/// - First delivery: the entry is posted (see [`post`](super::post())) and the event is recorded
///   against it. Both commit or neither does.
/// - A replay (the same provider, event id and facts): nothing is written and the first result is
///   returned with `replayed: true`. The `journal` argument is ignored, so a retry that computed a
///   different entry cannot change what was posted.
/// - The same event id with different facts: [`PostError::ProviderEventChanged`], nothing written.
///   The outcome is unknown, not "try again with a fresh key"; an operator looks at it.
///
/// Two deliveries racing each other meet at the workspace's ledger lock, so exactly one of them
/// posts. The primary key of `ledger_provider_event` is the last line of defence if a writer skips
/// the lock.
///
/// ```no_run
/// use domain_finance::ledger::{Journal, ProviderEvent};
/// use persistence::{ledger, tenant::TenantTx};
///
/// async fn on_webhook(
///     pool: &sqlx::PgPool,
///     workspace: &str, // from the inbox row's verified tenant, not from the payload
///     event: ProviderEvent,
///     journal: Journal,
/// ) -> Result<(), Box<dyn std::error::Error>> {
///     let mut tx = TenantTx::begin(pool, workspace).await?;
///     let posted = ledger::post_provider_event(tx.conn(), &event, &journal).await?;
///     tx.commit().await?;
///     if !posted.replayed {
///         // the outbox row `ledger.posted` now exists; the receipt is sent after commit
///     }
///     Ok(())
/// }
/// # let _ = on_webhook;
/// ```
///
/// # Errors
///
/// Everything [`post`](super::post()) returns, and [`PostError::ProviderEventChanged`].
pub async fn post_provider_event(
    conn: &mut PgConnection,
    event: &ProviderEvent,
    journal: &Journal,
) -> Result<Posted, PostError> {
    let workspace = journal.workspace_id.as_str();
    require_bound_to(conn, workspace).await?;
    lock_workspace(conn, workspace).await?;
    if let Some((journal_id, seq, hash)) = find_event(conn, workspace, event).await? {
        if hash != event.content_hash() {
            return Err(PostError::ProviderEventChanged { journal_id });
        }
        return Ok(Posted {
            journal_id,
            seq,
            replayed: true,
        });
    }
    let posted = post(conn, journal).await?;
    record_event(conn, workspace, event, &posted.journal_id).await?;
    Ok(posted)
}

async fn find_event(
    conn: &mut PgConnection,
    workspace: &str,
    event: &ProviderEvent,
) -> Result<Option<(String, i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "select e.journal_id, j.seq, e.content_hash
           from ledger_provider_event e
           join ledger_journal j on j.workspace_id = e.workspace_id and j.id = e.journal_id
          where e.workspace_id = $1 and e.provider = $2 and e.external_id = $3",
    )
    .bind(workspace)
    .bind(&event.provider)
    .bind(&event.external_id)
    .fetch_optional(conn)
    .await
}

async fn record_event(
    conn: &mut PgConnection,
    workspace: &str,
    event: &ProviderEvent,
    journal_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into ledger_provider_event
             (workspace_id, provider, external_id, reference, provider_status, content_hash, journal_id)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(workspace)
    .bind(&event.provider)
    .bind(&event.external_id)
    .bind(&event.reference)
    .bind(&event.status)
    .bind(event.content_hash())
    .bind(journal_id)
    .execute(conn)
    .await?;
    Ok(())
}
