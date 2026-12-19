//! The hostel: what a night's roll can say, when a leave covers a night, and what makes a leave
//! fit to save. Dates are `YYYY-MM-DD` days in the institution's own time zone, so comparing them
//! as text is comparing them in order.

mod leave;
mod limits;
mod roll;
#[cfg(test)]
mod tests;

pub use leave::{
    LEAVE_DECISIONS, LEAVE_STATUSES, away_on, can_cancel, can_decide, leave_nights, leave_problems,
};
pub use limits::{HOSTEL_LIMITS, HostelLimits};
pub use roll::{NightCounts, NightState, ROLL_MARKS, needs_attention, night_state, nights_counted};
