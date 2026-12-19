//! The roll of a night: what whoever is on duty records, and what the night shows for a resident.

use serde::Serialize;

/// What a person on duty records for a resident. Anything else a night can show is worked out.
pub const ROLL_MARKS: [&str; 2] = ["present", "absent"];

/// What a night shows for one resident: `waiting` is nobody having recorded them yet; `on_leave`
/// is an approved leave covering the night.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NightState {
    /// Recorded present.
    Present,
    /// Recorded absent.
    Absent,
    /// Away on an approved leave.
    OnLeave,
    /// Nobody has accounted for them yet.
    Waiting,
}

impl NightState {
    /// The word sent.
    ///
    /// ```
    /// use domain_campus::hostel::NightState;
    ///
    /// assert_eq!(NightState::OnLeave.as_str(), "on_leave");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Absent => "absent",
            Self::OnLeave => "on_leave",
            Self::Waiting => "waiting",
        }
    }
}

/// What a night shows for one resident. Whoever is on duty has the last word: a recorded mark
/// wins, then an approved leave, and otherwise nobody has accounted for them yet.
///
/// ```
/// use domain_campus::hostel::{NightState, night_state};
///
/// assert_eq!(night_state(Some("absent"), true), NightState::Absent);
/// assert_eq!(night_state(None, true), NightState::OnLeave);
/// assert_eq!(night_state(None, false), NightState::Waiting);
/// ```
#[must_use]
pub fn night_state(mark: Option<&str>, on_approved_leave: bool) -> NightState {
    match mark {
        Some("present") => NightState::Present,
        Some("absent") => NightState::Absent,
        _ if on_approved_leave => NightState::OnLeave,
        _ => NightState::Waiting,
    }
}

/// How a night's rows add up: the figures the person on duty reads first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightCounts {
    /// Recorded present.
    pub present: i64,
    /// Recorded absent.
    pub absent: i64,
    /// On an approved leave.
    pub on_leave: i64,
    /// Not yet accounted for.
    pub waiting: i64,
}

/// Counts a night's rows by how they stand.
///
/// ```
/// use domain_campus::hostel::{NightState, nights_counted};
///
/// let counts = nights_counted([NightState::Present, NightState::Waiting, NightState::Present]);
/// assert_eq!((counts.present, counts.waiting, counts.absent), (2, 1, 0));
/// ```
#[must_use]
pub fn nights_counted(states: impl IntoIterator<Item = NightState>) -> NightCounts {
    let mut counts = NightCounts::default();
    for state in states {
        match state {
            NightState::Present => counts.present += 1,
            NightState::Absent => counts.absent += 1,
            NightState::OnLeave => counts.on_leave += 1,
            NightState::Waiting => counts.waiting += 1,
        }
    }
    counts
}

/// Whether a resident still has to be dealt with tonight: nobody has accounted for them, or they
/// are absent.
///
/// ```
/// use domain_campus::hostel::{NightState, needs_attention};
///
/// assert!(needs_attention(NightState::Waiting) && needs_attention(NightState::Absent));
/// assert!(!needs_attention(NightState::OnLeave));
/// ```
#[must_use]
pub const fn needs_attention(state: NightState) -> bool {
    matches!(state, NightState::Waiting | NightState::Absent)
}
