//! What the payroll office returns, and the reads its routes share.

use domain_finance::payroll::staff_name;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// One kind of leave the institution grants.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LeaveType {
    /// The kind.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Whether the days are paid.
    pub paid: bool,
    /// What a year of it is worth by default.
    pub days_per_year: i32,
}

/// The leave kinds the institution grants.
#[derive(Debug, Serialize, ToSchema)]
pub struct LeaveTypes {
    /// By name.
    pub types: Vec<LeaveType>,
}

/// How much of one kind of leave one person has left for one year.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LeaveBalance {
    /// The kind.
    pub type_id: String,
    /// Its name.
    pub type_name: String,
    /// Whether the days are paid.
    pub paid: bool,
    /// The days granted for the year.
    pub granted: i64,
    /// The days approved requests have already spent.
    pub taken: i64,
    /// Granted minus taken, never below zero.
    pub left: i64,
}

/// One person's leave for one year.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LeaveBalances {
    /// The year.
    pub year: i64,
    /// The institution's currency.
    pub currency: String,
    /// One per kind of leave on file.
    pub balances: Vec<LeaveBalance>,
}

#[derive(FromRow)]
pub(super) struct LeaveRequestRow {
    id: String,
    staff_id: String,
    first_name: String,
    last_name: String,
    type_id: String,
    type_name: String,
    paid: bool,
    from_date: String,
    to_date: String,
    days: i32,
    reason: String,
    status: String,
    requested_by_name: String,
    decided_by_name: String,
    decided_at: Option<String>,
    decision_note: String,
}

/// The columns [`LeaveRequestRow`] reads, joined to the person and the kind.
pub(super) fn leave_select() -> String {
    format!(
        "select r.id, r.staff_id, m.first_name, m.last_name, r.type_id, t.name as type_name, t.paid,
                r.from_date::text as from_date, r.to_date::text as to_date, r.days, r.reason, r.status,
                r.requested_by_name, r.decided_by_name, to_char(r.decided_at, {ISO}) as decided_at,
                r.decision_note
           from leave_request r
           join staff_member m on m.id = r.staff_id
           join leave_type t on t.id = r.type_id"
    )
}

/// One ask for time away, as a list shows it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LeaveRequest {
    /// The ask.
    pub id: String,
    /// Who it is for.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The kind of leave.
    pub type_id: String,
    /// Its name.
    pub type_name: String,
    /// Whether the days are paid.
    pub paid: bool,
    /// The first day.
    pub from_date: String,
    /// The last day.
    pub to_date: String,
    /// The working days inside.
    pub days: i32,
    /// Why.
    pub reason: String,
    /// `pending`, `approved`, `rejected` or `cancelled`.
    pub status: String,
    /// Who asked.
    pub requested_by_name: String,
    /// Who decided.
    pub decided_by_name: String,
    /// When, as an ISO moment.
    pub decided_at: Option<String>,
    /// What they said.
    pub decision_note: String,
}

impl From<LeaveRequestRow> for LeaveRequest {
    fn from(row: LeaveRequestRow) -> Self {
        Self {
            staff_name: staff_name(&row.first_name, &row.last_name),
            id: row.id,
            staff_id: row.staff_id,
            type_id: row.type_id,
            type_name: row.type_name,
            paid: row.paid,
            from_date: row.from_date,
            to_date: row.to_date,
            days: row.days,
            reason: row.reason,
            status: row.status,
            requested_by_name: row.requested_by_name,
            decided_by_name: row.decided_by_name,
            decided_at: row.decided_at,
            decision_note: row.decision_note,
        }
    }
}

/// A page of leave asks, newest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LeaveRequests {
    /// The institution's currency.
    pub currency: String,
    /// How many match in all.
    pub total: i64,
    /// The page.
    pub requests: Vec<LeaveRequest>,
}

/// One leave ask, as a create or a decision hands it back.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LeaveRequestOne {
    /// The institution's currency.
    pub currency: String,
    /// The ask.
    pub request: LeaveRequest,
}

/// One part of a salary version.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct SalaryComponent {
    /// `allowance` or `deduction`.
    pub kind: String,
    /// Its name.
    pub label: String,
    /// Minor units.
    pub amount: i32,
}

/// One version of what a person is paid, from a day on.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SalaryStructure {
    /// The version.
    pub id: String,
    /// Whose pay.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The first day it pays.
    pub effective_from: String,
    /// Minor units.
    pub basic_amount: i32,
    /// Allowances and deductions, by name.
    pub components: Vec<SalaryComponent>,
    /// Where it is paid to.
    pub bank_name: String,
    /// The account.
    pub bank_account: String,
    /// Who defined it.
    pub defined_by_name: String,
}

/// The salary version that pays today, with the count of the versions behind it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CurrentSalary {
    /// Whose pay.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The version that pays today, if there is one.
    pub structure: Option<SalaryStructure>,
    /// How many versions there are in all.
    pub versions: i64,
}

/// What each person is paid now.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Salaries {
    /// The institution's currency.
    pub currency: String,
    /// Everyone still on the books.
    pub staff: Vec<CurrentSalary>,
}

/// Every version of one person's pay, oldest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SalaryVersions {
    /// The institution's currency.
    pub currency: String,
    /// The versions.
    pub versions: Vec<SalaryStructure>,
}

/// The shift one person keeps on one day.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Shift {
    /// When the day starts, `HH:MM`.
    pub start: String,
    /// When it ends.
    pub end: String,
}

/// How one person's one day went.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StaffDayMark {
    /// Who.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The shift they were expected to keep; none on a rest day.
    pub shift: Option<Shift>,
    /// `present`, `absent`, or none when nobody marked the day.
    pub state: Option<String>,
    /// Whether an approved leave covers the day.
    pub on_leave: bool,
    /// A note on the day.
    pub note: String,
    /// Who marked it.
    pub marked_by_name: String,
}

/// How everyone's day went.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StaffTime {
    /// The day.
    pub date: String,
    /// Today at the institution.
    pub today: String,
    /// The institution's currency.
    pub currency: String,
    /// One per person who works there.
    pub marks: Vec<StaffDayMark>,
}

/// One day of one person's week.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct ShiftDay {
    /// 0 for Sunday to 6 for Saturday.
    pub weekday: i32,
    /// When the day starts, `HH:MM`.
    pub start: String,
    /// When it ends.
    pub end: String,
}

/// The week one person keeps.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PersonShifts {
    /// Who.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The days they work, rest days left out.
    pub days: Vec<ShiftDay>,
}

/// The week each person keeps.
#[derive(Debug, Serialize, ToSchema)]
pub struct StaffShifts {
    /// The institution's currency.
    pub currency: String,
    /// Everyone still on the books.
    pub shifts: Vec<PersonShifts>,
}

pub use super::model_pay::{
    Claims, MyPayroll, Myself, PayRunDetail, PayRunSummary, PayRuns, Payslip, PayslipLine,
    Reimbursement,
};
