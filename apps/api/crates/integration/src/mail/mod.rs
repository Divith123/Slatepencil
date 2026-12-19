//! Sending mail: the [`Mailer`] a worker hands a finished message to, and the drivers behind it.
//!
//! Two drivers exist, as in the legacy `MailService`:
//!
//! - [`LogMailer`] sends nothing. It writes that a message was due, to a masked address and with
//!   no subject and no body (a subject names a child, a body can hold an invitation link), and
//!   answers with an id that starts with `log-`. It is what a worker runs without configuration.
//! - [`Resend`] posts to the Resend HTTP API. It needs an API key and a sender address, and a
//!   worker only builds one when it was told to by name.
//!
//! The legacy also had an SMTP driver. SMTP needs a protocol client the workspace does not have,
//! so there is no SMTP driver here until one is approved.
//!
//! A mailer says why it failed in two words, because the worker acts on them differently:
//! [`MailError::Transient`] (the provider is down or slow, the key was refused) is tried again
//! later; [`MailError::Permanent`] (the provider refused this message) is not.

mod log;
mod resend;

use std::{future::Future, pin::Pin};

use domain_operations::mail::{INLINE_IMAGES, InlineImage, Rendered};

pub use log::{LogMailer, redact_address};
pub use resend::Resend;

/// A message for one address.
#[derive(Debug, Clone)]
pub struct Message {
    /// Who it is for.
    pub to: String,
    /// The subject line.
    pub subject: String,
    /// The plain-text twin of the page.
    pub text: String,
    /// The page.
    pub html: String,
    /// The pictures that travel inside it.
    pub inline: &'static [InlineImage],
    /// A key the provider uses to ignore a repeat of this very message (the attempt that sent it
    /// may have died before it was written down). `None` when repeats are harmless.
    pub idempotency_key: Option<String>,
}

impl Message {
    /// A finished message for `to`.
    ///
    /// ```
    /// use domain_operations::mail::{Rendered, Words, WebhookAlert};
    /// use integration::mail::Message;
    ///
    /// let page = WebhookAlert {
    ///     home_url: "https://app.example.test",
    ///     workspace_name: "Maple",
    ///     webhook_name: "Accounts",
    ///     reason: "It answered 410.",
    ///     url: "https://app.example.test/settings",
    ///     year: 2026,
    /// }
    /// .render();
    /// let message = Message::new("owner@example.test", page, Some("evt-1".to_owned()));
    /// assert_eq!(message.inline.len(), 2);
    /// assert_eq!(message.idempotency_key.as_deref(), Some("evt-1"));
    /// ```
    #[must_use]
    pub fn new(to: impl Into<String>, page: Rendered, idempotency_key: Option<String>) -> Self {
        Self {
            to: to.into(),
            subject: page.subject,
            text: page.text,
            html: page.html,
            inline: &INLINE_IMAGES,
            idempotency_key,
        }
    }
}

/// What the provider said about a message it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// The provider's id for the message, for finding it again.
    pub id: String,
    /// Which driver took it: `log` or `resend`.
    pub driver: &'static str,
}

/// Why a message was not sent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MailError {
    /// Might work later: the provider is down, slow or busy, or refused our credentials.
    #[error("{0}")]
    Transient(String),
    /// The provider refused this message and would refuse it again.
    #[error("{0}")]
    Permanent(String),
}

impl MailError {
    /// Whether trying again later can help.
    #[must_use]
    pub const fn is_transient(&self) -> bool {
        matches!(self, Self::Transient(_))
    }

    /// The reason, as a sentence that holds no address, key or body.
    #[must_use]
    pub fn reason(&self) -> &str {
        match self {
            Self::Transient(why) | Self::Permanent(why) => why,
        }
    }
}

/// What [`Mailer::send`] returns.
pub type SendFuture<'a> = Pin<Box<dyn Future<Output = Result<Sent, MailError>> + Send + 'a>>;

/// Sends a message. Called outside any database transaction.
pub trait Mailer: Send + Sync + 'static {
    /// Hands `message` to the provider.
    fn send<'a>(&'a self, message: &'a Message) -> SendFuture<'a>;
}
