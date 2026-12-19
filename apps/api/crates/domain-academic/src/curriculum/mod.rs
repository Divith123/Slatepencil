//! Academic planning: how far a syllabus is taught and what a plan may hold.
//!
//! ```
//! use std::collections::HashSet;
//! use domain_academic::curriculum::progress_of;
//!
//! let topics = [("a", Some("2026-02-01")), ("b", None)];
//! let covered: HashSet<&str> = HashSet::from(["a"]);
//! let progress = progress_of(&topics, &covered, "2026-03-01");
//! assert_eq!((progress.total, progress.covered, progress.behind, progress.due), (2, 1, 0, 1));
//! ```

mod plan;
mod progress;

pub use plan::{SYLLABUS_LIMITS, SyllabusLimits, TopicInput, UnitInput, plan_problems};
pub use progress::{NO_PROGRESS, Progress, percent_of, progress_of, sum_progress};
