//! The database steps of recording a payment. Each takes the connection of the one transaction
//! [`crate::fees::payments::record`] opened, so they commit or roll back together.

use api_contract::ApiError;
use domain_core::idempotency::IdempotencyKey;
use domain_core::text::is_js_space;
use domain_finance::fees::{Payable, allocate, total_balance};
use persistence::outbox::{self, NewEvent};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::fees::{payments::record::summary, request::input::PaymentInput};

#[derive(sqlx::FromRow)]
pub(in crate::fees) struct ChargeRow {
    pub(in crate::fees) id: String,
    pub(in crate::fees) name: String,
    pub(in crate::fees) due_date: String,
    pub(in crate::fees) balance: i64,
}

use crate::{
    extract::access::Access,
    shared::activity::{self, Entry},
};

/// The institution's currency, and what "today" is in its own time zone (UTC if the zone is unknown).
pub(in crate::fees) async fn settings(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(String, String), sqlx::Error> {
    sqlx::query_as(
        "select currency,
                (now() at time zone case when exists (select 1 from pg_timezone_names where name = timezone)
                                         then timezone else 'UTC' end)::date::text
           from workspace where id = $1",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await
}

/// A student of this workspace as the receipt will name them.
pub(in crate::fees) struct Payer {
    pub(in crate::fees) name: String,
    pub(in crate::fees) admission_number: String,
    pub(in crate::fees) class_name: String,
}

pub(in crate::fees) async fn find_payer(
    conn: &mut PgConnection,
    workspace: &str,
    student_id: &str,
) -> Result<Option<Payer>, sqlx::Error> {
    let row: Option<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        "select s.first_name, s.last_name, s.admission_number, c.name
           from student s left join school_class c on c.id = s.class_id
          where s.id = $1 and s.workspace_id = $2",
    )
    .bind(student_id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|(first, last, admission, class)| Payer {
        name: format!("{first} {last}")
            .trim_matches(is_js_space)
            .to_owned(),
        admission_number: admission.unwrap_or_default(),
        class_name: class.unwrap_or_default(),
    }))
}

/// Locks the student's charges, then reads what each still owes. Voided payments do not count.
pub(in crate::fees) async fn lock_and_read_charges(
    conn: &mut PgConnection,
    workspace: &str,
    student_id: &str,
) -> Result<Vec<ChargeRow>, sqlx::Error> {
    // Hold the charges so two payments cannot spend the same balance.
    sqlx::query_scalar::<_, String>("select id from fee_charge where student_id = $1 and workspace_id = $2 order by id for update")
        .bind(student_id)
        .bind(workspace)
        .fetch_all(&mut *conn)
        .await?;
    sqlx::query_as(
        "select c.id, c.name, c.due_date::text as due_date,
                (c.amount - c.discount - coalesce(paid.total, 0))::bigint as balance
           from fee_charge c
           left join (select l.charge_id, sum(l.amount) as total
                        from fee_payment_line l join fee_payment p on p.id = l.payment_id
                       where p.voided_at is null group by l.charge_id) paid on paid.charge_id = c.id
          where c.student_id = $1 and c.workspace_id = $2",
    )
    .bind(student_id)
    .bind(workspace)
    .fetch_all(conn)
    .await
}

/// The charges this payment may settle, or the rule it breaks.
pub(in crate::fees) fn payable_charges(
    charges: Vec<ChargeRow>,
    input: &PaymentInput,
) -> Result<Vec<Payable>, ApiError> {
    if let Some(wanted) = &input.charge_ids
        && wanted.iter().any(|id| !charges.iter().any(|c| &c.id == id))
    {
        return Err(ApiError::invalid(
            "One of those charges does not belong to this {person}.",
        ));
    }
    let open: Vec<Payable> = charges
        .into_iter()
        .filter(|c| c.balance > 0 && input.charge_ids.as_ref().is_none_or(|w| w.contains(&c.id)))
        .map(|c| Payable {
            id: c.id,
            name: c.name,
            due_date: c.due_date,
            balance: c.balance,
        })
        .collect();
    if open.is_empty() {
        return Err(ApiError::invalid("Nothing is due on those charges."));
    }
    if input.amount > total_balance(&open) {
        return Err(ApiError::invalid(
            "That is more than is due on those charges.",
        ));
    }
    Ok(open)
}

/// Everything the payment and its lines need, gathered before writing.
pub(in crate::fees) struct Plan<'a> {
    pub(in crate::fees) id: &'a str,
    pub(in crate::fees) number: i32,
    pub(in crate::fees) paid_on: &'a str,
    pub(in crate::fees) payer: &'a Payer,
    pub(in crate::fees) open: &'a [Payable],
}

pub(in crate::fees) async fn insert_payment(
    conn: &mut PgConnection,
    access: &Access,
    input: &PaymentInput,
    plan: &Plan<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into fee_payment (id, workspace_id, receipt_number, student_id, student_name, admission_number,
                                  class_name, amount, method, reference, note, paid_on, received_by_id,
                                  received_by_name, client_request_id)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12::date, $13, $14, $15)",
    )
    .bind(plan.id)
    .bind(&access.workspace_id)
    .bind(plan.number)
    .bind(&input.student_id)
    .bind(&plan.payer.name)
    .bind(&plan.payer.admission_number)
    .bind(&plan.payer.class_name)
    .bind(input.amount)
    .bind(&input.method)
    .bind(&input.reference)
    .bind(&input.note)
    .bind(plan.paid_on)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(input.key.as_ref().map(IdempotencyKey::as_str))
    .execute(&mut *conn)
    .await?;
    for (position, line) in allocate(input.amount, plan.open).iter().enumerate() {
        sqlx::query(
            "insert into fee_payment_line (id, payment_id, charge_id, description, amount, position)
             values ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(plan.id)
        .bind(&line.charge_id)
        .bind(&line.description)
        .bind(line.amount)
        .bind(i32::try_from(position).unwrap_or(i32::MAX))
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// The audit entry and the announcement: part of the payment, written or not written with it.
pub(in crate::fees) async fn audit_and_announce(
    conn: &mut PgConnection,
    access: &Access,
    input: &PaymentInput,
    plan: &Plan<'_>,
    currency: &str,
) -> Result<(), sqlx::Error> {
    let workspace = access.workspace_id.as_str();
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "student",
            target_id: &input.student_id,
            kind: "fee.paid",
            summary: summary(input.amount, currency, &input.method, plan.number),
            details: json!({"paymentId": plan.id, "amount": input.amount}),
        },
    )
    .await?;
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: workspace,
            topic: "payment.recorded",
            aggregate_type: "fee_payment",
            aggregate_id: plan.id,
            payload: &json!({
                "paymentId": plan.id,
                "studentSourcedId": input.student_id,
                "receiptNumber": plan.number,
                "amount": input.amount,
                "currency": currency,
                "paidOn": plan.paid_on,
            }),
        },
    )
    .await?;
    Ok(())
}
