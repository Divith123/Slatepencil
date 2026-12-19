//! Push notifications to a phone's native token (APNs or FCM), behind a trait.
//!
//! A push is a hint, never a record: the message holds opaque ids and a kind, so a lock screen shows
//! nothing about a student, and opening it makes the app ask the server again under its own
//! authority. A provider answers one of three ways, and the difference matters to the caller: sent,
//! a token the provider no longer knows (forget it), or a failure that might pass (try again).
//! A transient failure after the request left is also how an "uncertain" send looks; hints may arrive
//! twice, so repeating one is harmless.

use std::{future::Future, pin::Pin};

/// Which provider issued a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Apple Push Notification service.
    Apns,
    /// Firebase Cloud Messaging.
    Fcm,
}

impl Platform {
    /// Reads the name stored with a token.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "apns" => Some(Self::Apns),
            "fcm" => Some(Self::Fcm),
            _ => None,
        }
    }
}

/// What is sent: a kind the app understands and the opaque ids it should look up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    /// e.g. `sync` (go and fetch), `notice` (a notice is waiting).
    pub kind: String,
    /// Opaque ids, never names or contents.
    pub ids: Vec<String>,
}

/// Why a push did not go.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PushError {
    /// The provider no longer knows the token: the app was removed or the token rotated.
    #[error("the token is not valid any more")]
    InvalidToken,
    /// The provider could not be reached or is busy; try again later.
    #[error("the push provider did not take it: {0}")]
    Transient(String),
    /// The provider refused for a reason a retry cannot change.
    #[error("the push provider refused it: {0}")]
    Refused(String),
}

/// The future of one send.
pub type PushFuture<'a> = Pin<Box<dyn Future<Output = Result<(), PushError>> + Send + 'a>>;

/// Sends one hint to one device. Called outside any database transaction.
pub trait PushProvider: Send + Sync + 'static {
    /// Hands `hint` to the provider for `token`.
    fn send<'a>(&'a self, platform: Platform, token: &'a str, hint: &'a Hint) -> PushFuture<'a>;
}

/// A provider that sends nothing and says so in the log. The default until credentials are set.
#[derive(Debug, Clone, Copy, Default)]
pub struct LogPush;

impl PushProvider for LogPush {
    fn send<'a>(&'a self, platform: Platform, _token: &'a str, hint: &'a Hint) -> PushFuture<'a> {
        Box::pin(async move {
            tracing::info!(?platform, kind = %hint.kind, ids = hint.ids.len(), "push not sent: the log provider sends nothing");
            Ok(())
        })
    }
}

/// A provider that records what it was asked and fails on request, for tests.
#[derive(Debug, Default)]
pub struct FakePush {
    /// Everything it was asked to send: platform, token, hint.
    pub sent: std::sync::Mutex<Vec<(Platform, String, Hint)>>,
    /// Tokens it answers [`PushError::InvalidToken`] for.
    pub invalid: Vec<String>,
    /// Whether it answers [`PushError::Transient`] to everything else.
    pub down: bool,
}

impl PushProvider for FakePush {
    fn send<'a>(&'a self, platform: Platform, token: &'a str, hint: &'a Hint) -> PushFuture<'a> {
        Box::pin(async move {
            if self.invalid.iter().any(|t| t == token) {
                return Err(PushError::InvalidToken);
            }
            if self.down {
                return Err(PushError::Transient("down".to_owned()));
            }
            if let Ok(mut sent) = self.sent.lock() {
                sent.push((platform, token.to_owned(), hint.clone()));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_fake_records_sends_and_fails_as_told() {
        let hint = Hint {
            kind: "sync".into(),
            ids: vec!["a".into()],
        };
        let push = FakePush {
            invalid: vec!["gone".into()],
            ..FakePush::default()
        };
        assert!(push.send(Platform::Fcm, "t1", &hint).await.is_ok());
        assert_eq!(
            push.send(Platform::Apns, "gone", &hint).await,
            Err(PushError::InvalidToken)
        );
        assert_eq!(push.sent.lock().unwrap().len(), 1);
        let down = FakePush {
            down: true,
            ..FakePush::default()
        };
        assert!(matches!(
            down.send(Platform::Fcm, "t", &hint).await,
            Err(PushError::Transient(_))
        ));
    }

    #[test]
    fn platforms_are_read_by_name() {
        assert_eq!(Platform::parse("apns"), Some(Platform::Apns));
        assert_eq!(Platform::parse("sms"), None);
    }
}
