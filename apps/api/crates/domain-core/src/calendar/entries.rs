//! The vocabulary of the calendar as it crosses the API.

use serde::{Deserialize, Serialize};

/// What an entry the school writes is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CalendarEntryType {
    /// A holiday: closes the school.
    Holiday,
    /// An exam.
    Exam,
    /// An event.
    Event,
    /// A vacation: closes the school.
    Vacation,
    /// A meeting.
    Meeting,
    /// A closure: closes the school.
    Closure,
}

/// Entry types that close the school: they mark days off and are for everyone.
pub const DAY_OFF_TYPES: [CalendarEntryType; 3] = [
    CalendarEntryType::Holiday,
    CalendarEntryType::Vacation,
    CalendarEntryType::Closure,
];

/// Whether an entry type closes the school.
///
/// ```
/// use domain_core::calendar::{is_day_off, CalendarEntryType};
///
/// assert!(is_day_off(CalendarEntryType::Holiday));
/// assert!(!is_day_off(CalendarEntryType::Exam));
/// ```
#[must_use]
pub fn is_day_off(kind: CalendarEntryType) -> bool {
    DAY_OFF_TYPES.contains(&kind)
}

/// Who an entry is for. Holidays, vacations and closures are always for everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CalendarAudience {
    /// Everybody in the institution.
    Everyone,
    /// Staff only.
    Staff,
}

/// Where an item on the calendar comes from: the school's own entries, or another module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CalendarLayer {
    /// The school's own entries.
    School,
    /// Terms.
    Terms,
    /// Exam papers.
    Exams,
    /// Fee due dates.
    Fees,
    /// Tasks.
    Tasks,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_holidays_vacations_and_closures_close_the_school() {
        for kind in [
            CalendarEntryType::Holiday,
            CalendarEntryType::Vacation,
            CalendarEntryType::Closure,
        ] {
            assert!(is_day_off(kind));
        }
        for kind in [
            CalendarEntryType::Exam,
            CalendarEntryType::Event,
            CalendarEntryType::Meeting,
        ] {
            assert!(!is_day_off(kind));
        }
    }

    #[test]
    fn the_wire_names_are_lowercase() {
        assert_eq!(
            serde_json::to_string(&CalendarEntryType::Vacation).unwrap(),
            "\"vacation\""
        );
        assert_eq!(
            serde_json::to_string(&CalendarAudience::Staff).unwrap(),
            "\"staff\""
        );
        assert_eq!(
            serde_json::to_string(&CalendarLayer::Terms).unwrap(),
            "\"terms\""
        );
    }
}
