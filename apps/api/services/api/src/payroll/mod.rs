//! Payroll: the leave kinds and asks, staff time, salary versions, pay runs and claims, and what a
//! member of staff sees of their own.
//!
//! A pay run moves draft, reviewed, approved, posted, and nobody signs alone (see `pay_run/run_steps.rs`).
//! Money is whole minor units; the pure rules (the working days of a month, what a day of pay is
//! worth, how a draft payslip adds up) are in `domain_finance::payroll`.

mod leave;
mod model;
mod model_pay;
mod pay;
mod pay_run;
mod policy;
pub mod request;
mod schedule;
mod shared;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{
    Claims, CurrentSalary, LeaveBalance, LeaveBalances, LeaveRequest, LeaveRequestOne,
    LeaveRequests, LeaveType, LeaveTypes, MyPayroll, Myself, PayRunDetail, PayRunSummary, PayRuns,
    Payslip, PayslipLine, PersonShifts, Reimbursement, Salaries, SalaryComponent, SalaryStructure,
    SalaryVersions, Shift, ShiftDay, StaffDayMark, StaffShifts, StaffTime,
};

use crate::state::AppState;

/// The payroll routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            leave::leave_types::list,
            leave::leave_types::create
        ))
        .routes(routes!(leave::leave_types::update))
        .routes(routes!(
            leave::leave_requests::list,
            leave::leave_requests::create
        ))
        .routes(routes!(leave::leave_requests::decide))
        .routes(routes!(leave::leave_requests::cancel))
        .routes(routes!(
            leave::leave_balances::read,
            leave::leave_balances::save
        ))
        .routes(routes!(schedule::time::view, schedule::time::save))
        .routes(routes!(schedule::shifts::list, schedule::shifts::save))
        .routes(routes!(pay::salary::list, pay::salary::create))
        .routes(routes!(pay::salary::versions))
        .routes(routes!(pay_run::runs::list, pay_run::runs::prepare))
        .routes(routes!(pay_run::runs::one, pay_run::runs::remove))
        .routes(routes!(pay_run::run_lines::add))
        .routes(routes!(pay_run::run_lines::remove))
        .routes(routes!(pay_run::run_steps::review))
        .routes(routes!(pay_run::run_steps::approve))
        .routes(routes!(pay_run::run_steps::post))
        .routes(routes!(pay::claims::list, pay::claims::create))
        .routes(routes!(pay::claims::decide))
        .routes(routes!(pay::claims::cancel))
        .routes(routes!(pay::mine::view))
        .routes(routes!(pay::mine::leave))
        .routes(routes!(pay::mine::cancel_leave))
        .routes(routes!(pay::mine::claim))
        .routes(routes!(pay::mine::cancel_claim))
}
