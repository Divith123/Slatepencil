//! Why a request about an event or a club is refused, in the words the person is told.

use thiserror::Error;

/// Whether a refusal is a mistake in what was sent or a clash with how things stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The request itself is wrong: 400.
    Invalid,
    /// The request is fine but the event is not in a state for it: 409.
    Conflict,
}

/// A refusal, with the sentence a form shows.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EventError {
    /// No title.
    #[error("Give the event a title.")]
    TitleMissing,
    /// A title over the limit.
    #[error("Keep the title under {max} characters.")]
    TitleTooLong {
        /// The most characters.
        max: usize,
    },
    /// Text over the limit; `what` names it ("description", "venue").
    #[error("Keep the {what} under {max} characters.")]
    TextTooLong {
        /// Which text.
        what: &'static str,
        /// The most characters.
        max: usize,
    },
    /// Something other than `event` or `competition`.
    #[error("Choose whether this is an event or a competition.")]
    KindUnknown,
    /// Something other than the audiences.
    #[error("Choose who the event is for.")]
    AudienceUnknown,
    /// A day that does not exist; `what` names it ("start", "last day").
    #[error("Choose a real day for the {what}.")]
    DayNotReal {
        /// Which day.
        what: &'static str,
    },
    /// The last day before the first.
    #[error("The event cannot end before it starts.")]
    EndsBeforeStart,
    /// A time that is not `HH:MM`.
    #[error("Give times as hours and minutes, like 14:30.")]
    TimeNotReal,
    /// An end time given without a start.
    #[error("Give a start time as well as an end time.")]
    EndWithoutStart,
    /// On a single day, an end time at or before the start time.
    #[error("The event cannot end before it starts.")]
    EndsBeforeStartTime,
    /// A capacity that is not a positive whole number within the limit.
    #[error("Capacity must be a whole number from 1 to {max}.")]
    CapacityNotValid {
        /// The most places.
        max: i32,
    },
    /// Lowering the capacity under the people already holding a place.
    #[error("{registered} already hold a place, so capacity cannot be lower than that.")]
    CapacityBelowRegistered {
        /// How many hold a place now.
        registered: i64,
    },
    /// Registration closing after the event is over.
    #[error("Registration must close on or before the last day of the event.")]
    ClosesAfterEnd,
    /// Cancelling without saying why.
    #[error("Say why the event is cancelled.")]
    ReasonMissing,
    /// Publishing something already published, or editing what is over.
    #[error("{0}")]
    State(&'static str),
    /// A club name that is empty.
    #[error("Give the club a name.")]
    ClubNameMissing,
    /// A club role other than the roles.
    #[error("Choose a role for the member.")]
    ClubRoleUnknown,
    /// A person of a kind the event is not for.
    #[error("{0}")]
    NotForThem(&'static str),
}

impl EventError {
    /// Whether this is a mistake in the request or a clash with the event's state.
    ///
    /// ```
    /// use domain_institution::events::{EventError, Refusal};
    ///
    /// assert_eq!(EventError::TitleMissing.kind(), Refusal::Invalid);
    /// assert_eq!(EventError::State("The event is over.").kind(), Refusal::Conflict);
    /// ```
    #[must_use]
    pub const fn kind(&self) -> Refusal {
        match self {
            Self::CapacityBelowRegistered { .. } | Self::State(_) | Self::NotForThem(_) => {
                Refusal::Conflict
            }
            _ => Refusal::Invalid,
        }
    }

    /// A stable code for a conflict, so a screen can act on it without reading the sentence.
    ///
    /// ```
    /// use domain_institution::events::EventError;
    ///
    /// assert_eq!(EventError::State("x").code(), "event-state");
    /// assert_eq!(EventError::CapacityBelowRegistered { registered: 3 }.code(), "capacity-below-registered");
    /// assert_eq!(EventError::TitleMissing.code(), "invalid");
    /// ```
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::CapacityBelowRegistered { .. } => "capacity-below-registered",
            Self::State(_) => "event-state",
            Self::NotForThem(_) => "not-for-them",
            _ => "invalid",
        }
    }
}
