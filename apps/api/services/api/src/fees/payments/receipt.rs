//! A receipt, as the API shows it: the payment, what it settled, the refunds raised on it, what can
//! still be given back, and the letterhead of the institution that issued it.

use domain_finance::fees::refundable_amount;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

/// A SQL fragment: the institution's time zone, or UTC when the stored name is not one PostgreSQL
/// knows (the legacy fell back the same way).
pub(in crate::fees) const LOCAL_ZONE: &str = "case when exists (select 1 from pg_timezone_names z where z.name = w.timezone) then w.timezone else 'UTC' end";

/// One line of a receipt: what was paid and how much of the payment went to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow, ToSchema)]
pub struct Line {
    /// The charge's name when it was paid.
    pub description: String,
    /// Minor units.
    pub amount: i64,
}

/// Money going back out on one receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Refund {
    /// The refund.
    pub id: String,
    /// Minor units.
    pub amount: i64,
    /// Why the money is going back.
    pub reason: String,
    /// `pending`, `approved` or `rejected`.
    pub status: String,
    /// The member who asked, or `null` when they have since left.
    pub raised_by_id: Option<String>,
    /// Their name as it was.
    pub raised_by_name: String,
    /// When it was asked, ISO 8601.
    pub raised_on: String,
    /// The member who decided, or `null`.
    pub decided_by_id: Option<String>,
    /// Their name as it was.
    pub decided_by_name: String,
    /// When it was decided, ISO 8601, or `null` while it waits.
    pub decided_on: Option<String>,
    /// What the decider wrote.
    pub decision_note: String,
}

/// Who issued the paper: the name, address and ways to reach the institution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Letterhead {
    /// The institution.
    pub name: String,
    /// Street address.
    pub address: String,
    /// City.
    pub city: String,
    /// State or region.
    pub state: String,
    /// Postal code.
    pub pin_code: String,
    /// Phone.
    pub phone: String,
    /// Contact email.
    pub email: String,
    /// The logo's URL, or `null`.
    pub logo: Option<String>,
}

/// Money received from a student, with the lines it settled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    /// The payment.
    pub id: String,
    /// The number printed on the receipt, with no gaps within a workspace.
    pub receipt_number: i32,
    /// The student, or `null` when their record has since been removed.
    pub student_id: Option<String>,
    /// The name as it was when paid.
    pub student_name: String,
    /// The admission number as it was when paid.
    pub admission_number: String,
    /// The class as it was when paid.
    pub class_name: String,
    /// Minor units.
    pub amount: i64,
    /// `cash`, `cheque`, `bank-transfer`, `card`, `online` or `other`.
    pub method: String,
    /// `YYYY-MM-DD`.
    pub paid_on: String,
    /// A cheque number or transaction id.
    pub reference: String,
    /// Who took the money.
    pub received_by_name: String,
    /// When it was voided, ISO 8601, or `null`.
    pub voided_at: Option<String>,
    /// The date it was matched against the bank, in the institution's time zone.
    pub reconciled_on: Option<String>,
    /// The institution's currency.
    pub currency: String,
    /// A free note.
    pub note: String,
    /// Who voided it.
    pub voided_by_name: String,
    /// Why.
    pub void_reason: String,
    /// The date it was voided, in the institution's time zone.
    pub voided_on: Option<String>,
    /// What the payment settled, in the order the money was applied.
    pub lines: Vec<Line>,
    /// Who issued the receipt, for its letterhead.
    pub institution: Letterhead,
    /// Who matched it.
    pub reconciled_by_name: String,
    /// The bank line, deposit or till count it was matched against.
    pub reconcile_reference: String,
    /// Refunds raised on this receipt, the oldest first.
    pub refunds: Vec<Refund>,
    /// What of this receipt can still be refunded.
    pub refundable: i64,
}

#[derive(FromRow)]
struct Head {
    id: String,
    receipt_number: i32,
    student_id: Option<String>,
    student_name: String,
    admission_number: String,
    class_name: String,
    amount: i64,
    method: String,
    paid_on: String,
    reference: String,
    note: String,
    received_by_name: String,
    voided_at: Option<String>,
    voided_by_name: String,
    void_reason: String,
    voided_on: Option<String>,
    reconciled_on: Option<String>,
    reconciled_by_name: String,
    reconcile_reference: String,
    currency: String,
    w_name: String,
    address: String,
    city: String,
    state: String,
    pin_code: String,
    phone: String,
    contact_email: String,
    logo: Option<String>,
}

const ISO: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

/// Reads one receipt of `workspace_id`. A receipt of another workspace is simply not there.
///
/// # Errors
///
/// The database error.
pub(crate) async fn load(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<Option<Receipt>, sqlx::Error> {
    let head: Option<Head> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id, p.receipt_number, p.student_id, p.student_name, p.admission_number, p.class_name,
                p.amount, p.method, p.paid_on::text as paid_on, p.reference, p.note, p.received_by_name,
                to_char(p.voided_at, {ISO}) as voided_at, p.voided_by_name, p.void_reason,
                to_char((p.voided_at at time zone 'UTC') at time zone ({LOCAL_ZONE}), 'YYYY-MM-DD') as voided_on,
                to_char((p.reconciled_at at time zone 'UTC') at time zone ({LOCAL_ZONE}), 'YYYY-MM-DD') as reconciled_on,
                p.reconciled_by_name, p.reconcile_reference,
                w.currency, w.name as w_name, w.address, w.city, w.state, w.pin_code, w.phone, w.contact_email,
                w.branding->>'institutionLogo' as logo
           from fee_payment p join workspace w on w.id = p.workspace_id
          where p.id = $1 and p.workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(head) = head else { return Ok(None) };

    let lines = sqlx::query_as(
        "select description, amount from fee_payment_line where payment_id = $1 order by position",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let refunds = refunds_of(conn, workspace_id, id).await?;
    let approved: i64 = refunds
        .iter()
        .filter(|r| r.status == "approved")
        .map(|r| r.amount)
        .sum();

    Ok(Some(Receipt {
        refundable: refundable_amount(head.amount, approved),
        id: head.id,
        receipt_number: head.receipt_number,
        student_id: head.student_id,
        student_name: head.student_name,
        admission_number: head.admission_number,
        class_name: head.class_name,
        amount: head.amount,
        method: head.method,
        paid_on: head.paid_on,
        reference: head.reference,
        received_by_name: head.received_by_name,
        voided_at: head.voided_at,
        reconciled_on: head.reconciled_on,
        currency: head.currency,
        note: head.note,
        voided_by_name: head.voided_by_name,
        void_reason: head.void_reason,
        voided_on: head.voided_on,
        lines,
        institution: Letterhead {
            name: head.w_name,
            address: head.address,
            city: head.city,
            state: head.state,
            pin_code: head.pin_code,
            phone: head.phone,
            email: head.contact_email,
            logo: head.logo,
        },
        reconciled_by_name: head.reconciled_by_name,
        reconcile_reference: head.reconcile_reference,
        refunds,
    }))
}

/// Every refund raised against one receipt, the oldest first.
pub(in crate::fees) async fn refunds_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    payment_id: &str,
) -> Result<Vec<Refund>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, amount, reason, status, raised_by_id, raised_by_name,
                to_char(raised_at, {ISO}) as raised_on, decided_by_id, decided_by_name,
                to_char(decided_at, {ISO}) as decided_on, decision_note
           from fee_refund where workspace_id = $1 and payment_id = $2 order by raised_at, id"
    )))
    .bind(workspace_id)
    .bind(payment_id)
    .fetch_all(conn)
    .await
}
