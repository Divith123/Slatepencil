//! The timetable's rules: which days lessons are held, how the school day is cut into periods,
//! when two periods share time and which rooms are booked twice.
//!
//! ```
//! use domain_academic::timetable::{DayPlan, plan_day, teaching_days};
//!
//! assert_eq!(teaching_days(&["sat", "mon"]), ["mon", "sat"]);
//! let day = plan_day(&DayPlan { start: "08:00".into(), lesson_minutes: 40, lessons: 2, break_after: None, break_minutes: None });
//! assert_eq!(day.map(|d| d.len()), Some(2));
//! ```

mod clashes;
mod days;
mod periods;
mod time;

pub use clashes::{RoomClash, RoomUse, room_clashes};
pub use days::{WEEK_DAY_IDS, day_index, parse_day, parse_iso_date, teaching_days, week_day_of};
pub use periods::{
    PERIOD_NAME_MAX, PeriodChanges, PeriodFields, PeriodInput, Sent, lay_out_day, settle_period,
};
pub use time::{
    DayPlan, GeneratedPeriod, Span, from_minutes, overlaps, parse_time, plan_day, to_minutes,
};
