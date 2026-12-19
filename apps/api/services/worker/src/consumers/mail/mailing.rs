//! Mailing a list of people once each, however often the event is run.

use std::collections::HashSet;

use domain_operations::mail::Rendered;
use integration::mail::Message;
use jobs::{
    JobError, Leased,
    checkpoint::{self, Change, holds},
};

use crate::consumers::Deps;

/// One person to mail. `key` tells them apart from the others of the same event and says nothing
/// about them (a member id, a fingerprint of an address).
pub(in crate::consumers) struct Addressee {
    pub key: String,
    pub to: String,
}

/// What a pass over the list did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::consumers) struct Tally {
    pub sent: u32,
    pub refused: u32,
    pub skipped: u32,
}

/// Writes `key` on the event under `list`, fenced: nothing is written once the lease is lost.
async fn note(deps: &Deps, event: &Leased, list: &str, key: &str) -> Result<(), JobError> {
    let change = Change {
        append: Some((list, key)),
        remove: &[],
    };
    match checkpoint::apply(&deps.pool, event, &change).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(JobError::Transient("the lease was lost".to_owned())),
        Err(error) => Err(crate::consumers::db(&error)),
    }
}

/// Mails everyone in `who` who has not been served yet, with the page `page` draws for them, and
/// writes each one down as soon as the provider has taken their message.
///
/// A person the provider refuses for good is written down as `refused` and not tried again. The
/// first failure that might pass (the provider is down) ends the pass: the rest would fail the
/// same way, and the event is tried again later with those already served left alone.
///
/// # Errors
///
/// [`JobError::Transient`] when the provider could not be reached or the database failed.
pub(in crate::consumers) async fn serve(
    deps: &Deps,
    event: &Leased,
    who: &[Addressee],
    page: impl Fn(&Addressee) -> Rendered,
) -> Result<Tally, JobError> {
    let mut tally = Tally::default();
    let mut seen = HashSet::new();
    for one in who {
        if !seen.insert(one.key.as_str())
            || holds(&event.payload, "mailed", &one.key)
            || holds(&event.payload, "refused", &one.key)
        {
            tally.skipped += 1;
            continue;
        }
        let message = Message::new(
            &one.to,
            page(one),
            Some(format!("{}-{}", event.id, one.key)),
        );
        match deps.mailer.send(&message).await {
            Ok(_) => {
                note(deps, event, "mailed", &one.key).await?;
                tally.sent += 1;
                deps.metrics.mail("sent");
            }
            Err(error) if error.is_transient() => {
                deps.metrics.mail("retry");
                return Err(JobError::Transient(error.reason().to_owned()));
            }
            Err(error) => {
                tracing::warn!(topic = %event.topic, who = %one.key, why = error.reason(), "a message was refused for good");
                note(deps, event, "refused", &one.key).await?;
                tally.refused += 1;
                deps.metrics.mail("refused");
            }
        }
    }
    Ok(tally)
}
