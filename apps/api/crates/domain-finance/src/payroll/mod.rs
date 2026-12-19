//! Payroll rules: the pay period, the working days a month holds, what one day of pay is worth,
//! how a draft payslip adds up and what a leave balance leaves.
//!
//! Every rule is a plain function over minor units and `YYYY-MM-DD` text: no database, no clock.
//! The legacy behaviour is `legacy/src/payroll/payroll-shared.ts` and `payroll-run-draft.ts`;
//! `parity/gen/payroll.ts` replays the first.

mod calendar;
mod leave;
mod period;
mod slip;
mod text;

pub use calendar::{PayCalendar, is_working_day, per_diem, week_day_id, working_days_between};
pub use leave::{days_left, over_balance};
pub use period::{PayPeriod, PeriodError, month_range, parse_period};
pub use slip::{
    Claim, Component, ComponentKind, Draft, DraftLine, LineKind, Totals, draft_payslip, totals,
    unpaid_label,
};
pub use text::{AmountError, LabelError, parse_amount, parse_label, staff_name};
