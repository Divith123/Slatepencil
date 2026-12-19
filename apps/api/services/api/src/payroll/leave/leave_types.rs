//! The kinds of leave the institution grants.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::{clean_text, escape_braces};
use persistence::tenant::TenantTx;
use uuid::Uuid;

use crate::payroll::{
    leave::leave_read,
    model::LeaveTypes,
    policy::{PayrollEdit, PayrollView},
    request::input::{self, Body},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// The kinds of leave the institution grants, by name.
#[utoipa::path(
    get,
    path = "/v1/payroll/leave/types",
    tag = "payroll",
    responses(
        (status = 200, body = LeaveTypes),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn list(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
) -> Result<Json<LeaveTypes>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let types = leave_read::types(tx.conn(), &access.workspace_id).await?;
    Ok(Json(LeaveTypes { types }))
}

/// The cleaned name of a kind of leave.
fn name_of(body: &Body) -> Result<String, ApiError> {
    let name = clean_text(body.text("name"), 60);
    if name.is_empty() {
        return Err(ApiError::invalid("Give the leave a name."));
    }
    Ok(name)
}

/// Grant a new kind of leave.
#[utoipa::path(
    post,
    path = "/v1/payroll/leave/types",
    tag = "payroll",
    request_body(content = Value, description = "name, paid, daysPerYear (0 to 366)"),
    responses(
        (status = 201, body = LeaveTypes),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is already a kind of leave with that name", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn create(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<LeaveTypes>), AppError> {
    let body = input::leave_type_body(&body)?;
    let name = name_of(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let days = i32::try_from(body.whole("daysPerYear").unwrap_or_default()).unwrap_or_default();
    let inserted = sqlx::query(
        "insert into leave_type (id, workspace_id, name, paid, days_per_year) values ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(&name)
    .bind(body.flag("paid"))
    .bind(days)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "leave-type-exists",
                format!(
                    "There is already a kind of leave called {}.",
                    escape_braces(&name)
                ),
            )
            .into()
        } else {
            error.into()
        });
    }
    let types = leave_read::types(conn, &access.workspace_id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(LeaveTypes { types })))
}

/// Change what a kind of leave is worth.
#[utoipa::path(
    patch,
    path = "/v1/payroll/leave/types/{id}",
    tag = "payroll",
    params(("id" = String, Path, description = "The kind of leave")),
    request_body(content = Value, description = "name, paid, daysPerYear (0 to 366)"),
    responses(
        (status = 200, body = LeaveTypes),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another kind of leave has that name", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn update(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<LeaveTypes>, AppError> {
    record_id(&id)?;
    let body = input::leave_type_body(&body)?;
    let name = name_of(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let days = i32::try_from(body.whole("daysPerYear").unwrap_or_default()).unwrap_or_default();
    let patched = sqlx::query(
        "update leave_type set name = $3, paid = $4, days_per_year = $5, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&name)
    .bind(body.flag("paid"))
    .bind(days)
    .execute(&mut *conn)
    .await?;
    if patched.rows_affected() == 0 {
        return Err(ApiError::not_found("That kind of leave is not on file.").into());
    }
    let types = leave_read::types(conn, &access.workspace_id).await?;
    tx.commit().await?;
    Ok(Json(LeaveTypes { types }))
}
