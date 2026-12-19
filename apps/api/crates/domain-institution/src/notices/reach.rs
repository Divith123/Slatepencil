//! How many people a notice is addressed to.

use std::collections::HashMap;

/// The head counts a notice's reach is worked out from.
#[derive(Debug, Clone, Default)]
pub struct ReachCounts {
    /// Members of the team (everyone who is not a parent).
    pub members: i64,
    /// Guardians of active students.
    pub guardians: i64,
    /// Guardians of active students, by class.
    pub guardians_by_class: HashMap<String, i64>,
}

/// How many people a notice is addressed to.
///
/// ```
/// use domain_institution::notices::{ReachCounts, reach_of};
///
/// let counts = ReachCounts {
///     members: 4,
///     guardians: 30,
///     guardians_by_class: [("c1".to_owned(), 12), ("c2".to_owned(), 18)].into(),
/// };
/// assert_eq!(reach_of("staff", true, &[], &counts), 4);
/// assert_eq!(reach_of("guardians", false, &["c2"], &counts), 18);
/// assert_eq!(reach_of("all", false, &["c1"], &counts), 16);
/// ```
#[must_use]
pub fn reach_of(
    audience: &str,
    all_classes: bool,
    class_ids: &[&str],
    counts: &ReachCounts,
) -> i64 {
    let staff = if audience == "guardians" {
        0
    } else {
        counts.members
    };
    if audience == "staff" {
        return staff;
    }
    let guardians = if all_classes {
        counts.guardians
    } else {
        class_ids
            .iter()
            .map(|id| counts.guardians_by_class.get(*id).copied().unwrap_or(0))
            .sum()
    };
    staff + guardians
}
