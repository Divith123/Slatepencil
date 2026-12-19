//! Telling people that a request needs them, was handed on to them, or was decided.

use std::sync::Arc;

use domain_operations::mail::{Approval, ApprovalKind, link_on};
use jobs::{HandleFuture, Handler, JobError, Leased};
use serde::Deserialize;

use crate::consumers::{
    Deps, db,
    mail::mailing::serve,
    mail::people::{institution, members},
    read,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    case_id: String,
    title: String,
    requester: String,
    step_name: String,
    recipients: Vec<String>,
}

/// One mail to each member named, with the request's title and who asked, never its details.
pub struct ApprovalNotices(Arc<Deps>);

impl ApprovalNotices {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let kind = ApprovalKind::from_topic(&event.topic).ok_or_else(|| {
            JobError::Permanent(format!("`{}` is not an approval topic", event.topic))
        })?;
        let payload: Payload = read(event)?;
        let who = members(&deps.pool, &event.workspace_id, &payload.recipients)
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
        let page = Approval {
            home_url: &deps.web_url,
            workspace_name: &school.name,
            kind,
            title: &payload.title,
            requester: &payload.requester,
            step_name: &payload.step_name,
            url: &link_on(&deps.web_url, &format!("/approvals/{}", payload.case_id)),
            year: (deps.year)(),
        }
        .render();
        serve(deps, event, &who, |_| page.clone()).await.map(|_| ())
    }
}

impl Handler for ApprovalNotices {
    fn topics(&self) -> &'static [&'static str] {
        &[
            "approval.waiting",
            "approval.escalated",
            "approval.approved",
            "approval.rejected",
        ]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}
