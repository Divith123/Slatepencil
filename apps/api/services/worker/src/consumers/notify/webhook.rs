//! Telling whoever owns a webhook that it was stopped.

use std::sync::Arc;

use domain_operations::mail::{WebhookAlert, link_on};
use integration::webhooks::PAUSED_TOPIC;
use jobs::{HandleFuture, Handler, JobError, Leased};
use serde::Deserialize;

use crate::consumers::{
    Deps, db,
    mail::mailing::{Addressee, serve},
    mail::people::{institution, members},
    read,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    webhook_id: String,
    name: String,
    reason: String,
}

/// The owner comes first; with none (they left), the person who made the webhook; with none, the
/// owners and administrators, so a failing integration never has no one to tell.
pub struct WebhookStopped(Arc<Deps>);

impl WebhookStopped {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    async fn who(&self, workspace: &str, webhook: &str) -> Result<Vec<Addressee>, sqlx::Error> {
        let pool = &self.0.pool;
        let named: Option<(Option<String>, Option<String>)> = sqlx::query_as(
            "select owner_id, created_by_id from integration_webhook where id = $1 and workspace_id = $2",
        )
        .bind(webhook)
        .bind(workspace)
        .fetch_optional(pool)
        .await?;
        let (owner, maker) = named.unwrap_or_default();
        for id in [owner, maker].into_iter().flatten() {
            let found = members(pool, workspace, &[id]).await?;
            if !found.is_empty() {
                return Ok(found);
            }
        }
        let team: Vec<String> = sqlx::query_scalar(
            "select id from workspace_member where workspace_id = $1 and role in ('owner', 'admin') order by id",
        )
        .bind(workspace)
        .fetch_all(pool)
        .await?;
        members(pool, workspace, &team).await
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let payload: Payload = read(event)?;
        let who = self
            .who(&event.workspace_id, &payload.webhook_id)
            .await
            .map_err(|e| db(&e))?;
        if who.is_empty() {
            return Ok(());
        }
        let Some(school) = institution(&deps.pool, &event.workspace_id)
            .await
            .map_err(|e| db(&e))?
        else {
            return Err(JobError::Permanent("the institution is gone".to_owned()));
        };
        let page = WebhookAlert {
            home_url: &deps.web_url,
            workspace_name: &school.name,
            webhook_name: &payload.name,
            reason: &payload.reason,
            url: &link_on(
                &deps.web_url,
                &format!("/settings/integrations/webhooks/{}", payload.webhook_id),
            ),
            year: (deps.year)(),
        }
        .render();
        serve(deps, event, &who, |_| page.clone()).await.map(|_| ())
    }
}

impl Handler for WebhookStopped {
    fn topics(&self) -> &'static [&'static str] {
        &[PAUSED_TOPIC]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}
