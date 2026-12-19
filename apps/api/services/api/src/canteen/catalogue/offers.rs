//! The meal plans on offer: what a student can sign up for, and the log of every change.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::canteen::{
    audit::events::log_event,
    model::{MealPlan, PLAN_COLUMNS},
    policy::{MenusEdit, MenusView},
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

/// The meal plans on offer.
#[derive(Debug, Serialize, ToSchema)]
pub struct MealPlanList {
    /// By meal, then name.
    pub plans: Vec<MealPlan>,
}

fn no_plan() -> AppError {
    ApiError::not_found("That plan does not exist.").into()
}

fn weekdays(kept: &crate::canteen::request::form::Kept) -> Option<i32> {
    kept.whole("weekdays").and_then(|n| i32::try_from(n).ok())
}

/// The meal plans on offer, by meal and name; withdrawn ones only when asked for.
#[utoipa::path(
    get,
    path = "/v1/menus/plans",
    tag = "canteen",
    params(("retired" = Option<String>, Query, description = "true to include plans that were withdrawn")),
    responses(
        (status = 200, body = MealPlanList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn plans(
    State(state): State<AppState>,
    access: Permitted<MenusView>,
    params: Params,
) -> Result<Json<MealPlanList>, AppError> {
    let query = input::query(&params, menu_input::items_query)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let plans = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {PLAN_COLUMNS} from canteen_plan
          where workspace_id = $1 and ($2 or retired_at is null) order by slot, name, id"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("retired") == Some("true"))
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(MealPlanList { plans }))
}

/// Offer a meal plan.
#[utoipa::path(
    post,
    path = "/v1/menus/plans",
    tag = "canteen",
    request_body(content = Value, description = "name, slot, price; weekdays?"),
    responses(
        (status = 201, body = MealPlan),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn add_plan(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<MealPlan>), AppError> {
    let kept = menu_input::plan_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let plan: MealPlan = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into canteen_plan (id, workspace_id, name, slot, price, weekdays, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8) returning {PLAN_COLUMNS}"
    )))
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(kept.text("name"))
    .bind(kept.text("slot"))
    .bind(kept.whole("price"))
    .bind(weekdays(&kept))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_one(&mut *conn)
    .await?;
    log_event(
        conn,
        &access,
        &day,
        "plan.saved",
        &format!("The plan {} was added.", plan.name),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(plan)))
}

/// Change a meal plan for the people who sign up from now on; those who already paid keep what
/// they bought.
#[utoipa::path(
    put,
    path = "/v1/menus/plans/{id}",
    tag = "canteen",
    params(("id" = String, Path, description = "The plan")),
    request_body(content = Value, description = "name, slot, price; weekdays?"),
    responses(
        (status = 200, body = MealPlan),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn save_plan(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<MealPlan>, AppError> {
    record_id(&id)?;
    let kept = menu_input::plan_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let plan: MealPlan = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update canteen_plan set name = $3, slot = $4, price = $5, weekdays = $6, actor_id = $7,
                actor_name = $8, updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {PLAN_COLUMNS}"
    )))
    .bind(workspace)
    .bind(&id)
    .bind(kept.text("name"))
    .bind(kept.text("slot"))
    .bind(kept.whole("price"))
    .bind(weekdays(&kept))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_plan)?;
    log_event(
        conn,
        &access,
        &day,
        "plan.saved",
        &format!("The plan {} was changed.", plan.name),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(plan))
}

async fn set_plan_retired(
    state: &AppState,
    access: &crate::extract::access::Access,
    id: &str,
    retired: bool,
) -> Result<Json<MealPlan>, AppError> {
    record_id(id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, workspace).await?;
    let plan: MealPlan = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update canteen_plan
            set retired_at = case when $3 then now() at time zone 'utc' else null end,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 returning {PLAN_COLUMNS}"
    )))
    .bind(workspace)
    .bind(id)
    .bind(retired)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_plan)?;
    let summary = if retired {
        format!("The plan {} was withdrawn.", plan.name)
    } else {
        format!("The plan {} was brought back.", plan.name)
    };
    log_event(conn, access, &day, "plan.retired", &summary, None).await?;
    tx.commit().await?;
    Ok(Json(plan))
}

/// Stop offering a meal plan.
#[utoipa::path(
    post,
    path = "/v1/menus/plans/{id}/retire",
    tag = "canteen",
    params(("id" = String, Path, description = "The plan")),
    responses(
        (status = 200, body = MealPlan),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn retire_plan(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    Path(id): Path<String>,
) -> Result<Json<MealPlan>, AppError> {
    set_plan_retired(&state, &access, &id, true).await
}

/// Offer a withdrawn meal plan again.
#[utoipa::path(
    post,
    path = "/v1/menus/plans/{id}/restore",
    tag = "canteen",
    params(("id" = String, Path, description = "The plan")),
    responses(
        (status = 200, body = MealPlan),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::canteen) async fn restore_plan(
    State(state): State<AppState>,
    access: Permitted<MenusEdit>,
    Path(id): Path<String>,
) -> Result<Json<MealPlan>, AppError> {
    set_plan_retired(&state, &access, &id, false).await
}
