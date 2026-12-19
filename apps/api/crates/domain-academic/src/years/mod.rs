//! Academic years: what a year is called, which dates are acceptable, and the checklist before a year
//! is closed.

mod closure;
mod defaults;
mod validation;

pub use closure::{ClosureItem, ClosureReport, Period, Severity, YearFacts, closure_report};
pub use defaults::{YearSpan, start_month_of, year_after, year_containing, year_name};
pub use validation::{
    PERIOD_STATUSES, PERIOD_TYPES, assert_ordered, assert_within, label, read_date,
    saturday_rule_known, working_week_of,
};
