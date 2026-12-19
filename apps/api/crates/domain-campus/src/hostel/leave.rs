//! A resident's leave: the nights it covers, where it stands and what stops it being saved.

use domain_core::calendar::{days_between, is_day};

use super::HOSTEL_LIMITS;

/// Where a leave can stand.
pub const LEAVE_STATUSES: [&str; 4] = ["requested", "approved", "rejected", "cancelled"];

/// What can be decided about a leave that is waiting.
pub const LEAVE_DECISIONS: [&str; 2] = ["approve", "reject"];

/// How many nights a leave covers: from `leaves_on` up to, but not including, `returns_on`.
///
/// ```
/// use domain_campus::hostel::leave_nights;
///
/// assert_eq!(leave_nights("2026-11-06", "2026-11-09"), 3);
/// assert_eq!(leave_nights("2026-02-27", "2026-03-02"), 3);
/// ```
#[must_use]
pub fn leave_nights(leaves_on: &str, returns_on: &str) -> i64 {
    days_between(leaves_on, returns_on).unwrap_or(0)
}

/// Whether the resident sleeps away on this night under the leave: they are back on `returns_on`.
///
/// ```
/// use domain_campus::hostel::away_on;
///
/// assert!(away_on("2026-11-06", "2026-11-09", "2026-11-08"));
/// assert!(!away_on("2026-11-06", "2026-11-09", "2026-11-09"));
/// ```
#[must_use]
pub fn away_on(leaves_on: &str, returns_on: &str, night: &str) -> bool {
    leaves_on <= night && night < returns_on
}

/// Whether a leave can still be decided: only one that is waiting.
///
/// ```
/// use domain_campus::hostel::can_decide;
///
/// assert!(can_decide("requested") && !can_decide("approved"));
/// ```
#[must_use]
pub fn can_decide(status: &str) -> bool {
    status == "requested"
}

/// Whether a leave can still be called off: one that is waiting or approved.
///
/// ```
/// use domain_campus::hostel::can_cancel;
///
/// assert!(can_cancel("requested") && can_cancel("approved") && !can_cancel("rejected"));
/// ```
#[must_use]
pub fn can_cancel(status: &str) -> bool {
    status == "requested" || status == "approved"
}

/// What stops a leave from being saved, in words for the person filling it in.
///
/// ```
/// use domain_campus::hostel::leave_problems;
///
/// assert!(leave_problems("2026-11-07", "2026-11-09", "2026-11-06").is_empty());
/// assert_eq!(
///     leave_problems("2026-11-05", "2026-11-09", "2026-11-06"),
///     ["A leave cannot start in the past."]
/// );
/// assert_eq!(
///     leave_problems("2026-11-07", "2026-11-07", "2026-11-06"),
///     ["They must be back after the day they leave."]
/// );
/// ```
#[must_use]
pub fn leave_problems(leaves_on: &str, returns_on: &str, today: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if !is_day(leaves_on) {
        problems.push("Choose the day they leave.".to_owned());
    }
    if !is_day(returns_on) {
        problems.push("Choose the day they are back.".to_owned());
    }
    if !problems.is_empty() {
        return problems;
    }
    if leaves_on < today {
        problems.push("A leave cannot start in the past.".to_owned());
    }
    if returns_on <= leaves_on {
        problems.push("They must be back after the day they leave.".to_owned());
    } else if leave_nights(leaves_on, returns_on) > HOSTEL_LIMITS.leave_max_nights {
        problems.push(format!(
            "A leave can be at most {} nights.",
            HOSTEL_LIMITS.leave_max_nights
        ));
    }
    problems
}
