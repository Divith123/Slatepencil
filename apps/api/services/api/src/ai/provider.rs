//! The language-model provider behind a trait.
//!
//! Nothing in this API calls a model provider directly. A handler asks [`Assistant`] for the
//! provider the router was built with; without one the provider is [`Disabled`], which is what the
//! legacy did on an installation with no API key: the assistant says it is not configured.
//!
//! A real adapter (`OpenAI`, `Anthropic`) is not part of this crate yet; it would implement
//! [`AiProvider`] and be installed with `Router::layer(Extension(Assistant::new(..)))`. Every call
//! to it is made outside any database transaction, and what goes to it is exactly what the
//! conversation holds: see [`super::send`] for what that is, and the migration report for the risk.

use std::{convert::Infallible, sync::Arc, sync::Mutex};

use axum::{extract::FromRequestParts, http::request::Parts};

use crate::storage::Boxed;

/// Who said a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The person.
    User,
    /// The assistant.
    Assistant,
}

impl Role {
    /// The text stored in the database and sent to a provider.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }
}

/// One turn of a conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    /// Who said it.
    pub role: Role,
    /// What was said.
    pub content: String,
}

/// Why the provider gave no reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderError {
    /// The key was refused (401, 403).
    Rejected,
    /// Too many requests (429).
    RateLimited,
    /// It stopped part way.
    Stopped,
    /// Anything else.
    Failed,
}

impl ProviderError {
    /// What the person is told.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::Rejected => "The AI provider rejected the API key.",
            Self::RateLimited => "The AI provider is rate limiting requests. Try again shortly.",
            Self::Stopped => "The AI provider stopped the reply.",
            Self::Failed => "The AI provider could not answer. Try again.",
        }
    }
}

/// A language-model provider. `reply` is called outside any database transaction.
pub trait AiProvider: Send + Sync {
    /// The model it answers with, or `None` when no provider is configured.
    fn model(&self) -> Option<&str>;

    /// The whole reply to a conversation, given the system prompt and the turns so far.
    fn reply<'a>(
        &'a self,
        system: &'a str,
        turns: &'a [Turn],
    ) -> Boxed<'a, Result<String, ProviderError>>;
}

/// No provider is set up.
#[derive(Debug, Clone, Copy, Default)]
pub struct Disabled;

impl AiProvider for Disabled {
    fn model(&self) -> Option<&str> {
        None
    }

    fn reply<'a>(&'a self, _: &'a str, _: &'a [Turn]) -> Boxed<'a, Result<String, ProviderError>> {
        Box::pin(std::future::ready(Err(ProviderError::Failed)))
    }
}

/// A provider that answers with a fixed reply and remembers what it was sent: for tests and for
/// trying the assistant without a key.
#[derive(Debug)]
pub struct Scripted {
    model: String,
    answer: Result<String, ProviderError>,
    seen: Mutex<Vec<(String, Vec<Turn>)>>,
}

impl Scripted {
    /// A provider on `model` that always answers `answer`.
    #[must_use]
    pub fn new(model: &str, answer: Result<String, ProviderError>) -> Self {
        Self {
            model: model.to_owned(),
            answer,
            seen: Mutex::new(Vec::new()),
        }
    }

    /// Every system prompt and conversation it was sent, in order.
    #[must_use]
    pub fn seen(&self) -> Vec<(String, Vec<Turn>)> {
        self.seen.lock().map_or_default(|held| held.clone())
    }
}

impl AiProvider for Scripted {
    fn model(&self) -> Option<&str> {
        Some(&self.model)
    }

    fn reply<'a>(
        &'a self,
        system: &'a str,
        turns: &'a [Turn],
    ) -> Boxed<'a, Result<String, ProviderError>> {
        if let Ok(mut held) = self.seen.lock() {
            held.push((system.to_owned(), turns.to_vec()));
        }
        Box::pin(std::future::ready(self.answer.clone()))
    }
}

/// The provider a request uses: whatever the router was built with, else [`Disabled`].
#[derive(Clone)]
pub struct Assistant(pub Arc<dyn AiProvider>);

impl Assistant {
    /// Wraps a provider.
    #[must_use]
    pub fn new(provider: Arc<dyn AiProvider>) -> Self {
        Self(provider)
    }
}

impl std::ops::Deref for Assistant {
    type Target = dyn AiProvider;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Assistant {
    type Rejection = Infallible;

    #[allow(clippy::unused_async_trait_impl)] // the trait's signature is async
    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(parts
            .extensions
            .get::<Self>()
            .cloned()
            .unwrap_or_else(|| Self(Arc::new(Disabled))))
    }
}
