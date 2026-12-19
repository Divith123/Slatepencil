//! What the worker does with each kind of announced event.
//!
//! Every consumer follows the same rules, because the outbox delivers at least once:
//!
//! - It reads what it needs from the database under the event's own workspace, never from a
//!   workspace named in the payload.
//! - It writes down what it has done on the event or on the record it served (`mailed` and
//!   `refused` lists in the payload, `accepted_at` on a delivery row), so that running the same
//!   event again sends nothing twice.
//! - Nothing is sent inside a transaction.
//! - A failure that might pass (the provider is down) is [`JobError::Transient`], and the worker
//!   tries again with a growing delay and then sets the event aside; a failure that cannot
//!   (a payload nobody can read) is [`JobError::Permanent`].
//!
//! | Topic | Consumer |
//! |---|---|
//! | `attendance.absence-recorded` | [`notify::absence::AbsenceNotices`]: one mail per guardian address |
//! | `invitation.issued`, `invitation.sent` | [`mail::invitation::Invitations`]: sends, then removes the token |
//! | `approval.waiting`, `.escalated`, `.approved`, `.rejected` | [`notify::approval::ApprovalNotices`] |
//! | `notice.reminded` | [`notify::notice::NoticeReminders`] |
//! | `webhook.paused` | [`notify::webhook::WebhookStopped`]: tells the endpoint's owner |
//! | `message.email` | [`notify::messages::MessageEmails`], fed by [`notify::messages::MessageEmailSweep`] |
//! | `storage.objects.delete` | [`upkeep::objects::ObjectCleanup`] |
//! | `push.requested` | [`notify::push::PushHints`]: one opaque hint to each live device token |
//! | `ledger.posted` | [`upkeep::ledger::LedgerWatch`]: counts, changes nothing |

pub mod mail;
pub mod notify;
pub mod upkeep;

pub use mail::people::fingerprint;

use std::sync::Arc;

use integration::mail::Mailer;
use jobs::{Handler, JobError, Leased};
use observability::Secret;
use serde::de::DeserializeOwned;
use sqlx::{PgPool, types::time::OffsetDateTime};

use crate::{metrics::Metrics, storage::ObjectDeleter};

/// What the consumers share.
pub struct Deps {
    /// The database. The worker's role works for every institution: each query still names the
    /// event's workspace.
    pub pool: PgPool,
    /// Sends mail.
    pub mailer: Arc<dyn Mailer>,
    /// Removes files.
    pub objects: Arc<dyn ObjectDeleter>,
    /// The origin of the web app, which links in mail point to.
    pub web_url: String,
    /// The secret the API sealed invitation tokens with.
    pub seal_secret: Secret,
    /// Attempts the worker makes before it sets an event aside; a consumer that holds a secret
    /// removes it on the last one.
    pub max_attempts: i32,
    /// What the worker counts.
    pub metrics: Arc<Metrics>,
    /// The year printed in the footer of a message.
    pub year: fn() -> u16,
}

/// The year now, in UTC.
#[must_use]
pub fn current_year() -> u16 {
    u16::try_from(OffsetDateTime::now_utc().year()).unwrap_or(2026)
}

/// Every consumer, for [`jobs::Worker`].
#[must_use]
pub fn all(deps: &Arc<Deps>) -> Vec<Arc<dyn Handler>> {
    vec![
        Arc::new(notify::absence::AbsenceNotices::new(Arc::clone(deps))),
        Arc::new(mail::invitation::Invitations::new(Arc::clone(deps))),
        Arc::new(notify::approval::ApprovalNotices::new(Arc::clone(deps))),
        Arc::new(notify::notice::NoticeReminders::new(Arc::clone(deps))),
        Arc::new(notify::webhook::WebhookStopped::new(Arc::clone(deps))),
        Arc::new(notify::messages::MessageEmails::new(Arc::clone(deps))),
        Arc::new(upkeep::objects::ObjectCleanup::new(Arc::clone(deps))),
        Arc::new(upkeep::ledger::LedgerWatch::new(Arc::clone(deps))),
    ]
}

/// The database failed: might pass.
pub(crate) fn db(error: &sqlx::Error) -> JobError {
    JobError::Transient(error.to_string())
}

/// The event's payload as `T`. It never says what was in it: a payload may hold a secret.
pub(crate) fn read<T: DeserializeOwned>(event: &Leased) -> Result<T, JobError> {
    serde_json::from_value(event.payload.clone()).map_err(|_| {
        JobError::Permanent(format!(
            "the payload of a `{}` event is not what it announces",
            event.topic
        ))
    })
}
