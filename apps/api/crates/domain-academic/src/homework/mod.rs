//! Homework: the state of each learner's work, what a mark may do to it and how far an assignment's
//! work has come.
//!
//! Whether work is late or missing is never stored; it is derived from the due day at read time.
//!
//! ```
//! use domain_academic::homework::{is_late_hand_in, is_missing_work};
//!
//! assert!(is_late_hand_in(Some("2026-02-05"), "2026-02-04"));
//! assert!(is_missing_work("assigned", "2026-02-04", "2026-02-05"));
//! ```

mod marks;
mod state;

pub use marks::{
    HandedOn, MarkInput, MarkPatch, MarkState, Submission, apply_mark, homework_mark_problems,
};
pub use state::{
    HOMEWORK_STATES, Progress, bumps_turn, completion_of, is_late_hand_in, is_missing_work,
    parse_state, state_label,
};
