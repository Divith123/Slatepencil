//! What the pay runs, payslips, claims and a member of staff's own page return.

use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::model::{LeaveBalance, LeaveRequest};

/// One month's pay run, as a list shows it.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PayRunSummary {
    /// The run.
    pub id: String,
    /// Its year.
    pub year: i32,
    /// Its month.
    pub month: i32,
    /// `draft`, `reviewed`, `approved` or `posted`.
    pub status: String,
    /// Payslips in it.
    pub people: i64,
    /// What they pay in.
    pub gross: i64,
    /// What they hold back.
    pub deductions: i64,
    /// What is taken home.
    pub net: i64,
    /// Who prepared it.
    pub prepared_by_name: String,
    /// Who reviewed it.
    pub reviewed_by_name: String,
    /// Who approved it.
    pub approved_by_name: String,
    /// Who posted it.
    pub posted_by_name: String,
}

/// A page of pay runs, newest period first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayRuns {
    /// The institution's currency.
    pub currency: String,
    /// The payslips in all the runs, as the legacy counted it.
    pub total: i64,
    /// The page.
    pub runs: Vec<PayRunSummary>,
}

/// One row of a payslip.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PayslipLine {
    /// The row.
    pub id: String,
    /// `earning` or `deduction`.
    pub kind: String,
    /// Its name.
    pub label: String,
    /// Minor units.
    pub amount: i32,
    /// Who added a hand-made line; empty for the ones a salary version produced.
    pub added_by_name: String,
}

/// What one person takes home from one run.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Payslip {
    /// The payslip.
    pub id: String,
    /// Its run.
    pub run_id: String,
    /// Whose.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The run's year.
    pub year: i32,
    /// The run's month.
    pub month: i32,
    /// The run's status.
    pub status: String,
    /// What it pays in.
    pub gross: i32,
    /// What it holds back.
    pub deductions: i32,
    /// What is taken home.
    pub net: i32,
    /// Its rows.
    pub lines: Vec<PayslipLine>,
}

/// One run in full.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayRunDetail {
    /// The institution's currency.
    pub currency: String,
    /// The run.
    pub run: PayRunSummary,
    /// Its payslips.
    pub payslips: Vec<Payslip>,
}

/// One reimbursement claim.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Reimbursement {
    /// The claim.
    pub id: String,
    /// Whose.
    pub staff_id: String,
    /// Their name.
    pub staff_name: String,
    /// The day of the expense.
    pub date: String,
    /// What it was for.
    pub label: String,
    /// Minor units.
    pub amount: i32,
    /// `pending`, `approved`, `rejected` or `paid`.
    pub status: String,
    /// Who filed it.
    pub requested_by_name: String,
    /// Who decided.
    pub decided_by_name: String,
    /// When, as an ISO moment.
    pub decided_at: Option<String>,
    /// What they said.
    pub decision_note: String,
}

/// A page of claims, newest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Claims {
    /// The institution's currency.
    pub currency: String,
    /// How many match in all.
    pub total: i64,
    /// The page.
    pub claims: Vec<Reimbursement>,
}

/// Who a member of staff is, for the self-service page.
#[derive(Debug, Serialize, ToSchema)]
pub struct Myself {
    /// The staff record.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// What the signed-in member of staff sees of their own pay and leave.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyPayroll {
    /// The institution's currency.
    pub currency: String,
    /// Today at the institution.
    pub today: String,
    /// The staff record behind the account, if there is one.
    pub staff: Option<Myself>,
    /// The year the balances are for.
    pub year: i64,
    /// Leave left, by kind.
    pub balances: Vec<LeaveBalance>,
    /// The latest asks.
    pub requests: Vec<LeaveRequest>,
    /// The payslips of posted runs.
    pub payslips: Vec<Payslip>,
    /// The latest claims.
    pub claims: Vec<Reimbursement>,
}
