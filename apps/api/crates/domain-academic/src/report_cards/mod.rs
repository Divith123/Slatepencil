//! Report cards: the figure beside a student in a group's overview and the days a card's attendance
//! runs over.
//!
//! ```
//! use domain_academic::report_cards::attendance_end;
//!
//! assert_eq!(attendance_end("2026-03-31", "2026-02-10"), "2026-02-10");
//! ```

use crate::exams::{ChildExamResult, overall_of};

/// The longest remark a teacher or the head writes on a card.
pub const REMARK_MAX: usize = 600;

/// The percentage shown beside a student in the overview: the share over all their finished exams
/// when there are at least two, otherwise that of the earliest finished one, otherwise nothing.
/// `entries` are earliest first.
///
/// ```
/// use domain_academic::report_cards::card_percent;
///
/// assert_eq!(card_percent(&[]), None);
/// ```
#[must_use]
pub fn card_percent(entries: &[ChildExamResult]) -> Option<f64> {
    overall_of(entries)
        .map(|overall| overall.percent)
        .or_else(|| {
            entries
                .iter()
                .find(|entry| entry.passed.is_some())
                .map(|entry| entry.percent)
        })
}

/// The last day a card's attendance counts: the end of the term or year, or today if that has not
/// come yet (`YYYY-MM-DD` text, compared as text).
///
/// ```
/// use domain_academic::report_cards::attendance_end;
///
/// assert_eq!(attendance_end("2026-03-31", "2026-04-02"), "2026-03-31");
/// ```
#[must_use]
pub fn attendance_end<'a>(period_end: &'a str, today: &'a str) -> &'a str {
    if period_end <= today {
        period_end
    } else {
        today
    }
}
