//! The attendance rules: what a mark can be, how a save is read and compared with what stood, and
//! which days are school days.
//!
//! ```
//! use domain_academic::attendance::{Counts, attendance_percent, parse_status};
//!
//! assert_eq!(parse_status("late"), Some("late"));
//! let counts = Counts { present: 8, late: 1, absent: 1, leave: 0 };
//! assert_eq!(attendance_percent(&counts), Some(90));
//! ```

mod marks;
mod school_days;
mod status;

pub use marks::{
    Mark, MarkChange, Prior, SaveOptions, Split, describe_change, diff_marks, parse_marks,
    save_options, split_marks,
};
pub use school_days::is_working_day;
pub use status::{Counts, STATUSES, attendance_percent, parse_status, status_label};
