//! The lists that carry money: what is charged, what each student owes, and the books.

use domain_core::money::{currency_exponent, whole_units};
use domain_finance::accounting::{Cell as JournalCell, journal, journal_rows};
use sqlx::{FromRow, PgConnection};

use domain_institution::exports::Cell;

use crate::data_records::context::Context;

pub(in crate::data_records) fn fee_structure_columns(c: &Context) -> Vec<String> {
    vec![
        "Fee name".to_owned(),
        format!("Amount ({})", c.currency),
        c.heading("{Group}"),
        "Due date".to_owned(),
    ]
}

pub(in crate::data_records) fn fee_dues_columns(c: &Context) -> Vec<String> {
    let currency = &c.currency;
    vec![
        c.heading("{IdNumber}"),
        "First name".to_owned(),
        "Last name".to_owned(),
        "Charge".to_owned(),
        format!("Amount ({currency})"),
        format!("Discount ({currency})"),
        format!("Paid ({currency})"),
        format!("Balance ({currency})"),
        "Due date".to_owned(),
    ]
}

/// Whole currency units of an amount held in minor units: `150050` is `1500.5` in rupees.
fn units(minor: i64, currency: &str) -> Cell {
    Cell::Float(whole_units(minor, currency))
}

/// The same for an amount the database worked out as a float.
fn units_of_float(minor: f64, currency: &str) -> Cell {
    let exponent = i32::try_from(currency_exponent(currency)).unwrap_or(2);
    Cell::Float(minor / 10_f64.powi(exponent))
}

pub(in crate::data_records) async fn count_fee_structure(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select count(*) from fee_item where workspace_id = $1")
        .bind(&c.workspace_id)
        .fetch_one(conn)
        .await
}

pub(in crate::data_records) async fn count_fee_dues(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from fee_charge f join student s on s.id = f.student_id where f.workspace_id = $1",
    )
    .bind(&c.workspace_id)
    .fetch_one(conn)
    .await
}

#[derive(FromRow)]
struct ItemRow {
    name: String,
    amount: i64,
    class_name: Option<String>,
    due_date: String,
}

/// The fees the institution charges. A fee with no class is charged to every class.
pub(in crate::data_records) async fn fee_structure_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<ItemRow> = sqlx::query_as(
        "select i.name, i.amount, c.name as class_name, i.due_date::text as due_date
           from fee_item i left join school_class c on c.id = i.class_id
          where i.workspace_id = $1
          order by i.due_date asc, lower(i.name) asc, i.id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                Cell::Text(r.name),
                units(r.amount, &c.currency),
                r.class_name.into(),
                Cell::Text(r.due_date),
            ]
        })
        .collect())
}

#[derive(FromRow)]
struct DueRow {
    admission_number: Option<String>,
    first_name: String,
    last_name: String,
    name: String,
    amount: i64,
    discount: i64,
    paid: f64,
    balance: f64,
    due_date: String,
}

/// Every charge raised against a student, with what has been paid on it and what is left. The paid
/// and left amounts come from the fee ledger, the same figures the fees screens show: a voided
/// payment does not count.
pub(in crate::data_records) async fn fee_dues_rows(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let rows: Vec<DueRow> = sqlx::query_as(
        "with paid_by_charge as (
             select l.charge_id, sum(l.amount)::float8 as paid
               from fee_payment_line l join fee_payment p on p.id = l.payment_id
              where p.voided_at is null group by l.charge_id
         )
         select s.admission_number, s.first_name, s.last_name, f.name, f.amount, f.discount,
                coalesce(pc.paid, 0)::float8 as paid,
                ((f.amount - f.discount) - coalesce(pc.paid, 0))::float8 as balance,
                f.due_date::text as due_date
           from fee_charge f
           join student s on s.id = f.student_id
           left join paid_by_charge pc on pc.charge_id = f.id
          where f.workspace_id = $1
          order by lower(s.first_name) asc, lower(s.last_name) asc, s.id asc, f.due_date asc, f.id asc",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            vec![
                r.admission_number.into(),
                Cell::Text(r.first_name),
                Cell::Text(r.last_name),
                Cell::Text(r.name),
                units(r.amount, &c.currency),
                units(r.discount, &c.currency),
                units_of_float(r.paid, &c.currency),
                units_of_float(r.balance, &c.currency),
                Cell::Text(r.due_date),
            ]
        })
        .collect())
}

/// Every entry posts two lines; a charge with a concession, and a pay run that withheld something,
/// post one more.
pub(in crate::data_records) async fn count_journal(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<i64, sqlx::Error> {
    let (charges, discounted, payments, refunds): (i64, i64, i64, i64) = sqlx::query_as(
        "select (select count(*) from fee_charge where workspace_id = $1),
                (select count(*) from fee_charge where workspace_id = $1 and discount >= 1),
                (select count(*) from fee_payment where workspace_id = $1 and voided_at is null),
                (select count(*) from fee_refund where workspace_id = $1 and status = 'approved' and decided_at is not null)",
    )
    .bind(&c.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    let runs: Vec<i64> = sqlx::query_scalar(
        "select coalesce(sum(s.deductions), 0)::bigint
           from pay_run r join payslip s on s.run_id = r.id
          where r.workspace_id = $1 and r.status = 'posted' group by r.id",
    )
    .bind(&c.workspace_id)
    .fetch_all(conn)
    .await?;
    let run_lines: i64 = runs.iter().map(|d| 2 + i64::from(*d > 0)).sum();
    Ok(2 * (charges + payments + refunds) + discounted + run_lines)
}

/// The institution's journal, derived from the fee ledger and the posted pay runs: every bill,
/// receipt and refund, and every month of pay that went out, as balanced double-entry lines, in the
/// same order the Accounting page reads them. A download holds the whole books, not one period, and
/// nothing here can be brought back in: the ledger is the source, the journal is read out of it.
pub(in crate::data_records) async fn journal_rows_of(
    conn: &mut PgConnection,
    c: &Context,
) -> Result<Vec<Vec<Cell>>, sqlx::Error> {
    let events = crate::accounting::all_events(conn, &c.workspace_id).await?;
    let entries = journal(&events, None);
    Ok(journal_rows(&entries, &c.currency)
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|cell| match cell {
                    JournalCell::Empty(()) => Cell::Null,
                    JournalCell::Number(n) => Cell::Float(n),
                    JournalCell::Text(t) => Cell::Text(t),
                })
                .collect()
        })
        .collect())
}
