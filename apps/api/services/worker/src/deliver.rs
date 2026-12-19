//! The loop that sends the webhook deliveries that are due. Forgetting old ones is the
//! maintenance service's task.

use std::time::Duration;

use integration::webhooks::{Sender, run_due};
use sqlx::PgPool;
use tokio::sync::watch;

use crate::metrics::Metrics;

const BATCH: i64 = 25;
const TICK: Duration = Duration::from_secs(5);

/// Sends what is due, every few seconds, until `shutdown` turns `true`. A run in progress is allowed
/// to finish; the rows it holds are leased and are taken over if this process dies.
pub async fn deliveries(
    pool: PgPool,
    sender: Sender,
    seal_secret: String,
    metrics: &Metrics,
    mut shutdown: watch::Receiver<bool>,
) {
    while !*shutdown.borrow() {
        match run_due(&pool, &sender, &seal_secret, BATCH).await {
            Ok(sent) => {
                metrics.deliveries_attempted(sent);
                if sent >= usize::try_from(BATCH).unwrap_or(usize::MAX) {
                    continue;
                }
            }
            Err(error) => tracing::warn!(%error, "delivery run failed"),
        }
        tokio::select! {
            () = tokio::time::sleep(TICK) => {}
            _ = shutdown.changed() => {}
        }
    }
}
