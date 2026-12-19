//! API keys, webhooks, `OneRoster` and the integration log.
//!
//! Settings → Integrations: the keys other systems read with, the webhooks they are told through,
//! and the record of what was done to either. Only those who may change who can get into the
//! institution manage them, since a key is a way in. The webhook machinery itself (queueing an
//! event for each subscribed endpoint, signing, sending, retrying, pausing an endpoint that keeps
//! failing) is `crates/integration`; the routes here only manage endpoints and keys and read what
//! that machinery recorded.

mod endpoints;
mod env;
pub(crate) mod fields;
pub mod input;
mod keys;
mod model;
pub mod policy;
pub mod roster;
pub(crate) mod security;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    Attempt, Audit, AuditList, Client, ClientEnvelope, ClientList, Delivery, DeliveryEnvelope,
    DeliveryList, IssuedKey, IssuedSecret, Overview, PersonRef, Webhook, WebhookEnvelope,
    WebhookList,
};

use crate::state::AppState;

/// The routes of this module.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(endpoints::deliveries::overview))
        .routes(routes!(keys::clients::list, keys::clients::create))
        .routes(routes!(keys::clients::update))
        .routes(routes!(keys::key_actions::rotate))
        .routes(routes!(keys::key_actions::revoke))
        .routes(routes!(
            endpoints::webhooks::list,
            endpoints::webhooks::create
        ))
        .routes(routes!(
            endpoints::webhooks::one,
            endpoints::webhooks::update,
            endpoints::webhook_actions::remove
        ))
        .routes(routes!(endpoints::webhook_actions::rotate_secret))
        .routes(routes!(endpoints::webhook_actions::pause))
        .routes(routes!(endpoints::webhook_actions::resume))
        .routes(routes!(endpoints::send::test))
        .routes(routes!(endpoints::deliveries::list))
        .routes(routes!(endpoints::deliveries::resend))
        .routes(routes!(endpoints::deliveries::history))
        .merge(roster::routes())
}
