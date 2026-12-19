//! Events and clubs: what the institution puts on, who takes a place, and who was there.
//!
//! `events.view` reads, `events.edit` writes, and `events.delete` removes a draft or a cancelled
//! event and archives a club. Registration points at the institution's own student or staff record,
//! never at a copy of a person. Whether an event is coming, under way or over is read from its days
//! and is never stored. Every write is one transaction with its entry on the record's timeline.

mod clubs;
mod input;
mod lifecycle;
mod list;
mod model;
mod places;
mod seats;
mod stored;
mod write;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    ClubRef, EventRegistration, EventRegistrationEnvelope, EventRegistrationList,
    EventRegistrationOutcome, SchoolEvent, SchoolEventEnvelope, SchoolEventList,
};

pub use clubs::{Club, ClubEnvelope, ClubList, ClubMember, ClubMemberList};

use crate::{extract::access::Policy, state::AppState};

pub(super) const GONE: &str = model::GONE;

/// `events.view`: reading events, clubs and who is registered.
pub struct EventsView;
impl Policy for EventsView {
    const ANY_OF: &'static [&'static str] = &["events.view"];
}

/// `events.edit`: writing events and clubs, registering people and marking them present.
pub struct EventsEdit;
impl Policy for EventsEdit {
    const ANY_OF: &'static [&'static str] = &["events.edit"];
}

/// `events.delete`: removing a draft or cancelled event and archiving a club.
pub struct EventsDelete;
impl Policy for EventsDelete {
    const ANY_OF: &'static [&'static str] = &["events.delete"];
}

/// The event and club routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list, write::create))
        .routes(routes!(list::one, write::update, write::remove))
        .routes(routes!(lifecycle::publish))
        .routes(routes!(lifecycle::cancel))
        .routes(routes!(list::registrations, seats::register))
        .routes(routes!(seats::unregister))
        .routes(routes!(seats::attendance))
        .merge(clubs::routes())
}
