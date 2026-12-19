//! What a person is granted for a year, and what is left of it.

use api_contract::ApiError;
use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use uuid::Uuid;

use crate::payroll::{
    leave::leave_read,
    model::LeaveBalances,
    policy::{PayrollEdit, PayrollView},
    request::input::{self},
    shared::{currency, staff_row},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, query_object},
    state::AppState,
};

/// The year at the institution's server, as the legacy read it from its own clock.
async fn this_year(conn: &mut sqlx::PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
        .fetch_one(conn)
        .await
}

/// One person's leave for a year: granted, taken and left.
#[utoipa::path(
    get,
    path = "/v1/payroll/leave/balances",
    tag = "payroll",
    params(
        ("staffId" = String, Query, description = "The person"),
        ("year" = Option<i64>, Query, description = "2000 to 2100, default this year"),
    ),
    responses(
        (status = 200, body = LeaveBalances),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn read(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
    params: Params,
) -> Result<Json<LeaveBalances>, AppError> {
    let query = input::date_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = match query.whole("year") {
        Some(year) => year,
        None => this_year(conn).await?,
    };
    let person = staff_row(conn, &access.workspace_id, query.text("staffId")).await?;
    let balances = leave_read::balances(conn, &access.workspace_id, &person.id, year).await?;
    let currency = currency(conn, &access.workspace_id).await?;
    Ok(Json(LeaveBalances {
        year,
        currency,
        balances,
    }))
}

/// Set what one person is granted for a year.
#[utoipa::path(
    put,
    path = "/v1/payroll/leave/balances",
    tag = "payroll",
    request_body(content = Value, description = "staffId, year (2000 to 2100), grants: [{ typeId, days }]"),
    responses(
        (status = 200, body = LeaveBalances),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn save(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<LeaveBalances>, AppError> {
    let body = input::balances_body(&body)?;
    let grants = body.entries("grants")?;
    let workspace = &access.workspace_id;
    let year = body.whole("year").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let person = staff_row(conn, workspace, body.text("staffId")).await?;
    let known: Vec<String> = leave_read::types(conn, workspace)
        .await?
        .into_iter()
        .map(|t| t.id)
        .collect();
    if grants
        .iter()
        .any(|g| !known.iter().any(|k| k == g.text("typeId")))
    {
        return Err(ApiError::invalid("One of those kinds of leave is not on file.").into());
    }
    for grant in &grants {
        sqlx::query(
            "insert into leave_entitlement (id, workspace_id, staff_id, type_id, year, days, actor_id, actor_name)
             values ($1, $2, $3, $4, $5, $6, $7, $8)
             on conflict (staff_id, type_id, year) do update
                set days = excluded.days, actor_id = excluded.actor_id, actor_name = excluded.actor_name",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace)
        .bind(&person.id)
        .bind(grant.text("typeId"))
        .bind(i32::try_from(year).unwrap_or_default())
        .bind(i32::try_from(grant.whole("days").unwrap_or_default()).unwrap_or_default())
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
    }
    let balances = leave_read::balances(conn, workspace, &person.id, year).await?;
    let currency = currency(conn, workspace).await?;
    tx.commit().await?;
    Ok(Json(LeaveBalances {
        year,
        currency,
        balances,
    }))
}
