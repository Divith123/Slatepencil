//! The counter: what is read before and while serving. Who a student is, what they can spend, what
//! they must not eat, what is on sale and what the day has taken.

use std::collections::HashMap;

use axum::{Json, extract::State};
use domain_campus::canteen::CANTEEN_LIMITS;
use domain_core::{calendar::on_weekdays, names::full_name};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::canteen::{
    model::{CanteenOrder, ITEM_COLUMNS, MenuItem, ORDER_SELECT, OrderRow, with_lines},
    policy::CanteenView,
    request::input,
    wallets::wallet::spent_on,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, like_pattern, search_text},
    shared::workspace_now,
    state::AppState,
};

/// A student at the counter: who they are, what they can spend, and what they must not eat.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pupil {
    /// The student.
    pub student_id: String,
    /// Their name.
    pub name: String,
    /// Their admission number.
    pub admission_number: String,
    /// Their class.
    pub class_name: String,
    /// What the wallet holds (minor units).
    pub balance: i64,
    /// The most that may be spent in a day, or none.
    pub daily_limit: Option<i64>,
    /// What was spent today and not refunded (minor units).
    pub spent_today: i64,
    /// What they must not eat.
    pub allergens: Vec<String>,
    /// The diets they follow.
    pub diets: Vec<String>,
    /// Meals a plan covers today and has not used yet.
    pub covered_today: Vec<String>,
}

/// The students a search found.
#[derive(Debug, Serialize, ToSchema)]
pub struct PupilList {
    /// At most eight, by name.
    pub pupils: Vec<Pupil>,
}

/// What is on sale today.
#[derive(Debug, Serialize, ToSchema)]
pub struct MenuToday {
    /// The day at the institution.
    pub day: String,
    /// Dishes that are switched on, not retired and served today.
    pub items: Vec<MenuItem>,
}

/// The canteen today.
#[derive(Debug, Serialize, ToSchema)]
pub struct CanteenToday {
    /// The day at the institution.
    pub day: String,
    /// Orders paid today.
    pub orders: i64,
    /// What they took (minor units).
    pub takings: i64,
    /// Sales refused today because a dish was not fit for the student.
    pub blocked: i64,
    /// Money put into wallets today (minor units).
    pub topups: i64,
    /// The latest eight orders of the day.
    pub recent: Vec<CanteenOrder>,
}

/// The orders, sales refused, takings and top-ups of today.
#[utoipa::path(
    get,
    path = "/v1/canteen/today",
    tag = "canteen",
    responses(
        (status = 200, body = CanteenToday),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn today(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
) -> Result<Json<CanteenToday>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, &access.workspace_id).await?;
    let (orders, takings): (i64, i64) = sqlx::query_as(
        "select count(*), coalesce(sum(total), 0)::bigint from canteen_order
          where workspace_id = $1 and day = $2::date and status = 'paid'",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_one(&mut *conn)
    .await?;
    let blocked: i64 = sqlx::query_scalar(
        "select count(*) from canteen_event where workspace_id = $1 and day = $2::date and kind = 'sale.blocked'",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_one(&mut *conn)
    .await?;
    let topups: i64 = sqlx::query_scalar(
        "select coalesce(sum(delta), 0)::bigint from canteen_ledger
          where workspace_id = $1 and kind = 'topup' and day = $2::date",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_one(&mut *conn)
    .await?;
    let rows: Vec<OrderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ORDER_SELECT} where o.workspace_id = $1 and o.day = $2::date order by o.number desc limit 8"
    )))
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_all(&mut *conn)
    .await?;
    let recent = with_lines(conn, rows).await?;
    Ok(Json(CanteenToday {
        day,
        orders,
        takings,
        blocked,
        topups,
        recent,
    }))
}

#[derive(FromRow)]
struct Found {
    id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
}

#[derive(Default)]
struct Notes {
    wallet: HashMap<String, (i64, Option<i64>)>,
    diet: HashMap<String, (Vec<String>, Vec<String>)>,
    plans: Vec<(String, String, Option<i32>)>,
    used: Vec<(String, String)>,
}

async fn notes(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    ids: &[String],
    day: &str,
) -> Result<Notes, sqlx::Error> {
    let wallets: Vec<(String, i64, Option<i64>)> = sqlx::query_as(
        "select student_id, balance, daily_limit from canteen_wallet
          where workspace_id = $1 and student_id = any($2)",
    )
    .bind(workspace)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    let diets: Vec<(String, Vec<String>, Vec<String>)> = sqlx::query_as(
        "select student_id, allergens, diets from canteen_diet
          where workspace_id = $1 and student_id = any($2)",
    )
    .bind(workspace)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    let plans = sqlx::query_as(
        "select student_id, slot, weekdays from canteen_enrolment
          where workspace_id = $1 and student_id = any($2) and status = 'active'
            and from_day <= $3::date and to_day >= $3::date
          order by created_at, id",
    )
    .bind(workspace)
    .bind(ids)
    .bind(day)
    .fetch_all(&mut *conn)
    .await?;
    let used = sqlx::query_as(
        "select student_id, slot from canteen_cover
          where workspace_id = $1 and day = $2::date and student_id = any($3)",
    )
    .bind(workspace)
    .bind(day)
    .bind(ids)
    .fetch_all(conn)
    .await?;
    Ok(Notes {
        wallet: wallets.into_iter().map(|(s, b, l)| (s, (b, l))).collect(),
        diet: diets.into_iter().map(|(s, a, d)| (s, (a, d))).collect(),
        plans,
        used,
    })
}

/// Finds students by name or admission number. A search needs a few letters and answers with a
/// handful, so the counter cannot be used to browse the register. For each it says what the wallet
/// holds, what a daily limit leaves, what they must not eat and which meals a plan has already
/// paid for today; the diet note, which may say more than the counter needs, stays out.
#[utoipa::path(
    get,
    path = "/v1/canteen/pupils",
    tag = "canteen",
    params(("q" = Option<String>, Query, description = "Part of a name or admission number: at least 2 letters, at most 80 characters")),
    responses(
        (status = 200, body = PupilList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn pupils(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
    params: Params,
) -> Result<Json<PupilList>, AppError> {
    let query = input::query(&params, input::lookup_query)?;
    let text = search_text(query.text("q"));
    if text.encode_utf16().count() < CANTEEN_LIMITS.lookup_min {
        return Ok(Json(PupilList { pupils: Vec::new() }));
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, &access.workspace_id).await?;
    let found: Vec<Found> = sqlx::query_as(
        "select s.id, s.first_name, s.last_name, s.admission_number, c.name as class_name
           from student s left join school_class c on c.id = s.class_id
          where s.workspace_id = $1 and s.status = 'active'
            and (lower(concat_ws(' ', s.first_name, s.last_name)) like $2
                 or lower(coalesce(s.admission_number, '')) like $2)
          order by s.first_name, s.last_name, s.id limit $3",
    )
    .bind(&access.workspace_id)
    .bind(like_pattern(&text))
    .bind(CANTEEN_LIMITS.lookup_max)
    .fetch_all(&mut *conn)
    .await?;
    if found.is_empty() {
        return Ok(Json(PupilList { pupils: Vec::new() }));
    }
    let ids: Vec<String> = found.iter().map(|f| f.id.clone()).collect();
    let spent = spent_on(conn, &access.workspace_id, &ids, &day).await?;
    let notes = notes(conn, &access.workspace_id, &ids, &day).await?;
    let pupils = found
        .into_iter()
        .map(|one| {
            let (balance, daily_limit) = notes.wallet.get(&one.id).copied().unwrap_or((0, None));
            let (allergens, diets) = notes.diet.get(&one.id).cloned().unwrap_or_default();
            let taken: Vec<&str> = notes
                .used
                .iter()
                .filter(|(s, _)| *s == one.id)
                .map(|(_, slot)| slot.as_str())
                .collect();
            let mut covered_today: Vec<String> = Vec::new();
            for (student, slot, weekdays) in &notes.plans {
                if *student == one.id
                    && on_weekdays(weekdays.map(i64::from), &day)
                    && !taken.contains(&slot.as_str())
                    && !covered_today.contains(slot)
                {
                    covered_today.push(slot.clone());
                }
            }
            Pupil {
                name: full_name(&one.first_name, Some(&one.last_name)),
                admission_number: one.admission_number.unwrap_or_default(),
                class_name: one.class_name.unwrap_or_default(),
                balance,
                daily_limit,
                spent_today: spent.get(&one.id).copied().unwrap_or(0),
                allergens,
                diets,
                covered_today,
                student_id: one.id,
            }
        })
        .collect();
    Ok(Json(PupilList { pupils }))
}

/// What is on sale today: not retired, switched on, and on today's weekday.
#[utoipa::path(
    get,
    path = "/v1/canteen/menu",
    tag = "canteen",
    responses(
        (status = 200, body = MenuToday),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn menu(
    State(state): State<AppState>,
    access: Permitted<CanteenView>,
) -> Result<Json<MenuToday>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, &access.workspace_id).await?;
    let items: Vec<MenuItem> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {ITEM_COLUMNS} from canteen_item
          where workspace_id = $1 and available and retired_at is null order by slot, name, id"
    )))
    .bind(&access.workspace_id)
    .fetch_all(conn)
    .await?;
    let items = items
        .into_iter()
        .filter(|item| on_weekdays(item.weekdays.map(i64::from), &day))
        .collect();
    Ok(Json(MenuToday { day, items }))
}
