//! One student's charges and payments.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_finance::fees::{ChargeStatus, charge_status};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::fees::{FeesView, PaymentRow, payments::list::row_columns, payments::steps};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// The student a ledger is for.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LedgerStudent {
    /// The student.
    pub id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Their number at the institution.
    pub admission_number: Option<String>,
    /// The class.
    pub class_id: Option<String>,
    /// The class's name.
    pub class_name: Option<String>,
    /// The section's name.
    pub section_name: Option<String>,
    /// The first contact's name.
    pub guardian_name: Option<String>,
    /// The first contact's phone, when they have one.
    pub guardian_phone: Option<String>,
}

/// One charge raised against the student, with what has been paid on it.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LedgerCharge {
    /// The charge.
    pub id: String,
    /// The student.
    pub student_id: String,
    /// The line of the fee structure it came from, or `null`.
    pub fee_item_id: Option<String>,
    /// What it is called.
    pub name: String,
    /// Before the discount, minor units.
    pub amount: i64,
    /// The concession on it, minor units.
    pub discount: i64,
    /// Why the concession was given.
    pub discount_note: String,
    /// `YYYY-MM-DD`.
    pub due_date: String,
    /// Paid so far, voided payments excluded.
    pub paid: i64,
    /// Still owed.
    #[sqlx(skip)]
    pub balance: i64,
    /// `paid`, `partial`, `unpaid` or `overdue`.
    #[sqlx(skip)]
    pub status: String,
}

impl LedgerCharge {
    /// Works out what is still owed and where the charge stands today.
    pub(crate) fn judged(mut self, today: &str) -> Self {
        let net = self.amount - self.discount;
        self.balance = net - self.paid;
        self.status = String::from(match charge_status(net, self.paid, &self.due_date, today) {
            ChargeStatus::Paid => "paid",
            ChargeStatus::Partial => "partial",
            ChargeStatus::Unpaid => "unpaid",
            ChargeStatus::Overdue => "overdue",
        });
        self
    }
}

/// The columns of a [`LedgerCharge`], for a select from `fee_charge c`.
pub(crate) const CHARGE_COLUMNS: &str =
    "c.id, c.student_id, c.fee_item_id, c.name, c.amount, c.discount, c.discount_note,
    c.due_date::text as due_date,
    coalesce((select sum(l.amount) from fee_payment_line l join fee_payment p on p.id = l.payment_id
               where l.charge_id = c.id and p.voided_at is null), 0)::bigint as paid";

/// A student's charges and payments.
#[derive(Debug, Serialize, ToSchema)]
pub struct Ledger {
    /// The institution's currency.
    pub currency: String,
    /// Today in the institution's time zone, `YYYY-MM-DD`.
    pub today: String,
    /// Who it is for.
    pub student: LedgerStudent,
    /// Their charges, the soonest due first.
    pub charges: Vec<LedgerCharge>,
    /// Their receipts, newest first.
    pub payments: Vec<PaymentRow>,
}

/// One student's charges and payments.
#[utoipa::path(
    get,
    path = "/v1/fees/students/{studentId}",
    tag = "fees",
    params(("studentId" = String, Path, description = "The student")),
    responses(
        (status = 200, body = Ledger),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such student here", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn handler(
    State(state): State<AppState>,
    access: Permitted<FeesView>,
    Path(student_id): Path<String>,
) -> Result<Json<Ledger>, AppError> {
    record_id(&student_id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (currency, today) = steps::settings(conn, workspace).await?;
    let student: Option<LedgerStudent> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, s.class_id, c.name as class_name,
                sec.name as section_name,
                (select g.name from guardian g where g.student_id = s.id order by g.is_primary desc, g.created_at asc, g.id limit 1) as guardian_name,
                nullif((select g.phone from guardian g where g.student_id = s.id order by g.is_primary desc, g.created_at asc, g.id limit 1), '') as guardian_phone
           from student s
           left join school_class c on c.id = s.class_id
           left join class_section sec on sec.id = s.section_id
          where s.id = $1 and s.workspace_id = $2",
    )
    .bind(&student_id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let student = student.ok_or_else(|| ApiError::not_found("That {person} was not found."))?;

    let charges: Vec<LedgerCharge> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {CHARGE_COLUMNS} from fee_charge c
          where c.student_id = $1 and c.workspace_id = $2
          order by c.due_date, c.created_at, c.id"
    )))
    .bind(&student_id)
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let payments: Vec<PaymentRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from fee_payment p join workspace w on w.id = p.workspace_id
          where p.workspace_id = $1 and p.student_id = $2
          order by p.paid_on desc, p.receipt_number desc",
        row_columns()
    )))
    .bind(workspace)
    .bind(&student_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(Ledger {
        charges: charges.into_iter().map(|c| c.judged(&today)).collect(),
        currency,
        today,
        student,
        payments,
    }))
}
