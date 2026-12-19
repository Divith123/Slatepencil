//! How far a set of topics is taught, against today.

use std::{collections::HashSet, hash::BuildHasher};

/// How far a set of topics is taught.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    /// Topics in the plan.
    pub total: i64,
    /// Topics covered.
    pub covered: i64,
    /// Past their planned day and not covered yet.
    pub behind: i64,
    /// Planned by today: those whose day has come, covered or not.
    pub due: i64,
}

/// Nothing planned, nothing taught.
pub const NO_PROGRESS: Progress = Progress {
    total: 0,
    covered: 0,
    behind: 0,
    due: 0,
};

/// Where a section stands: of the topics in the plan, how many it covered, how many were due by
/// today and how many of those it has not reached. Coverage of a topic no longer in the plan is not
/// counted. A topic is `(lineage, planned_by)`.
///
/// ```
/// use std::{collections::HashSet, hash::BuildHasher};
/// use domain_academic::curriculum::progress_of;
///
/// let covered: HashSet<&str> = HashSet::from(["a"]);
/// let p = progress_of(&[("a", Some("2026-01-01")), ("b", Some("2026-01-02"))], &covered, "2026-02-01");
/// assert_eq!((p.covered, p.behind, p.due), (1, 1, 2));
/// ```
#[must_use]
pub fn progress_of<S: BuildHasher>(
    topics: &[(&str, Option<&str>)],
    covered: &HashSet<&str, S>,
    today: &str,
) -> Progress {
    let mut progress = Progress {
        total: i64::try_from(topics.len()).unwrap_or(i64::MAX),
        ..Progress::default()
    };
    for (lineage, planned_by) in topics {
        let is_covered = covered.contains(lineage);
        let is_due = planned_by.is_some_and(|day| day < today);
        progress.covered += i64::from(is_covered);
        progress.due += i64::from(is_due);
        progress.behind += i64::from(is_due && !is_covered);
    }
    progress
}

/// The progress of several sections taken together, as the list shows one syllabus.
///
/// ```
/// use domain_academic::curriculum::{Progress, sum_progress};
///
/// let p = Progress { total: 2, covered: 1, behind: 0, due: 1 };
/// assert_eq!(sum_progress(&[p, p]).total, 4);
/// ```
#[must_use]
pub fn sum_progress(list: &[Progress]) -> Progress {
    list.iter().fold(NO_PROGRESS, |sum, one| Progress {
        total: sum.total + one.total,
        covered: sum.covered + one.covered,
        behind: sum.behind + one.behind,
        due: sum.due + one.due,
    })
}

/// A whole percentage, rounded down, so 99.6% never reads as finished. Computed in floating point
/// as the legacy does (`Math.floor(part / whole * 100)`), so the rare quotient that falls just
/// under a whole number (`0.57 * 100` is `56.99999999999999`) rounds down here as it does there.
///
/// ```
/// use domain_academic::curriculum::percent_of;
///
/// assert_eq!(percent_of(249, 250), 99);
/// assert_eq!(percent_of(1, 0), 0);
/// ```
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // counts are small
pub fn percent_of(part: i64, whole: i64) -> i64 {
    if whole == 0 {
        0
    } else {
        ((part as f64 / whole as f64) * 100.0).floor() as i64
    }
}
