//! Taking an order at the till: the steps that run in the transaction under the wallet's lock.
//!
//! The dishes are checked against the diet on record, the plan's portion is taken off, the wallet
//! is checked against its balance and daily limit, the stock is counted down, and only then are the
//! order, its lines and the charge written. If any step refuses, none of it is kept.

use std::collections::HashMap;

use domain_campus::canteen::{
    Cover, DishDiet, OrderLine as PricedInput, PersonDiet, SaleVerdict, WalletNow, block_sentence,
    decide_sale, diet_blocks, price_lines,
};
use domain_core::calendar::on_weekdays;
use sqlx::{FromRow, PgConnection};

use crate::canteen::{
    model::{Student, find_student, order},
    till::key,
    till::outcome::{CanteenOrderResult, Placement, Taken, blocked, declined},
    till::write::write_order,
    wallets::wallet::{WalletRow, lock_wallet, spent_on},
};
use crate::{error::AppError, extract::access::Access};

/// The operation an order's request id is remembered under.
pub(in crate::canteen) const OPERATION: &str = "canteen.order.place";

#[derive(FromRow)]
#[allow(clippy::struct_excessive_bools)] // one row of `canteen_item`, as read
struct Dish {
    id: String,
    name: String,
    slot: String,
    price: i64,
    allergens: Vec<String>,
    diets: Vec<String>,
    allergens_checked: bool,
    plan_meal: bool,
    weekdays: Option<i32>,
    stock: Option<i32>,
    available: bool,
    retired: bool,
}

async fn load_dishes(
    conn: &mut PgConnection,
    workspace: &str,
    wanted: &[(String, i64)],
) -> Result<HashMap<String, Dish>, sqlx::Error> {
    let ids: Vec<&str> = wanted.iter().map(|(id, _)| id.as_str()).collect();
    let dishes: Vec<Dish> = sqlx::query_as(
        "select id, name, slot, price, allergens, diets, allergens_checked, plan_meal, weekdays,
                stock, available, (retired_at is not null) as retired
           from canteen_item where workspace_id = $1 and id = any($2)",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    Ok(dishes.into_iter().map(|d| (d.id.clone(), d)).collect())
}

/// The order an earlier send of this request made, if there is one. Sending a request id again for
/// other content is not a retry: it is refused.
async fn earlier(
    conn: &mut PgConnection,
    workspace: &str,
    placement: &Placement,
    key: &str,
) -> Result<Option<String>, AppError> {
    if let Some((hash, order_id)) = key::recorded(conn, workspace, OPERATION, key).await? {
        let same = hash == domain_core::idempotency::payload_hash(&placement.content());
        return if same {
            Ok(Some(order_id))
        } else {
            Err(key::reused("order").into())
        };
    }
    // An order the legacy API took under this id: its content was never fingerprinted, so the
    // student is all there is to compare.
    let legacy: Option<(String, Option<String>)> = sqlx::query_as(
        "select id, student_id from canteen_order where workspace_id = $1 and client_request_id = $2",
    )
    .bind(workspace)
    .bind(key)
    .fetch_optional(conn)
    .await?;
    match legacy {
        None => Ok(None),
        Some((id, student)) if student.as_deref() == Some(placement.student_id.as_str()) => {
            Ok(Some(id))
        }
        Some(_) => Err(key::reused("order").into()),
    }
}

/// A refusal on diet, if any dish ordered is not fit for the student.
async fn diet_check(
    conn: &mut PgConnection,
    workspace: &str,
    student: &Student,
    day: &str,
    ordered: &[&Dish],
) -> Result<Option<Taken>, sqlx::Error> {
    let record: Option<(Vec<String>, Vec<String>)> = sqlx::query_as(
        "select allergens, diets from canteen_diet where workspace_id = $1 and student_id = $2",
    )
    .bind(workspace)
    .bind(&student.id)
    .fetch_optional(conn)
    .await?;
    let person = record.map(|(allergens, diets)| PersonDiet { allergens, diets });
    let mut blocks = Vec::new();
    for dish in ordered {
        let reasons = diet_blocks(
            person.as_ref(),
            &DishDiet {
                allergens: dish.allergens.clone(),
                diets: dish.diets.clone(),
                checked: dish.allergens_checked,
            },
        );
        if !reasons.is_empty() {
            blocks.push((
                dish.id.as_str(),
                dish.name.as_str(),
                vec![block_sentence(&dish.name, &reasons)],
            ));
        }
    }
    Ok((!blocks.is_empty()).then(|| blocked(student, day, &blocks)))
}

async fn covers(
    conn: &mut PgConnection,
    workspace: &str,
    student_id: &str,
    day: &str,
) -> Result<(Vec<Cover>, Vec<String>), sqlx::Error> {
    let enrolled: Vec<(String, String, String, String, Option<i32>)> = sqlx::query_as(
        "select id, slot, from_day::text, to_day::text, weekdays from canteen_enrolment
          where workspace_id = $1 and student_id = $2 and status = 'active' order by created_at, id",
    )
    .bind(workspace)
    .bind(student_id)
    .fetch_all(&mut *conn)
    .await?;
    let used: Vec<String> = sqlx::query_scalar(
        "select slot from canteen_cover where workspace_id = $1 and student_id = $2 and day = $3::date",
    )
    .bind(workspace)
    .bind(student_id)
    .bind(day)
    .fetch_all(conn)
    .await?;
    let covers = enrolled
        .into_iter()
        .map(|(id, slot, from_day, to_day, weekdays)| Cover {
            enrolment_id: id,
            slot,
            from_day,
            to_day,
            weekdays: weekdays.map(i64::from),
        })
        .collect();
    Ok((covers, used))
}

/// Counts the stock down for dishes that are counted, one conditional update each in a fixed order
/// so two orders for the same dishes cannot wait on each other.
async fn take_stock(
    conn: &mut PgConnection,
    dishes: &HashMap<String, Dish>,
    lines: &[(&str, i64)],
) -> Result<Option<Taken>, sqlx::Error> {
    let mut counted: Vec<&(&str, i64)> = lines
        .iter()
        .filter(|(id, _)| dishes.get(*id).is_some_and(|d| d.stock.is_some()))
        .collect();
    counted.sort_by(|a, b| a.0.cmp(b.0));
    for (id, qty) in counted {
        let taken = sqlx::query(
            "update canteen_item set stock = stock - $2, updated_at = now() at time zone 'utc'
              where id = $1 and stock >= $2",
        )
        .bind(id)
        .bind(i32::try_from(*qty).unwrap_or(i32::MAX))
        .execute(&mut *conn)
        .await?;
        if taken.rows_affected() == 0 {
            let left: Option<i32> =
                sqlx::query_scalar("select stock from canteen_item where id = $1")
                    .bind(id)
                    .fetch_one(&mut *conn)
                    .await?;
            let name = dishes.get(*id).map_or_default(|d| d.name.as_str());
            return Ok(Some(declined(
                "stock",
                match left {
                    Some(n) if n > 0 => format!("Only {n} of {name} left."),
                    _ => format!("{name} has run out."),
                },
                None,
            )));
        }
    }
    Ok(None)
}

/// Takes an order in the transaction it is given and charges the wallet for it, or says why not.
pub(in crate::canteen) async fn take_order(
    conn: &mut PgConnection,
    access: &Access,
    placement: &Placement,
    day: &str,
) -> Result<Taken, AppError> {
    let workspace = access.workspace_id.as_str();
    let student = find_student(conn, workspace, &placement.student_id).await?;
    let wallet = lock_wallet(conn, workspace, &student.id).await?;
    if let Some(key) = placement.key.as_deref()
        && let Some(order_id) = earlier(conn, workspace, placement, key).await?
    {
        let seen = order(conn, workspace, &order_id).await?;
        return Ok(Taken::Replay(CanteenOrderResult {
            outcome: "paid",
            message: format!("Order {} was already taken.", seen.number),
            order: Some(seen),
            balance: Some(wallet.balance),
            blocks: Vec::new(),
            reason: None,
            amount: None,
        }));
    }
    let dishes = load_dishes(conn, workspace, &placement.lines).await?;
    let mut ordered = Vec::new();
    for (id, _) in &placement.lines {
        match dishes.get(id) {
            Some(dish) => ordered.push(dish),
            None => {
                return Ok(declined(
                    "off_menu",
                    "A dish on the order is not on the menu.",
                    None,
                ));
            }
        }
    }
    if let Some(refused) = diet_check(conn, workspace, &student, day, &ordered).await? {
        return Ok(refused);
    }
    if let Some(dish) = ordered
        .iter()
        .find(|d| d.retired || !d.available || !on_weekdays(d.weekdays.map(i64::from), day))
    {
        return Ok(declined(
            "off_menu",
            format!("{} is not on the menu today.", dish.name),
            None,
        ));
    }
    sell(conn, access, placement, &student, &wallet, &dishes, day).await
}

/// Prices the order, checks the wallet and stock, and writes the order, its lines and the charge.
async fn sell(
    conn: &mut PgConnection,
    access: &Access,
    placement: &Placement,
    student: &Student,
    wallet: &WalletRow,
    dishes: &HashMap<String, Dish>,
    day: &str,
) -> Result<Taken, AppError> {
    let workspace = access.workspace_id.as_str();
    let (covers, used) = covers(conn, workspace, &student.id, day).await?;
    let inputs: Vec<PricedInput> = placement
        .lines
        .iter()
        .filter_map(|(id, qty)| {
            dishes.get(id).map(|d| PricedInput {
                item_id: d.id.clone(),
                name: d.name.clone(),
                slot: d.slot.clone(),
                unit_price: d.price,
                qty: *qty,
                plan_meal: d.plan_meal,
            })
        })
        .collect();
    let priced = price_lines(&inputs, &covers, day, &used);
    let spent = spent_on(conn, workspace, std::slice::from_ref(&student.id), day)
        .await?
        .get(&student.id)
        .copied()
        .unwrap_or(0);
    let now = WalletNow {
        balance: wallet.balance,
        daily_limit: wallet.daily_limit,
        spent_today: spent,
    };
    match decide_sale(&now, priced.total) {
        SaleVerdict::Ok => {}
        SaleVerdict::Short { missing } => {
            return Ok(declined(
                "short",
                "The wallet does not hold enough for this order.",
                Some(missing),
            ));
        }
        SaleVerdict::Limit { left } => {
            return Ok(declined(
                "limit",
                "That is over the daily limit.",
                Some(left),
            ));
        }
    }
    let counted: Vec<(&str, i64)> = priced
        .lines
        .iter()
        .map(|l| (l.line.item_id.as_str(), l.line.qty))
        .collect();
    if let Some(refused) = take_stock(conn, dishes, &counted).await? {
        return Ok(refused);
    }
    write_order(conn, access, placement, student, wallet, &priced, day).await
}
