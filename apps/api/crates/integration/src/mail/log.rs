//! The driver that sends nothing and says so, without leaking what it was not sending.

use uuid::Uuid;

use super::{MailError, Mailer, Message, SendFuture, Sent};

/// A mailer that sends nothing. See the [module](super) for what it writes.
#[derive(Debug, Clone, Copy, Default)]
pub struct LogMailer;

/// An address with all but its first character and its domain hidden.
///
/// ```
/// use integration::mail::redact_address;
///
/// assert_eq!(redact_address("asha.rao@school.example"), "a***@school.example");
/// assert_eq!(redact_address("@school.example"), "***@school.example");
/// assert_eq!(redact_address("no-at-sign"), "***");
/// ```
#[must_use]
pub fn redact_address(address: &str) -> String {
    match address.rsplit_once('@') {
        Some((name, domain)) => {
            let first: String = name.chars().take(1).collect();
            format!("{first}***@{domain}")
        }
        None => "***".to_owned(),
    }
}

impl Mailer for LogMailer {
    fn send<'a>(&'a self, message: &'a Message) -> SendFuture<'a> {
        tracing::info!(
            driver = "log",
            to = %redact_address(&message.to),
            subject_chars = message.subject.chars().count(),
            text_chars = message.text.chars().count(),
            html_chars = message.html.chars().count(),
            "mail was due and the log driver is on: nothing was sent"
        );
        let id = format!("log-{}", Uuid::now_v7());
        Box::pin(std::future::ready(Ok::<_, MailError>(Sent {
            id,
            driver: "log",
        })))
    }
}
