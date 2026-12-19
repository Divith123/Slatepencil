//! The assistant: a person's private conversations, and the reply of the configured provider.
//!
//! A conversation belongs to the account that started it, in whichever institution they are
//! working. The assistant cannot see the institution's records: the only thing about the
//! institution that goes to a provider is its name. What the person types goes to the provider as
//! typed, so the risk is theirs to know; see the module that sends a message.

pub mod input;
mod model;
mod provider;
mod send;
mod threads;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{Message, Thread, ThreadRead};
pub use provider::{AiProvider, Assistant, Disabled, ProviderError, Role, Scripted, Turn};
pub use threads::{Created, Status, ThreadList};

use crate::state::AppState;

/// The assistant routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(threads::status))
        .routes(routes!(threads::list, threads::create))
        .routes(routes!(threads::read, threads::rename, threads::remove))
        .routes(routes!(send::send))
}
