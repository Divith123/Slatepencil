//! What may be done to an event in each phase.

use domain_core::text::collapse_spaces;

use super::{
    error::EventError,
    event::{EventPhase, REASON_MAX},
};

/// Whether an event's details may still be changed.
///
/// ```
/// use domain_institution::events::{EventPhase, can_edit};
///
/// assert!(can_edit(EventPhase::Draft).is_ok() && can_edit(EventPhase::Upcoming).is_ok());
/// assert!(can_edit(EventPhase::Underway).is_ok());
/// assert!(can_edit(EventPhase::Ended).is_err() && can_edit(EventPhase::Cancelled).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::State`] for an event that is over or cancelled.
pub fn can_edit(phase: EventPhase) -> Result<(), EventError> {
    match phase {
        EventPhase::Ended => Err(EventError::State(
            "An event that is over cannot be changed.",
        )),
        EventPhase::Cancelled => Err(EventError::State("A cancelled event cannot be changed.")),
        _ => Ok(()),
    }
}

/// Whether a draft may be published: it must be a draft and not already over.
///
/// ```
/// use domain_institution::events::{EventPhase, can_publish};
///
/// assert!(can_publish(EventPhase::Draft, "2026-12-05", "2026-12-05").is_ok());
/// assert!(can_publish(EventPhase::Draft, "2026-12-04", "2026-12-05").is_err());
/// assert!(can_publish(EventPhase::Upcoming, "2026-12-09", "2026-12-05").is_err());
/// ```
///
/// # Errors
///
/// [`EventError::State`] saying why not.
pub fn can_publish(phase: EventPhase, ends_on: &str, today: &str) -> Result<(), EventError> {
    match phase {
        EventPhase::Draft if ends_on < today => Err(EventError::State(
            "The last day of this event has passed, so it cannot be published.",
        )),
        EventPhase::Draft => Ok(()),
        EventPhase::Cancelled => Err(EventError::State("A cancelled event cannot be published.")),
        _ => Err(EventError::State("This event is already published.")),
    }
}

/// Whether a published event may be called off.
///
/// ```
/// use domain_institution::events::{EventPhase, can_cancel};
///
/// assert!(can_cancel(EventPhase::Upcoming).is_ok() && can_cancel(EventPhase::Underway).is_ok());
/// assert!(can_cancel(EventPhase::Draft).is_err());
/// assert!(can_cancel(EventPhase::Ended).is_err());
/// assert!(can_cancel(EventPhase::Cancelled).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::State`] saying why not.
pub fn can_cancel(phase: EventPhase) -> Result<(), EventError> {
    match phase {
        EventPhase::Upcoming | EventPhase::Underway => Ok(()),
        EventPhase::Draft => Err(EventError::State(
            "A draft was never announced. Delete it instead.",
        )),
        EventPhase::Ended => Err(EventError::State(
            "An event that is over cannot be cancelled.",
        )),
        EventPhase::Cancelled => Err(EventError::State("This event is already cancelled.")),
    }
}

/// Whether an event may be deleted. A published event is cancelled, not deleted, so the people
/// registered are told and the record of it stays.
///
/// ```
/// use domain_institution::events::{EventPhase, can_delete};
///
/// assert!(can_delete(EventPhase::Draft).is_ok() && can_delete(EventPhase::Cancelled).is_ok());
/// assert!(can_delete(EventPhase::Upcoming).is_err());
/// assert!(can_delete(EventPhase::Ended).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::State`] for a published event.
pub fn can_delete(phase: EventPhase) -> Result<(), EventError> {
    match phase {
        EventPhase::Draft | EventPhase::Cancelled => Ok(()),
        _ => Err(EventError::State(
            "Cancel this event instead, so the people registered are told and the record stays.",
        )),
    }
}

/// Whether the capacity may be set to `new` while `registered` people hold a place.
///
/// ```
/// use domain_institution::events::check_capacity_change;
///
/// assert!(check_capacity_change(Some(30), 30).is_ok());
/// assert!(check_capacity_change(Some(10), 30).is_err());
/// assert!(check_capacity_change(None, 30).is_ok());
/// ```
///
/// # Errors
///
/// [`EventError::CapacityBelowRegistered`] when the new capacity is under the people holding a place.
pub fn check_capacity_change(new: Option<i32>, registered: i64) -> Result<(), EventError> {
    match new {
        Some(limit) if i64::from(limit) < registered => {
            Err(EventError::CapacityBelowRegistered { registered })
        }
        _ => Ok(()),
    }
}

/// The reason given for cancelling an event, tidied and checked.
///
/// ```
/// use domain_institution::events::check_reason;
///
/// assert_eq!(check_reason("  Heavy   rain ").as_deref(), Ok("Heavy rain"));
/// assert!(check_reason("   ").is_err());
/// assert!(check_reason(&"x".repeat(301)).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::ReasonMissing`] for none, [`EventError::TextTooLong`] for one over the limit.
pub fn check_reason(raw: &str) -> Result<String, EventError> {
    let reason = collapse_spaces(raw);
    if reason.is_empty() {
        return Err(EventError::ReasonMissing);
    }
    if reason.encode_utf16().count() > REASON_MAX {
        return Err(EventError::TextTooLong {
            what: "reason",
            max: REASON_MAX,
        });
    }
    Ok(reason)
}
