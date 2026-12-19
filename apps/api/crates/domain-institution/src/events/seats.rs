//! Who may take a place at an event, and how places and the waiting list are given out.

use super::{error::EventError, event::EventPhase};

/// Who is being registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registrant {
    /// A learner, by their one record.
    Student,
    /// A member of staff, by their one record.
    Staff,
}

/// Whether the event is for this kind of person.
///
/// ```
/// use domain_institution::events::{Registrant, audience_admits};
///
/// assert!(audience_admits("everyone", Registrant::Staff).is_ok());
/// assert!(audience_admits("students", Registrant::Student).is_ok());
/// assert!(audience_admits("students", Registrant::Staff).is_err());
/// assert!(audience_admits("staff", Registrant::Student).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::NotForThem`] naming who the event is for.
pub fn audience_admits(audience: &str, who: Registrant) -> Result<(), EventError> {
    match (audience, who) {
        ("students", Registrant::Staff) => Err(EventError::NotForThem(
            "This event is for {person.many} only.",
        )),
        ("staff", Registrant::Student) => {
            Err(EventError::NotForThem("This event is for staff only."))
        }
        _ => Ok(()),
    }
}

/// Whether anyone may register for an event in this phase on `today`.
///
/// ```
/// use domain_institution::events::{EventPhase, can_register};
///
/// assert!(can_register(EventPhase::Upcoming, Some("2026-12-01"), "2026-12-05", "2026-12-01").is_ok());
/// assert!(can_register(EventPhase::Upcoming, Some("2026-12-01"), "2026-12-05", "2026-12-02").is_err());
/// assert!(can_register(EventPhase::Draft, None, "2026-12-05", "2026-12-01").is_err());
/// assert!(can_register(EventPhase::Cancelled, None, "2026-12-05", "2026-12-01").is_err());
/// assert!(can_register(EventPhase::Ended, None, "2026-12-05", "2026-12-06").is_err());
/// ```
///
/// # Errors
///
/// [`EventError::State`] saying why not.
pub fn can_register(
    phase: EventPhase,
    closes_on: Option<&str>,
    ends_on: &str,
    today: &str,
) -> Result<(), EventError> {
    match phase {
        EventPhase::Draft => Err(EventError::State("This event is not published yet.")),
        EventPhase::Cancelled => Err(EventError::State("This event was cancelled.")),
        EventPhase::Ended => Err(EventError::State("This event is over.")),
        EventPhase::Upcoming | EventPhase::Underway => {
            if ends_on < today {
                return Err(EventError::State("This event is over."));
            }
            match closes_on {
                Some(day) if day < today => {
                    Err(EventError::State("Registration for this event has closed."))
                }
                _ => Ok(()),
            }
        }
    }
}

/// Whether people may be marked present at an event in this phase.
///
/// ```
/// use domain_institution::events::{EventPhase, can_check_in};
///
/// assert!(can_check_in(EventPhase::Underway).is_ok());
/// assert!(can_check_in(EventPhase::Ended).is_ok());
/// assert!(can_check_in(EventPhase::Upcoming).is_err());
/// assert!(can_check_in(EventPhase::Cancelled).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::State`] saying why not.
pub fn can_check_in(phase: EventPhase) -> Result<(), EventError> {
    match phase {
        EventPhase::Underway | EventPhase::Ended => Ok(()),
        EventPhase::Upcoming => Err(EventError::State(
            "Mark people present once the event has started.",
        )),
        EventPhase::Draft => Err(EventError::State("This event is not published yet.")),
        EventPhase::Cancelled => Err(EventError::State("This event was cancelled.")),
    }
}

/// What a new registration gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A place.
    Registered,
    /// A spot on the waiting list: every place is taken.
    Waitlisted,
}

impl Place {
    /// The word stored and sent.
    ///
    /// ```
    /// use domain_institution::events::Place;
    ///
    /// assert_eq!(Place::Waitlisted.as_str(), "waitlisted");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Registered => "registered",
            Self::Waitlisted => "waitlisted",
        }
    }
}

/// What the next person to register gets, given how many hold a place now.
///
/// ```
/// use domain_institution::events::{Place, place};
///
/// assert_eq!(place(None, 5_000), Place::Registered);
/// assert_eq!(place(Some(30), 29), Place::Registered);
/// assert_eq!(place(Some(30), 30), Place::Waitlisted);
/// assert_eq!(place(Some(30), 31), Place::Waitlisted);
/// ```
#[must_use]
pub fn place(capacity: Option<i32>, registered: i64) -> Place {
    match capacity {
        Some(limit) if registered >= i64::from(limit) => Place::Waitlisted,
        _ => Place::Registered,
    }
}

/// How many people on the waiting list should now be given a place, because places were freed or
/// the capacity grew. Never more than the people waiting, and the earliest to wait go first.
///
/// ```
/// use domain_institution::events::freed_places;
///
/// assert_eq!(freed_places(Some(30), 29, 5), 1);
/// assert_eq!(freed_places(Some(30), 25, 2), 2);
/// assert_eq!(freed_places(Some(30), 30, 4), 0);
/// assert_eq!(freed_places(Some(30), 31, 4), 0);
/// assert_eq!(freed_places(None, 10, 3), 3);
/// assert_eq!(freed_places(Some(30), 5, 0), 0);
/// ```
#[must_use]
pub fn freed_places(capacity: Option<i32>, registered: i64, waitlisted: i64) -> i64 {
    match capacity {
        None => waitlisted.max(0),
        Some(limit) => (i64::from(limit) - registered).clamp(0, waitlisted.max(0)),
    }
}
