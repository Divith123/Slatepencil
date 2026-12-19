//! The calendar rules every module shares: real days, weekdays as a mask, time windows and the
//! way an institution writes a date.
//!
//! Days are `YYYY-MM-DD` and times `HH:MM`, both at the institution, so comparing them as text
//! compares them in order. Nothing here reads a clock: every rule is given the moment it is
//! asked about.
//!
//! ```
//! use domain_core::calendar::{covers_moment, is_day, Moment, TimeWindow};
//!
//! assert!(is_day("2028-02-29"));
//! assert!(!is_day("2026-02-29"));
//!
//! let window = TimeWindow { weekdays: Some(0b0111110), from_time: Some("14:00".into()), ..TimeWindow::default() };
//! assert!(covers_moment(&window, &Moment::new("2026-11-06", "14:30"))); // a Friday
//! assert!(!covers_moment(&window, &Moment::new("2026-11-07", "14:30"))); // a Saturday
//! ```

mod date_format;
mod day;
mod entries;
mod week;
mod window;

pub use date_format::{
    DEFAULT_DATE_FORMAT, DateFormat, DateOrder, date_order, format_date_as, read_date_format,
};
pub use day::{add_days, covers_day, days_between, is_day, weekday_of};
pub use entries::{CalendarAudience, CalendarEntryType, CalendarLayer, DAY_OFF_TYPES, is_day_off};
pub use week::{
    ALL_WEEKDAYS, WEEK, WeekDay, days_of_mask, mask_of_days, on_weekdays, weekdays_label,
};
pub use window::{Moment, TimeWindow, covers_moment, describe_window, is_clock, window_problems};
