//! Nudging phones: `push.requested` becomes one hint to each live native token of the people named.
//!
//! The people are named by user id in the payload, but the tokens come from the database under the
//! event's own workspace, and only for people who are still members of it: a person whose
//! membership ended gets nothing. A token the provider no longer knows is revoked. The payload holds
//! a kind and opaque ids and nothing else, and so does the message.

use std::sync::Arc;

use integration::push::{Hint, Platform, PushError, PushProvider};
use jobs::{HandleFuture, Handler, JobError, Leased};
use serde::Deserialize;
use sqlx::PgPool;

use crate::consumers::{db, read};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    user_ids: Vec<String>,
    kind: String,
    #[serde(default)]
    ids: Vec<String>,
}

/// Sends the hints.
pub struct PushHints {
    pool: PgPool,
    provider: Arc<dyn PushProvider>,
}

impl PushHints {
    /// A consumer over `pool` sending through `provider`.
    #[must_use]
    pub fn new(pool: PgPool, provider: Arc<dyn PushProvider>) -> Self {
        Self { pool, provider }
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let payload: Payload = read(event)?;
        let tokens: Vec<(String, String, String)> = sqlx::query_as(
            "select t.installation_id, t.platform, t.token
               from push_token t
               join workspace_member m on m.workspace_id = t.workspace_id and m.user_id = t.subject_id
              where t.workspace_id = $1 and t.subject_id = any($2) and t.revoked_at is null",
        )
        .bind(&event.workspace_id)
        .bind(&payload.user_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| db(&e))?;
        let hint = Hint {
            kind: payload.kind,
            ids: payload.ids,
        };
        let mut transient = None;
        for (installation, platform, token) in tokens {
            let Some(platform) = Platform::parse(&platform) else {
                continue;
            };
            match self.provider.send(platform, &token, &hint).await {
                Ok(()) => {}
                Err(PushError::InvalidToken) => {
                    sqlx::query(
                        "update push_token set revoked_at = now()
                          where workspace_id = $1 and installation_id = $2 and token = $3",
                    )
                    .bind(&event.workspace_id)
                    .bind(&installation)
                    .bind(&token)
                    .execute(&self.pool)
                    .await
                    .map_err(|e| db(&e))?;
                }
                Err(PushError::Refused(why)) => {
                    tracing::warn!(%why, "a push was refused");
                }
                Err(PushError::Transient(why)) => transient = Some(why),
            }
        }
        // One device being unreachable must not stop the others; the event is tried again so it gets
        // another turn, and a hint that arrives twice does no harm.
        transient.map_or(Ok(()), |why| Err(JobError::Transient(why)))
    }
}

impl Handler for PushHints {
    fn topics(&self) -> &'static [&'static str] {
        &["push.requested"]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}
