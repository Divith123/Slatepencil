//! The mark a student gets for a day.

/// The four marks, in the order the legacy lists them.
pub const STATUSES: [&str; 4] = ["present", "absent", "late", "leave"];

/// The mark named by `input`, exactly as written.
///
/// ```
/// use domain_academic::attendance::parse_status;
///
/// assert_eq!(parse_status("leave"), Some("leave"));
/// assert_eq!(parse_status("Present"), None);
/// ```
#[must_use]
pub fn parse_status(input: &str) -> Option<&'static str> {
    STATUSES.iter().copied().find(|status| *status == input)
}

/// How a mark reads in a sentence: `Present`, `On leave`.
///
/// ```
/// use domain_academic::attendance::status_label;
///
/// assert_eq!(status_label("leave"), "On leave");
/// ```
#[must_use]
pub fn status_label(status: &str) -> &'static str {
    match status {
        "present" => "Present",
        "absent" => "Absent",
        "late" => "Late",
        "leave" => "On leave",
        _ => "",
    }
}

/// How many days carry each mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Days present.
    pub present: i64,
    /// Days late.
    pub late: i64,
    /// Days absent.
    pub absent: i64,
    /// Days on leave.
    pub leave: i64,
}

impl Counts {
    /// Days with any mark.
    #[must_use]
    pub const fn marked(&self) -> i64 {
        self.present + self.late + self.absent + self.leave
    }
}

/// How much of the marked time a student was there, as a whole percentage (halves round up). Late
/// counts as there; leave counts as away, like absent, because the day was still missed. `None`
/// when no day has been marked, so a student nobody has marked yet is not shown as 0%.
///
/// ```
/// use domain_academic::attendance::{Counts, attendance_percent};
///
/// let c = |present, late, absent, leave| Counts { present, late, absent, leave };
/// assert_eq!(attendance_percent(&c(2, 0, 1, 0)), Some(67));
/// assert_eq!(attendance_percent(&c(1, 0, 1, 0)), Some(50));
/// assert_eq!(attendance_percent(&c(0, 0, 0, 0)), None);
/// ```
#[must_use]
pub fn attendance_percent(counts: &Counts) -> Option<i64> {
    let marked = counts.marked();
    // `Math.round` of a quotient rounds halves up; this is that in whole numbers.
    (marked != 0).then(|| (200 * (counts.present + counts.late) + marked).div_euclid(2 * marked))
}
