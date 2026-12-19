//! The messages the console driver would have sent, for development without a mail relay: bounded,
//! in memory, never written to disk or the database.

use std::sync::Mutex;

use serde::Serialize;
use utoipa::ToSchema;

/// A message the console driver kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct InboxMessage {
    /// The recipient.
    pub to: String,
    /// The subject.
    pub subject: String,
    /// The plain-text body.
    pub text: String,
    /// When it was kept, `toISOString()` form.
    pub at: String,
}

/// Old messages fall off past this many.
const MAX_MESSAGES: usize = 50;

static MESSAGES: Mutex<Vec<InboxMessage>> = Mutex::new(Vec::new());

/// Keeps a message, forgetting the oldest beyond 50.
pub fn remember_mail(message: InboxMessage) {
    if let Ok(mut kept) = MESSAGES.lock() {
        kept.push(message);
        let excess = kept.len().saturating_sub(MAX_MESSAGES);
        kept.drain(..excess);
    }
}

/// The most recent message addressed to this recipient, if any (compared without regard to case).
#[must_use]
pub fn latest_mail_to(email: &str) -> Option<InboxMessage> {
    let needle = email.to_lowercase();
    MESSAGES
        .lock()
        .ok()?
        .iter()
        .rev()
        .find(|message| message.to.to_lowercase() == needle)
        .cloned()
}
