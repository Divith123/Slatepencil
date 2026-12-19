//! Events and clubs: what an event is, who may take a place at it, and how the places are given out.
//!
//! Nothing here touches a database or reads a clock. The API reads the facts of an event and today's
//! day in the institution's own calendar, asks these rules, and writes what they decide.

mod clubs;
mod error;
mod event;
mod lifecycle;
mod seats;

pub use clubs::{
    CLUB_NAME_MAX, CLUB_ROLES, MEETS_MAX, check_club_name, check_club_role, check_meets,
};
pub use error::{EventError, Refusal};
pub use event::{
    AUDIENCES, CAPACITY_MAX, DESCRIPTION_MAX, EventFields, EventPhase, KINDS, REASON_MAX,
    TITLE_MAX, VENUE_MAX, check_capacity, check_event, phase_of,
};
pub use lifecycle::{
    can_cancel, can_delete, can_edit, can_publish, check_capacity_change, check_reason,
};
pub use seats::{
    Place, Registrant, audience_admits, can_check_in, can_register, freed_places, place,
};
