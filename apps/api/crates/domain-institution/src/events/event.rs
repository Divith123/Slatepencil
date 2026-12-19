//! The fields of an event and the phase it is in.

use domain_core::{
    calendar::{is_clock, is_day},
    text::collapse_spaces,
};

use super::error::EventError;

/// The longest title, in UTF-16 units.
pub const TITLE_MAX: usize = 120;
/// The longest description, in UTF-16 units.
pub const DESCRIPTION_MAX: usize = 5000;
/// The longest venue, in UTF-16 units.
pub const VENUE_MAX: usize = 120;
/// The longest reason given for cancelling, in UTF-16 units.
pub const REASON_MAX: usize = 300;
/// The most places an event may offer.
pub const CAPACITY_MAX: i32 = 100_000;
/// What an event may be.
pub const KINDS: [&str; 2] = ["event", "competition"];
/// Who an event is for.
pub const AUDIENCES: [&str; 3] = ["everyone", "students", "staff"];

/// The fields a person sets on an event. Days are `YYYY-MM-DD`, times `HH:MM`, both in the
/// institution's own calendar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventFields {
    /// What it is called.
    pub title: String,
    /// `event` or `competition`.
    pub kind: String,
    /// What happens, in more words.
    pub description: String,
    /// Where.
    pub venue: String,
    /// `everyone`, `students` or `staff`.
    pub audience: String,
    /// The first day.
    pub starts_on: String,
    /// The last day.
    pub ends_on: String,
    /// When it starts that day.
    pub start_time: Option<String>,
    /// When it ends.
    pub end_time: Option<String>,
    /// The places on offer; none means no limit.
    pub capacity: Option<i32>,
    /// The last day to register; none means until it ends.
    pub closes_on: Option<String>,
}

fn too_long(text: &str, max: usize) -> bool {
    text.encode_utf16().count() > max
}

/// Reads a capacity: none for no limit, otherwise a whole number from 1 to [`CAPACITY_MAX`].
///
/// ```
/// use domain_institution::events::check_capacity;
///
/// assert_eq!(check_capacity(None), Ok(None));
/// assert_eq!(check_capacity(Some(40)), Ok(Some(40)));
/// assert!(check_capacity(Some(0)).is_err() && check_capacity(Some(-3)).is_err());
/// assert!(check_capacity(Some(100_001)).is_err());
/// ```
///
/// # Errors
///
/// [`EventError::CapacityNotValid`] for zero, a negative number or more than the limit.
pub fn check_capacity(raw: Option<i64>) -> Result<Option<i32>, EventError> {
    let Some(places) = raw else {
        return Ok(None);
    };
    i32::try_from(places)
        .ok()
        .filter(|p| (1..=CAPACITY_MAX).contains(p))
        .map(Some)
        .ok_or(EventError::CapacityNotValid { max: CAPACITY_MAX })
}

fn optional_clock(value: Option<&str>) -> Result<Option<String>, EventError> {
    match value.map(str::trim).filter(|t| !t.is_empty()) {
        None => Ok(None),
        Some(t) if is_clock(t) => Ok(Some(t.to_owned())),
        Some(_) => Err(EventError::TimeNotReal),
    }
}

/// Cleans the words of an event and checks every field against the others. The input is the whole
/// event as it will stand, so a change is merged into the stored event before it comes here.
///
/// ```
/// use domain_institution::events::{EventFields, check_event};
///
/// let fields = EventFields {
///     title: "  Sports   day ".into(),
///     kind: "event".into(),
///     audience: "everyone".into(),
///     starts_on: "2026-12-05".into(),
///     ends_on: "2026-12-05".into(),
///     start_time: Some("09:00".into()),
///     end_time: Some("15:30".into()),
///     capacity: Some(200),
///     ..EventFields::default()
/// };
/// let kept = check_event(fields.clone()).unwrap();
/// assert_eq!(kept.title, "Sports day");
///
/// let backwards = EventFields { ends_on: "2026-12-04".into(), ..fields.clone() };
/// assert!(check_event(backwards).is_err());
/// let late_close = EventFields { closes_on: Some("2026-12-06".into()), ..fields };
/// assert!(check_event(late_close).is_err());
/// ```
///
/// # Errors
///
/// The first thing wrong, in the order a form lists the fields.
pub fn check_event(raw: EventFields) -> Result<EventFields, EventError> {
    let title = collapse_spaces(&raw.title);
    if title.is_empty() {
        return Err(EventError::TitleMissing);
    }
    if too_long(&title, TITLE_MAX) {
        return Err(EventError::TitleTooLong { max: TITLE_MAX });
    }
    if !KINDS.contains(&raw.kind.as_str()) {
        return Err(EventError::KindUnknown);
    }
    let description = raw.description.trim().to_owned();
    if too_long(&description, DESCRIPTION_MAX) {
        return Err(EventError::TextTooLong {
            what: "description",
            max: DESCRIPTION_MAX,
        });
    }
    let venue = collapse_spaces(&raw.venue);
    if too_long(&venue, VENUE_MAX) {
        return Err(EventError::TextTooLong {
            what: "venue",
            max: VENUE_MAX,
        });
    }
    if !AUDIENCES.contains(&raw.audience.as_str()) {
        return Err(EventError::AudienceUnknown);
    }
    if !is_day(&raw.starts_on) {
        return Err(EventError::DayNotReal { what: "start" });
    }
    if !is_day(&raw.ends_on) {
        return Err(EventError::DayNotReal { what: "last day" });
    }
    if raw.ends_on < raw.starts_on {
        return Err(EventError::EndsBeforeStart);
    }
    let start_time = optional_clock(raw.start_time.as_deref())?;
    let end_time = optional_clock(raw.end_time.as_deref())?;
    match (&start_time, &end_time) {
        (None, Some(_)) => return Err(EventError::EndWithoutStart),
        (Some(start), Some(end)) if raw.starts_on == raw.ends_on && end <= start => {
            return Err(EventError::EndsBeforeStartTime);
        }
        _ => {}
    }
    let closes_on = raw
        .closes_on
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty());
    if let Some(day) = closes_on {
        if !is_day(day) {
            return Err(EventError::DayNotReal {
                what: "last day to register",
            });
        }
        if day > raw.ends_on.as_str() {
            return Err(EventError::ClosesAfterEnd);
        }
    }
    Ok(EventFields {
        title,
        kind: raw.kind,
        description,
        venue,
        audience: raw.audience,
        starts_on: raw.starts_on,
        ends_on: raw.ends_on,
        start_time,
        end_time,
        capacity: raw.capacity,
        closes_on: closes_on.map(str::to_owned),
    })
}

/// Where an event stands on a given day. Stored is only whether it is a draft, published or
/// cancelled; whether it is coming, under way or over follows from its days, so correcting a day
/// re-derives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventPhase {
    /// Not published.
    Draft,
    /// Published, and its first day has not come.
    Upcoming,
    /// Published, and today is one of its days.
    Underway,
    /// Published, and its last day has passed.
    Ended,
    /// Called off.
    Cancelled,
}

impl EventPhase {
    /// The word the wire uses.
    ///
    /// ```
    /// use domain_institution::events::EventPhase;
    ///
    /// assert_eq!(EventPhase::Underway.as_str(), "underway");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Upcoming => "upcoming",
            Self::Underway => "underway",
            Self::Ended => "ended",
            Self::Cancelled => "cancelled",
        }
    }
}

/// The phase of an event with this stored `status` on `today`.
///
/// ```
/// use domain_institution::events::{EventPhase, phase_of};
///
/// assert_eq!(phase_of("draft", "2026-12-05", "2026-12-05", "2026-12-06"), EventPhase::Draft);
/// assert_eq!(phase_of("published", "2026-12-05", "2026-12-06", "2026-12-04"), EventPhase::Upcoming);
/// assert_eq!(phase_of("published", "2026-12-05", "2026-12-06", "2026-12-06"), EventPhase::Underway);
/// assert_eq!(phase_of("published", "2026-12-05", "2026-12-06", "2026-12-07"), EventPhase::Ended);
/// assert_eq!(phase_of("cancelled", "2026-12-05", "2026-12-06", "2026-12-04"), EventPhase::Cancelled);
/// ```
#[must_use]
pub fn phase_of(status: &str, starts_on: &str, ends_on: &str, today: &str) -> EventPhase {
    match status {
        "cancelled" => EventPhase::Cancelled,
        "published" if ends_on < today => EventPhase::Ended,
        "published" if starts_on > today => EventPhase::Upcoming,
        "published" => EventPhase::Underway,
        _ => EventPhase::Draft,
    }
}
