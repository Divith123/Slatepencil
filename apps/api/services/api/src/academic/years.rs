//! Changing years: adding one, editing it, and making one current.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::years::{label, saturday_rule_known, working_week_of, year_name};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::{PgConnection, types::Json as Jsonb};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    input::{self, date_field, value},
    model::{self, Counts, Year},
    read::YearDetailEnvelope,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Field, JsonBody, record_id},
    shared::policies::SettingsWorkspace,
    state::AppState,
};

/// One year, without its terms.
#[derive(Debug, Serialize, ToSchema)]
pub struct YearEnvelope {
    /// The year.
    pub year: Year,
}

const NOT_SET_UP: &str = "Finish setting up your institution first.";
const RACE: &str = "Another {academicYear} was made current at the same moment. Try again.";
pub(super) const LOCKED: &str = "This {academicYear} is closed. Reopen it to make changes.";

fn invalid(message: String) -> AppError {
    ApiError::invalid(message).into()
}

/// Add an academic year.
#[utoipa::path(
    post,
    path = "/v1/academic-years",
    tag = "academic",
    request_body(content = Value, description = "startDate and endDate (required); name?, workingWeek?, saturdayOff?"),
    responses(
        (status = 201, body = YearEnvelope),
        (status = 400, description = "Dates missing, invalid or out of order", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<YearEnvelope>), AppError> {
    let body = input::year_body(&body)?;
    let start = date_field(body.field("startDate"), "Start date")?;
    let end = date_field(body.field("endDate"), "End date")?;
    if end <= start {
        return Err(invalid("End date must be after the start date.".to_owned()));
    }
    let name = match body
        .text("name")
        .map(|t| t.trim_matches(domain_core::text::is_js_space))
    {
        Some(text) if !text.is_empty() => {
            label(value(body.field("name")), 60, "{AcademicYear} name").map_err(invalid)?
        }
        _ => year_name(&start, &end),
    };

    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // The institution's defaults, whether it already has a current year, and today at its zone. The
    // workspace row is held first and the rest is read afterwards (a new statement, a new snapshot), so
    // years added at once go one after another: the first one that covers today is the current year.
    sqlx::query("select 1 from workspace where id = $1 for update")
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    let home: Option<(Jsonb<Vec<String>>, String, bool, String)> = sqlx::query_as(
        "select working_week, saturday_off,
                exists (select 1 from academic_year where workspace_id = w.id and status = 'current'),
                (now() at time zone case when exists (select 1 from pg_timezone_names where name = w.timezone)
                                         then w.timezone else 'UTC' end)::date::text
           from workspace w where id = $1",
    )
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?
    ;
    let Some((default_week, default_saturday, has_current, today)) = home else {
        return Err(ApiError::not_found(NOT_SET_UP).into());
    };

    let week = match body.field("workingWeek") {
        Field::Missing => default_week.0,
        other => working_week_of(value(other)),
    };
    let saturday = body
        .text("saturdayOff")
        .filter(|s| saturday_rule_known(s))
        .map_or(default_saturday, str::to_owned);
    // The first year becomes current on its own when it covers today, so a new institution does not
    // have to press "make current" before it can do any work.
    let covers_today = !has_current && start <= today && today <= end;

    let id = Uuid::new_v4().to_string();
    let inserted = sqlx::query(
        "insert into academic_year (id, workspace_id, name, start_date, end_date, status, working_week, saturday_off, created_at, updated_at)
         values ($1, $2, $3, $4::date, $5::date, $6, $7, $8, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&name)
    .bind(&start)
    .bind(&end)
    .bind(if covers_today { "current" } else { "upcoming" })
    .bind(Jsonb(&week))
    .bind(&saturday)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict("year-race", RACE).into()
        } else {
            error.into()
        });
    }
    let year = model::year_of(conn, &access.workspace_id, &id, false).await?;
    model::record(conn, &year, "created", "", &access.user).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(YearEnvelope {
            year: year.into_year(Counts::default(), None),
        }),
    ))
}

/// Change a year's name, dates or working days.
#[utoipa::path(
    patch,
    path = "/v1/academic-years/{id}",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    request_body(content = Value, description = "name?, startDate?, endDate?, workingWeek?, saturdayOff?"),
    responses(
        (status = 200, body = YearEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed and must be reopened first", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<YearEnvelope>, AppError> {
    record_id(&id)?;
    let body = input::year_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    if year.locked {
        return Err(ApiError::conflict("year-closed", LOCKED).into());
    }

    let start = match body.field("startDate") {
        Field::Missing => year.start_date.clone(),
        other => date_field(other, "Start date")?,
    };
    let end = match body.field("endDate") {
        Field::Missing => year.end_date.clone(),
        other => date_field(other, "End date")?,
    };
    if end <= start {
        return Err(invalid("End date must be after the start date.".to_owned()));
    }
    let name = match body.field("name") {
        Field::Missing => year.name.clone(),
        other => label(value(other), 60, "{AcademicYear} name").map_err(invalid)?,
    };
    let week = match body.field("workingWeek") {
        Field::Missing => year.working_week.0.clone(),
        other => working_week_of(value(other)),
    };
    let saturday = match body.field("saturdayOff") {
        Field::Missing => year.saturday_off.clone(),
        Field::Set(Value::String(rule)) if saturday_rule_known(rule) => rule.clone(),
        _ => return Err(invalid("Saturday rule is not recognised.".to_owned())),
    };

    sqlx::query(
        "update academic_year set name = $2, start_date = $3::date, end_date = $4::date, working_week = $5,
                saturday_off = $6, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .bind(&name)
    .bind(&start)
    .bind(&end)
    .bind(Jsonb(&week))
    .bind(&saturday)
    .execute(&mut *conn)
    .await?;
    let row = model::year_of(conn, &access.workspace_id, &id, false).await?;
    tx.commit().await?;
    Ok(Json(YearEnvelope {
        year: row.into_year(Counts::default(), None),
    }))
}

/// Writes down who sits each exam of a year, as the year ends. Safe to run again: rows already
/// written are left alone.
pub(crate) async fn freeze_exams(
    conn: &mut PgConnection,
    year_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into exam_student (exam_id, student_id)
         select e.id, s.id from exam e
           join student s on s.class_id = e.class_id and s.workspace_id = e.workspace_id
          where e.academic_year_id = $1
         on conflict do nothing",
    )
    .bind(year_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Close the current year and make this one current.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/make-current",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    responses(
        (status = 200, description = "The year, now current", body = YearDetailEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is not upcoming, or another became current first", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn make_current(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    if year.status == "current" {
        return Ok(Json(YearDetailEnvelope {
            year: model::detail_for(conn, year).await?,
        }));
    }
    if year.status != "upcoming" {
        return Err(ApiError::conflict(
            "year-not-upcoming",
            "Only an upcoming {academicYear} can be made current.",
        )
        .into());
    }

    let previous: Option<(String, String)> = sqlx::query_as(
        "select id, name from academic_year where workspace_id = $1 and status = 'current' and id <> $2",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?;

    // The year that ends has its exams' students written down first, so what follows (moving them
    // up) cannot change who sat what.
    let ended: Vec<String> = sqlx::query_scalar(
        "update academic_year set status = 'completed', closed_at = now() at time zone 'utc',
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and status = 'current' and id <> $2 returning id",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?;
    for old in &ended {
        freeze_exams(conn, old).await?;
    }
    let switched = sqlx::query(
        "update academic_year set status = 'current', closed_at = null, reopened_at = null,
                updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await;
    if let Err(error) = switched {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict("year-race", RACE).into()
        } else {
            error.into()
        });
    }

    let row = model::year_of(conn, &access.workspace_id, &id, false).await?;
    let reason = previous.map_or_else(String::new, |(_, name)| format!("Closed {name}"));
    model::record(conn, &row, "made_current", &reason, &access.user).await?;
    let detail = model::detail_for(conn, row).await?;
    tx.commit().await?;
    Ok(Json(YearDetailEnvelope { year: detail }))
}
