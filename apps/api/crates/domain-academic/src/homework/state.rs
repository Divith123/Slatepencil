//! The state of one learner's work, and how a set of work adds up.

/// The four states, in the order the legacy lists them.
pub const HOMEWORK_STATES: [&str; 4] = ["assigned", "submitted", "returned", "excused"];

/// The state named by `input`, exactly as written.
///
/// ```
/// use domain_academic::homework::parse_state;
///
/// assert_eq!(parse_state("returned"), Some("returned"));
/// assert_eq!(parse_state("Returned"), None);
/// ```
#[must_use]
pub fn parse_state(input: &str) -> Option<&'static str> {
    HOMEWORK_STATES.iter().copied().find(|s| *s == input)
}

/// How a state reads in a sentence: `Returned`.
///
/// ```
/// use domain_academic::homework::state_label;
///
/// assert_eq!(state_label("excused"), "Excused");
/// ```
#[must_use]
pub fn state_label(state: &str) -> &'static str {
    match state {
        "assigned" => "Assigned",
        "submitted" => "Submitted",
        "returned" => "Returned",
        "excused" => "Excused",
        _ => "",
    }
}

/// How far one assignment's work has come, across everyone it reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    /// Learners the work reaches.
    pub students: i64,
    /// Work handed in and not yet returned.
    pub submitted: i64,
    /// Work returned.
    pub returned: i64,
    /// Handed in after the due day.
    pub late: i64,
    /// Not handed in and past due.
    pub missing: i64,
    /// Work that is not counted for the learner.
    pub excused: i64,
}

/// Whether a hand-in was after the due day. Late work is still work handed in.
///
/// ```
/// use domain_academic::homework::is_late_hand_in;
///
/// assert!(is_late_hand_in(Some("2026-02-05"), "2026-02-04"));
/// assert!(!is_late_hand_in(Some("2026-02-04"), "2026-02-04"));
/// assert!(!is_late_hand_in(None, "2026-02-04"));
/// ```
#[must_use]
pub fn is_late_hand_in(handed_on: Option<&str>, due_on: &str) -> bool {
    handed_on.is_some_and(|day| day > due_on)
}

/// Whether work still owed is past its due day. Excused work is never missing.
///
/// ```
/// use domain_academic::homework::is_missing_work;
///
/// assert!(is_missing_work("assigned", "2026-02-04", "2026-02-05"));
/// assert!(!is_missing_work("excused", "2026-02-04", "2026-02-05"));
/// assert!(!is_missing_work("assigned", "2026-02-05", "2026-02-05"));
/// ```
#[must_use]
pub fn is_missing_work(state: &str, due_on: &str, today: &str) -> bool {
    state == "assigned" && due_on < today
}

/// How much of the work has come in: handed in or returned, of those not excused, as a whole
/// percentage rounded down, computed in floating point in the legacy's order of operations
/// (`Math.floor(done / owed * 100)`). `None` when nothing is owed.
///
/// ```
/// use domain_academic::homework::{Progress, completion_of};
///
/// let p = Progress { students: 10, submitted: 3, returned: 2, late: 0, missing: 0, excused: 0 };
/// assert_eq!(completion_of(&p), Some(50));
/// assert_eq!(completion_of(&Progress { students: 2, excused: 2, ..Progress::default() }), None);
/// ```
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // counts are small
pub fn completion_of(progress: &Progress) -> Option<i64> {
    let owed = progress.students - progress.excused;
    (owed != 0).then(|| {
        (((progress.submitted + progress.returned) as f64 / owed as f64) * 100.0).floor() as i64
    })
}

/// Whether moving a submission from `from` to `to` is another hand-in cycle: a first hand-in, a
/// re-submission after a return, or work taken up again after an excuse. Correcting a row in the
/// state it is already in, or returning work just handed in, is the same cycle.
///
/// ```
/// use domain_academic::homework::bumps_turn;
///
/// assert!(bumps_turn("assigned", "submitted"));
/// assert!(bumps_turn("returned", "submitted"));
/// assert!(!bumps_turn("submitted", "returned"));
/// assert!(!bumps_turn("submitted", "submitted"));
/// ```
#[must_use]
pub fn bumps_turn(from: &str, to: &str) -> bool {
    matches!(to, "submitted" | "returned") && from != "submitted" && from != to
}
