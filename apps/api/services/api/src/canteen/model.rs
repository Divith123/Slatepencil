//! What the canteen returns, and the reads its routes share.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_core::names::full_name;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A dish on the menu.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[allow(clippy::struct_excessive_bools)] // the wire shape the screens read
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    /// The dish.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// `breakfast`, `lunch`, `snack` or `dinner`.
    pub slot: String,
    /// Its price (minor units).
    pub price: i64,
    /// The allergens it declares.
    pub allergens: Vec<String>,
    /// The diets it meets.
    pub diets: Vec<String>,
    /// Whether someone has gone through the ingredients.
    pub checked: bool,
    /// Whether a meal plan can cover it.
    pub plan_meal: bool,
    /// The weekdays it is served on (a mask; none means every day).
    pub weekdays: Option<i32>,
    /// How many are left, or none when they are not counted.
    pub stock: Option<i32>,
    /// Whether it is on sale.
    pub available: bool,
    /// Whether it was taken off the menu.
    pub retired: bool,
}

pub(super) const ITEM_COLUMNS: &str =
    "id, name, slot, price, allergens, diets, allergens_checked as checked,
    plan_meal, weekdays, stock, available, (retired_at is not null) as retired";

/// A meal plan on offer.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MealPlan {
    /// The plan.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The meal it covers.
    pub slot: String,
    /// Its price (minor units).
    pub price: i64,
    /// The weekdays it holds on (a mask; none means every day).
    pub weekdays: Option<i32>,
    /// Whether it is no longer offered.
    pub retired: bool,
}

pub(super) const PLAN_COLUMNS: &str =
    "id, name, slot, price, weekdays, (retired_at is not null) as retired";

/// One dish on a paid order, as it was sold.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OrderedLine {
    /// The dish, or none once it has been deleted.
    pub item_id: Option<String>,
    /// Its name when it was sold.
    pub name: String,
    /// The meal.
    pub slot: String,
    /// Its price when it was sold (minor units).
    pub unit_price: i64,
    /// Portions.
    pub qty: i32,
    /// Portions a meal plan paid for.
    pub covered_qty: i32,
    /// What the line cost (minor units).
    pub line_total: i64,
}

/// An order at the counter.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CanteenOrder {
    /// The order.
    pub id: String,
    /// Its number in the institution.
    pub number: i32,
    /// The student, or none once they have been deleted.
    pub student_id: Option<String>,
    /// Their name when it was taken.
    pub student_name: String,
    /// Their admission number when it was taken.
    pub admission_number: String,
    /// Their class when it was taken.
    pub class_name: String,
    /// The day.
    pub day: String,
    /// When it was taken.
    pub at: String,
    /// What it cost (minor units).
    pub total: i64,
    /// `paid` or `refunded`.
    pub status: String,
    /// What was sold.
    pub lines: Vec<OrderedLine>,
    /// Who took it.
    pub actor_name: String,
    /// When it was refunded.
    pub refunded_at: Option<String>,
    /// Who refunded it.
    pub refunded_by_name: String,
    /// Why.
    pub refund_reason: String,
}

#[derive(FromRow)]
pub(super) struct OrderRow {
    id: String,
    number: i32,
    student_id: Option<String>,
    student_name: String,
    admission_number: String,
    class_name: String,
    day: String,
    at: String,
    total: i64,
    status: String,
    actor_name: String,
    refunded_at: Option<String>,
    refunded_by_name: String,
    refund_reason: String,
}

#[derive(FromRow)]
struct LineRow {
    order_id: String,
    item_id: Option<String>,
    name: String,
    slot: String,
    unit_price: i64,
    qty: i32,
    covered_qty: i32,
    line_total: i64,
}

/// The order columns every order read selects; `where` and `order by` are appended.
pub(super) const ORDER_SELECT: &str = r#"select o.id, o.number, o.student_id, o.student_name, o.admission_number,
        o.class_name, o.day::text as day, to_char(o.at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') as at, o.total,
        o.status, o.actor_name, to_char(o.refunded_at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') as refunded_at,
        o.refunded_by_name, o.refund_reason
   from canteen_order o"#;

/// Orders with their lines, in the order the rows come.
pub(super) async fn with_lines(
    conn: &mut PgConnection,
    rows: Vec<OrderRow>,
) -> Result<Vec<CanteenOrder>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let lines: Vec<LineRow> = sqlx::query_as(
        "select order_id, item_id, name, slot, unit_price, qty, covered_qty, line_total
           from canteen_order_line where order_id = any($1) order by name, id",
    )
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mut by_order: HashMap<String, Vec<OrderedLine>> = HashMap::new();
    for line in lines {
        by_order
            .entry(line.order_id)
            .or_default()
            .push(OrderedLine {
                item_id: line.item_id,
                name: line.name,
                slot: line.slot,
                unit_price: line.unit_price,
                qty: line.qty,
                covered_qty: line.covered_qty,
                line_total: line.line_total,
            });
    }
    Ok(rows
        .into_iter()
        .map(|row| CanteenOrder {
            lines: by_order.remove(&row.id).unwrap_or_default(),
            id: row.id,
            number: row.number,
            student_id: row.student_id,
            student_name: row.student_name,
            admission_number: row.admission_number,
            class_name: row.class_name,
            day: row.day,
            at: row.at,
            total: row.total,
            status: row.status,
            actor_name: row.actor_name,
            refunded_at: row.refunded_at,
            refunded_by_name: row.refunded_by_name,
            refund_reason: row.refund_reason,
        })
        .collect())
}

/// One order of this institution.
pub(super) async fn order(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<CanteenOrder, AppError> {
    let rows: Vec<OrderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ORDER_SELECT} where o.workspace_id = $1 and o.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    with_lines(conn, rows)
        .await?
        .pop()
        .ok_or_else(|| ApiError::not_found("That order does not exist.").into())
}

/// A student who can be served: on the register of this institution and still at it.
#[derive(Debug, Clone)]
pub(super) struct Student {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) admission_number: String,
    pub(super) class_name: String,
}

pub(super) fn not_on_register() -> AppError {
    ApiError::not_found("That person is not on the register.").into()
}

/// A student on the register of a workspace, with the class they are in, or a refusal.
pub(super) async fn find_student(
    conn: &mut PgConnection,
    workspace: &str,
    student_id: &str,
) -> Result<Student, AppError> {
    let row: Option<StudentRow> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, c.name as class_name, s.status
           from student s left join school_class c on c.id = s.class_id
          where s.workspace_id = $1 and s.id = $2",
    )
    .bind(workspace)
    .bind(student_id)
    .fetch_optional(conn)
    .await?;
    match row {
        Some(row) if row.status == "active" => Ok(Student {
            name: full_name(&row.first_name, Some(&row.last_name)),
            admission_number: row.admission_number.unwrap_or_default(),
            class_name: row.class_name.unwrap_or_default(),
            id: row.id,
        }),
        _ => Err(not_on_register()),
    }
}

#[derive(FromRow)]
struct StudentRow {
    id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    status: String,
}

/// A line of the ledger: money that moved in or out of a wallet. Lines are never changed.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WalletLine {
    /// The line.
    pub id: String,
    /// When it was written.
    pub at: String,
    /// `topup`, `purchase`, `refund`, `plan` or `adjustment`.
    pub kind: String,
    /// What moved (minor units); negative takes money out.
    pub delta: i64,
    /// What the wallet held after it (minor units).
    pub balance_after: i64,
    /// Whose wallet.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// The order it paid or gave back.
    pub order_number: Option<i32>,
    /// How a top-up was paid.
    pub method: Option<String>,
    /// A payment reference.
    pub reference: String,
    /// A note, or the reason for a correction.
    pub note: String,
    /// Who made the line.
    pub actor_name: String,
}

/// The ledger columns; `where`, `order by` and paging are appended.
pub(super) const LEDGER_SELECT: &str = r#"select l.id, to_char(l.at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') as at, l.kind, l.delta,
        l.balance_after, w.student_id, s.first_name, s.last_name, o.number as order_number, l.method,
        l.reference, l.note, l.actor_name
   from canteen_ledger l
   join canteen_wallet w on w.id = l.wallet_id
   join student s on s.id = w.student_id
   left join canteen_order o on o.id = l.order_id"#;

#[derive(FromRow)]
pub(super) struct LedgerRow {
    id: String,
    at: String,
    kind: String,
    delta: i64,
    balance_after: i64,
    student_id: String,
    first_name: String,
    last_name: String,
    order_number: Option<i32>,
    method: Option<String>,
    reference: String,
    note: String,
    actor_name: String,
}

impl From<LedgerRow> for WalletLine {
    fn from(row: LedgerRow) -> Self {
        Self {
            id: row.id,
            at: row.at,
            kind: row.kind,
            delta: row.delta,
            balance_after: row.balance_after,
            student_id: row.student_id,
            student_name: full_name(&row.first_name, Some(&row.last_name)),
            order_number: row.order_number,
            method: row.method,
            reference: row.reference,
            note: row.note,
            actor_name: row.actor_name,
        }
    }
}

/// One ledger line of this institution.
pub(super) async fn ledger_entry(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<WalletLine, AppError> {
    let row: Option<LedgerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LEDGER_SELECT} where l.workspace_id = $1 and l.id = $2"
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(WalletLine::from).ok_or_else(|| {
        ApiError::conflict("not-readable", "The top-up could not be read back.").into()
    })
}
