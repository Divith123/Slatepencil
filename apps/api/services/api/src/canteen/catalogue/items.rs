//! The menu: the dishes on sale. Prices and ingredients change here, and every change is
//! logged.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::canteen::{ALLERGENS, DIETS, tidy_list};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::canteen::{
    audit::events::log_event,
    model::{ITEM_COLUMNS, MenuItem},
    policy::{MenusEdit, MenusView},
    request::form::Kept,
    request::input,
    request::menu_input,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, record_id},
    shared::workspace_now,
    state::AppState,
};

/// The dishes on the menu.
#[derive(Debug, Serialize, ToSchema)]
pub struct MenuItemList {
    /// By meal, then name.
    pub items: Vec<MenuItem>,
}

fn no_item() -> AppError {
    ApiError::not_found("That dish does not exist.").into()
}

fn int(kept: &Kept, name: &str) -> Option<i32> {
    kept.whole(name).and_then(|n| i32::try_from(n).ok())
}

/// A dish, written out in full each time it is saved: nothing is left as it was by omission.
struct Dish {
    name: String,
    slot: String,
    price: i64,
    allergens: Vec<String>,
    diets: Vec<String>,
    checked: bool,
    plan_meal: bool,
    available: bool,
    weekdays: Option<i32>,
    stock: Option<i32>,
}

impl Dish {
    fn from_body(kept: &Kept) -> Self {
        Self {
            name: kept.text("name").unwrap_or_default().to_owned(),
            slot: kept.text("slot").unwrap_or_default().to_owned(),
            price: kept.whole("price").unwrap_or_default(),
            allergens: tidy_list(&ALLERGENS, &kept.strings("allergens")),
            diets: tidy_list(&DIETS, &kept.strings("diets")),
            checked: kept.boolean("checked").unwrap_or_default(),
            plan_meal: kept.boolean("planMeal").unwrap_or_default(),
            available: kept.boolean("available").unwrap_or_default(),
            weekdays: int(kept, "weekdays"),
            stock: int(kept, "stock"),
        }
    }
}

/// The dishes on the menu, by meal and name; retired ones only when asked for.
#[utoipa::path(
    get,
    path = "/v1/menus/items",
    tag = "canteen",
    params(("retired" = Option<String>, Query, description = "true to include dishes that were retired")),
    responses(
        (status = 200, body = MenuItemList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn items(
    State(state): State<AppState>,
    access: Permitted<MenusView>,
    params: Params,
) -> Result<Json<MenuItemList>, AppError> {
    let query = input::query(&params, menu_input::items_query)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {ITEM_COLUMNS} from canteen_item
          where workspace_id = $1 and ($2 or retired_at is null) order by slot, name, id"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("retired") == Some("true"))
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(MenuItemList { items }))
}

/// Add a dish to the menu.
#[utoipa::path(
    post,
    path = "/v1/menus/items",
    tag = "canteen",
    request_body(content = Value, description = "name, slot, price, allergens, diets, checked, planMeal, available; weekdays?, stock?"),
    responses(
        (status = 201, body = MenuItem),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn add_item(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<MenuItem>), AppError> {
    let dish = Dish::from_body(&menu_input::item_body(&body)?);
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let item: MenuItem = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into canteen_item (id, workspace_id, name, slot, price, allergens, diets, allergens_checked,
                                   plan_meal, available, weekdays, stock, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         returning {ITEM_COLUMNS}"
    )))
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(&dish.name)
    .bind(&dish.slot)
    .bind(dish.price)
    .bind(&dish.allergens)
    .bind(&dish.diets)
    .bind(dish.checked)
    .bind(dish.plan_meal)
    .bind(dish.available)
    .bind(dish.weekdays)
    .bind(dish.stock)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_one(&mut *conn)
    .await?;
    log_event(
        conn,
        &access,
        &day,
        "item.saved",
        &format!("{} was added to the menu.", item.name),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(item)))
}

/// Save a dish, written out in full: what the body leaves out is cleared.
#[utoipa::path(
    put,
    path = "/v1/menus/items/{id}",
    tag = "canteen",
    params(("id" = String, Path, description = "The dish")),
    request_body(content = Value, description = "name, slot, price, allergens, diets, checked, planMeal, available; weekdays?, stock?"),
    responses(
        (status = 200, body = MenuItem),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn save_item(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<MenuItem>, AppError> {
    record_id(&id)?;
    let dish = Dish::from_body(&menu_input::item_body(&body)?);
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let before: MenuItem = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {ITEM_COLUMNS} from canteen_item where workspace_id = $1 and id = $2 for update"
    )))
    .bind(workspace)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_item)?;
    let item: MenuItem = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update canteen_item set name = $2, slot = $3, price = $4, allergens = $5, diets = $6,
                allergens_checked = $7, plan_meal = $8, available = $9, weekdays = $10, stock = $11,
                actor_id = $12, actor_name = $13, updated_at = now() at time zone 'utc'
          where id = $1 returning {ITEM_COLUMNS}"
    )))
    .bind(&id)
    .bind(&dish.name)
    .bind(&dish.slot)
    .bind(dish.price)
    .bind(&dish.allergens)
    .bind(&dish.diets)
    .bind(dish.checked)
    .bind(dish.plan_meal)
    .bind(dish.available)
    .bind(dish.weekdays)
    .bind(dish.stock)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_one(&mut *conn)
    .await?;
    let changed: Vec<&str> = [
        (before.price != item.price, "price"),
        (before.allergens != item.allergens, "allergens"),
        (before.diets != item.diets, "diets"),
        (before.checked != item.checked, "ingredient check"),
    ]
    .into_iter()
    .filter_map(|(differs, what)| differs.then_some(what))
    .collect();
    let what = if changed.is_empty() {
        String::new()
    } else {
        format!(" ({})", changed.join(", "))
    };
    log_event(
        conn,
        &access,
        &day,
        "item.saved",
        &format!("{} was changed{what}.", item.name),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(item))
}

async fn set_item_retired(
    state: &AppState,
    access: &crate::extract::access::Access,
    id: &str,
    retired: bool,
) -> Result<Json<MenuItem>, AppError> {
    record_id(id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let item: MenuItem = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update canteen_item
            set retired_at = case when $3 then now() at time zone 'utc' else null end,
                available = case when $3 then false else available end,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {ITEM_COLUMNS}"
    )))
    .bind(workspace)
    .bind(id)
    .bind(retired)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_item)?;
    let summary = if retired {
        format!("{} was taken off the menu.", item.name)
    } else {
        format!("{} was brought back to the menu.", item.name)
    };
    log_event(conn, access, &day, "item.retired", &summary, None).await?;
    tx.commit().await?;
    Ok(Json(item))
}

/// Take a dish off the menu for good; it stays for the orders that name it, and can be brought back.
#[utoipa::path(
    post,
    path = "/v1/menus/items/{id}/retire",
    tag = "canteen",
    params(("id" = String, Path, description = "The dish")),
    responses(
        (status = 200, body = MenuItem),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn retire_item(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    Path(id): Path<String>,
) -> Result<Json<MenuItem>, AppError> {
    set_item_retired(&state, &access, &id, true).await
}

/// Bring a retired dish back (it stays off sale until it is switched on).
#[utoipa::path(
    post,
    path = "/v1/menus/items/{id}/restore",
    tag = "canteen",
    params(("id" = String, Path, description = "The dish")),
    responses(
        (status = 200, body = MenuItem),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn restore_item(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    Path(id): Path<String>,
) -> Result<Json<MenuItem>, AppError> {
    set_item_retired(&state, &access, &id, false).await
}
