//! Messages: conversations between the institution's staff and the adults responsible for one
//! child, and the log of how each message was delivered.
//!
//! `messages.view` reads the conversations nobody holds yet and those a person holds;
//! `messages.edit` starts and answers them; `messages.delete` reads every conversation and can
//! name who holds one. A message is never edited or removed. Parents reach the conversations about
//! their own children in the portal (`/v1/portal/messages`).
//!
//! Nothing is mailed from a request: the email rows of `message_delivery` wait, with no
//! `accepted_at` and no `failed_at`, for the worker that sends mail.

mod delivery;
mod desk;
pub mod input;
mod model;
mod parents;
mod policy;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    ConversationCounts, ConversationDetail, ConversationEnvelope, ConversationItem,
    ConversationList, ConversationMessage, ConversationPerson, MessageDelivery, Participant,
};
pub use parents::portal_model::{
    PortalConversation, PortalConversationDetail, PortalConversationEnvelope,
    PortalConversationList,
};

use crate::state::AppState;

/// The message routes, and the portal routes a parent reads and writes them by.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(desk::list::list, desk::staff::start))
        .routes(routes!(desk::list::get))
        .routes(routes!(desk::holders::close))
        .routes(routes!(desk::staff::reply))
        .routes(routes!(desk::holders::participants))
        .routes(routes!(desk::staff::read))
        .routes(routes!(desk::holders::reopen))
        .routes(routes!(desk::staff::take))
        .routes(routes!(parents::portal::list, parents::portal::start))
        .routes(routes!(parents::portal::get))
        .routes(routes!(parents::portal::reply))
        .routes(routes!(parents::portal::acknowledge_message))
        .routes(routes!(parents::portal::read))
}
