//! Mailing the link that lets someone join, and then forgetting the link.
//!
//! The token in an invitation is a password for as long as the invitation lasts. It travels in the
//! outbox event, so the consumer removes it from the event in the same statement that writes down
//! that the mail went out, and again on the last attempt when the mail could not be sent. It is
//! never logged, and a failure never repeats the payload.

use std::sync::Arc;

use authz::roles::{find_role, is_portal_role};
use domain_operations::{
    mail::{Invitation, ParentInvitation},
    retention::SECRET_KEYS,
    webhooks::secret_box::open,
};
use integration::mail::{MailError, Message};
use jobs::{
    HandleFuture, Handler, JobError, Leased,
    checkpoint::{self, Change, holds},
};
use serde::Deserialize;

use crate::consumers::{
    Deps, db,
    mail::people::{fingerprint, institution},
    read,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Payload {
    email: String,
    role: String,
    role_label: Option<String>,
    #[serde(default)]
    inviter_name: String,
    expires_in_days: u32,
    token: Option<String>,
    sealed_token: Option<String>,
}

/// Sends the invitation, once.
pub struct Invitations(Arc<Deps>);

impl Invitations {
    /// A consumer sharing `deps`.
    #[must_use]
    pub const fn new(deps: Arc<Deps>) -> Self {
        Self(deps)
    }

    fn token(&self, payload: &Payload) -> Result<String, JobError> {
        if let Some(token) = &payload.token {
            return Ok(token.clone());
        }
        let sealed = payload.sealed_token.as_deref().ok_or_else(|| {
            JobError::Permanent("the invitation's token was removed before it was sent".to_owned())
        })?;
        open(sealed, self.0.seal_secret.expose()).map_err(|_| {
            JobError::Permanent(
                "the invitation's token cannot be opened with this worker's secret".to_owned(),
            )
        })
    }

    async fn forget(&self, event: &Leased, served: Option<&str>) -> Result<(), JobError> {
        let change = Change {
            append: served.map(|key| ("mailed", key)),
            remove: &SECRET_KEYS,
        };
        checkpoint::apply(&self.0.pool, event, &change)
            .await
            .map(|_| ())
            .map_err(|e| db(&e))
    }

    async fn run(&self, event: &Leased) -> Result<(), JobError> {
        let deps = &*self.0;
        let payload: Payload = match read(event) {
            Ok(payload) => payload,
            Err(unreadable) => {
                self.forget(event, None).await?;
                return Err(unreadable);
            }
        };
        let served = fingerprint(&payload.email);
        if holds(&event.payload, "mailed", &served) {
            return self.forget(event, None).await;
        }
        let token = self.token(&payload)?;
        let Some(school) = institution(&deps.pool, &event.workspace_id)
            .await
            .map_err(|e| db(&e))?
        else {
            self.forget(event, None).await?;
            return Err(JobError::Permanent("the institution is gone".to_owned()));
        };
        let url = format!("{}/invite/{token}", deps.web_url);
        let year = (deps.year)();
        let page = if is_portal_role(&payload.role) {
            ParentInvitation {
                home_url: &deps.web_url,
                url: &url,
                workspace_name: &school.name,
                expires_in_days: payload.expires_in_days,
                words: &school.words,
                year,
            }
            .render()
        } else {
            let label = payload.role_label.clone().unwrap_or_else(|| {
                find_role(&payload.role)
                    .map_or_else(|| payload.role.clone(), |r| r.label.to_owned())
            });
            Invitation {
                home_url: &deps.web_url,
                url: &url,
                workspace_name: &school.name,
                inviter_name: &payload.inviter_name,
                role_label: &label,
                expires_in_days: payload.expires_in_days,
                year,
            }
            .render()
        };
        let message = Message::new(
            &payload.email,
            page,
            Some(format!("{}-invitation", event.id)),
        );
        match deps.mailer.send(&message).await {
            Ok(_) => {
                deps.metrics.mail("sent");
                self.forget(event, Some(&served)).await
            }
            Err(MailError::Transient(why)) => {
                deps.metrics.mail("retry");
                if event.attempts >= deps.max_attempts {
                    self.forget(event, None).await?;
                }
                Err(JobError::Transient(why))
            }
            Err(MailError::Permanent(why)) => {
                deps.metrics.mail("refused");
                self.forget(event, None).await?;
                Err(JobError::Permanent(why))
            }
        }
    }
}

impl Handler for Invitations {
    fn topics(&self) -> &'static [&'static str] {
        &["invitation.issued", "invitation.sent"]
    }

    fn handle<'a>(&'a self, event: &'a Leased) -> HandleFuture<'a> {
        Box::pin(self.run(event))
    }
}
