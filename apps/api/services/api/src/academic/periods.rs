//! Terms inside an academic year: adding, changing (including starting and completing one) and
//! deleting. Both refuse dates outside the year.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::years::{PERIOD_STATUSES, PERIOD_TYPES, assert_ordered, assert_within, label};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    input::{self, date_field, value},
    model::{self, PERIOD_COLUMNS, Period, YearRow},
    years::LOCKED,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Done, Field, JsonBody, record_id},
    shared::policies::SettingsWorkspace,
    state::AppState,
};

/// One term.
#[derive(Debug, Serialize, ToSchema)]
pub struct PeriodEnvelope {
    /// The term.
    pub period: Period,
}

const NOT_FOUND: &str = "That {term} was not found.";
const KIND: &str = "That kind of {term} is not recognised.";
const STATUS: &str = "That {term} status is not recognised.";
const RACE: &str = "Another {term} was started at the same moment. Try again.";

fn invalid(message: impl Into<String>) -> AppError {
    ApiError::invalid(message).into()
}

fn editable(year: &YearRow) -> Result<(), AppError> {
    if year.locked {
        return Err(ApiError::conflict("year-closed", LOCKED).into());
    }
    Ok(())
}

/// A term's start and end, checked against each other and against the year.
fn check_dates(year: &YearRow, start: &str, end: &str) -> Result<(), AppError> {
    assert_ordered(start, end).map_err(invalid)?;
    assert_within(start, &year.start_date, &year.end_date, "Term start date").map_err(invalid)?;
    assert_within(end, &year.start_date, &year.end_date, "Term end date").map_err(invalid)?;
    Ok(())
}

/// Add a term or semester inside the year.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/periods",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    request_body(content = Value, description = "name, startDate, endDate (inside the year); type? term, semester, trimester or quarter"),
    responses(
        (status = 201, body = PeriodEnvelope),
        (status = 400, description = "Dates fall outside the year, or a name is missing", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PeriodEnvelope>), AppError> {
    record_id(&id)?;
    let body = input::period_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // The year row is held while the next number is read, so two terms added at once cannot take it.
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    editable(&year)?;
    let start = date_field(body.field("startDate"), "Term start date")?;
    let end = date_field(body.field("endDate"), "Term end date")?;
    check_dates(&year, &start, &end)?;
    let kind = body.text("type").unwrap_or("term");
    if !PERIOD_TYPES.contains(&kind) {
        return Err(invalid(KIND));
    }
    let sequence: i32 = sqlx::query_scalar(
        "select coalesce(max(sequence), 0) + 1 from academic_period where academic_year_id = $1",
    )
    .bind(&year.id)
    .fetch_one(&mut *conn)
    .await?;
    let name = label(value(body.field("name")), 60, "Term name").map_err(invalid)?;

    let period_id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6::date, $7::date, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&period_id)
    .bind(&year.id)
    .bind(&name)
    .bind(kind)
    .bind(sequence)
    .bind(&start)
    .bind(&end)
    .execute(&mut *conn)
    .await?;
    let period = period_of(conn, &year.id, &period_id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(PeriodEnvelope { period })))
}

async fn period_of(
    conn: &mut PgConnection,
    year_id: &str,
    period_id: &str,
) -> Result<Period, AppError> {
    let row: Option<Period> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {PERIOD_COLUMNS} from academic_period where id = $1 and academic_year_id = $2"
    )))
    .bind(period_id)
    .bind(year_id)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found(NOT_FOUND).into())
}

/// Change a term, including its status.
#[utoipa::path(
    patch,
    path = "/v1/academic-years/{id}/periods/{periodId}",
    tag = "academic",
    params(("id" = String, Path, description = "The year"), ("periodId" = String, Path, description = "The term")),
    request_body(content = Value, description = "name?, startDate?, endDate?, type?, status? upcoming, active or completed"),
    responses(
        (status = 200, body = PeriodEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path((id, period_id)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<PeriodEnvelope>, AppError> {
    record_id(&id)?;
    record_id(&period_id)?;
    let body = input::period_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    editable(&year)?;
    let period = period_of(conn, &year.id, &period_id).await?;

    let start = match body.field("startDate") {
        Field::Missing => period.start_date.clone(),
        other => date_field(other, "Term start date")?,
    };
    let end = match body.field("endDate") {
        Field::Missing => period.end_date.clone(),
        other => date_field(other, "Term end date")?,
    };
    check_dates(&year, &start, &end)?;
    let name = match body.field("name") {
        Field::Missing => period.name.clone(),
        other => label(value(other), 60, "Term name").map_err(invalid)?,
    };
    let kind = match body.field("type") {
        Field::Missing => period.kind.clone(),
        Field::Set(Value::String(kind)) if PERIOD_TYPES.contains(&kind.as_str()) => kind.clone(),
        _ => return Err(invalid(KIND)),
    };
    let status = match body.field("status") {
        Field::Missing => None,
        Field::Set(Value::String(status)) if PERIOD_STATUSES.contains(&status.as_str()) => {
            Some(status.clone())
        }
        _ => return Err(invalid(STATUS)),
    };

    // One term runs at a time: starting one completes the others. The database holds the line when
    // two are started at the same moment (academic_period_single_active_idx).
    if status.as_deref() == Some("active") {
        sqlx::query("update academic_period set status = 'completed', updated_at = now() at time zone 'utc' where academic_year_id = $1 and status = 'active'")
            .bind(&year.id)
            .execute(&mut *conn)
            .await?;
    }
    let updated = sqlx::query(
        "update academic_period set name = $2, type = $3, start_date = $4::date, end_date = $5::date,
                status = coalesce($6, status), updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&period_id)
    .bind(&name)
    .bind(&kind)
    .bind(&start)
    .bind(&end)
    .bind(&status)
    .execute(&mut *conn)
    .await;
    if let Err(error) = updated {
        return Err(
            if is_unique_violation(&error) && status.as_deref() == Some("active") {
                ApiError::conflict("period-race", RACE).into()
            } else {
                error.into()
            },
        );
    }
    let period = period_of(conn, &year.id, &period_id).await?;
    tx.commit().await?;
    Ok(Json(PeriodEnvelope { period }))
}

/// Delete a term.
#[utoipa::path(
    delete,
    path = "/v1/academic-years/{id}/periods/{periodId}",
    tag = "academic",
    params(("id" = String, Path, description = "The year"), ("periodId" = String, Path, description = "The term")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path((id, period_id)): Path<(String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    record_id(&period_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    editable(&year)?;
    period_of(conn, &year.id, &period_id).await?;
    sqlx::query("delete from academic_period where id = $1")
        .bind(&period_id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
