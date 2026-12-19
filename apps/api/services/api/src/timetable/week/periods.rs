//! The slots of the school day: listed, added, changed, removed and laid out at once.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::timetable::{PeriodFields, Span, lay_out_day, overlaps, settle_period};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::timetable::{
    input,
    model::{self, TimetablePeriod},
    policy::{TimetableDelete, TimetableEdit, TimetableView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

/// The slots of the school day, earliest first.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetablePeriodList {
    /// The slots.
    pub periods: Vec<TimetablePeriod>,
}

/// One slot.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetablePeriodEnvelope {
    /// The slot.
    pub period: TimetablePeriod,
}

/// What removing a slot or a subject took with it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimetableRemoved {
    /// How many lessons went with it.
    pub removed_lessons: i64,
}

/// Serialises the changes to one institution's periods, so two requests cannot both pass a check
/// the other is about to invalidate.
async fn hold_periods(conn: &mut PgConnection, workspace: &str) -> Result<(), AppError> {
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("periods:{workspace}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// Refuses a slot that shares time with another one.
async fn check_room(
    conn: &mut PgConnection,
    workspace: &str,
    own: Option<&str>,
    next: &Span,
) -> Result<(), AppError> {
    let others: Vec<(String, String, String)> = sqlx::query_as(
        "select name, start_time, end_time from period
          where workspace_id = $1 and ($2::text is null or id <> $2) order by start_time, id",
    )
    .bind(workspace)
    .bind(own)
    .fetch_all(conn)
    .await?;
    let clash = others.into_iter().find(|(_, start_time, end_time)| {
        overlaps(
            &Span {
                start_time: start_time.clone(),
                end_time: end_time.clone(),
            },
            next,
        )
    });
    match clash {
        Some((name, start, end)) => Err(ApiError::conflict(
            "period-overlap",
            format!(
                "That overlaps {}, which runs {start} to {end}.",
                escape_braces(&name)
            ),
        )
        .into()),
        None => Ok(()),
    }
}

fn name_taken(error: sqlx::Error) -> AppError {
    if is_unique_violation(&error) {
        ApiError::conflict(
            "period-name-taken",
            "There is already {a period} with that name.",
        )
        .into()
    } else {
        error.into()
    }
}

/// The slots of the school day, earliest first.
#[utoipa::path(
    get,
    path = "/v1/timetable/periods",
    tag = "timetable",
    responses(
        (status = 200, body = TimetablePeriodList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn list(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
) -> Result<Json<TimetablePeriodList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let periods = model::periods(tx.conn(), &access.workspace_id).await?;
    Ok(Json(TimetablePeriodList { periods }))
}

/// Add a slot to the school day. It may not share time with another.
#[utoipa::path(
    post,
    path = "/v1/timetable/periods",
    tag = "timetable",
    request_body(content = Value, description = "name, startTime and endTime; isBreak?"),
    responses(
        (status = 201, body = TimetablePeriodEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It overlaps another slot, or the name is taken", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn create(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TimetablePeriodEnvelope>), AppError> {
    let kept = input::period_body(&body)?;
    let changes = settle_period(None, &input::period_input(&kept)).map_err(ApiError::invalid)?;
    let (Some(name), Some(start_time), Some(end_time)) =
        (changes.name, changes.start_time, changes.end_time)
    else {
        return Err(ApiError::invalid("Give the {period} a name, a start and an end.").into());
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    hold_periods(conn, &access.workspace_id).await?;
    let span = Span {
        start_time: start_time.clone(),
        end_time: end_time.clone(),
    };
    check_room(conn, &access.workspace_id, None, &span).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into period (id, workspace_id, name, start_time, end_time, is_break) values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&name)
    .bind(&start_time)
    .bind(&end_time)
    .bind(changes.is_break.unwrap_or(false))
    .execute(&mut *conn)
    .await
    .map_err(name_taken)?;
    let period = model::period(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(TimetablePeriodEnvelope { period }),
    ))
}

/// Change a slot's name, times or kind. A slot with lessons in it cannot become a break.
#[utoipa::path(
    patch,
    path = "/v1/timetable/periods/{id}",
    tag = "timetable",
    params(("id" = String, Path, description = "The slot")),
    request_body(content = Value, description = "name?, startTime?, endTime?, isBreak?"),
    responses(
        (status = 200, body = TimetablePeriodEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It overlaps another slot, the name is taken, or lessons are set in it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn update(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TimetablePeriodEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::period_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    hold_periods(conn, &access.workspace_id).await?;
    let current = model::period(conn, &access.workspace_id, &id).await?;
    let stands = PeriodFields {
        start_time: current.start_time.clone(),
        end_time: current.end_time.clone(),
    };
    let changes =
        settle_period(Some(&stands), &input::period_input(&kept)).map_err(ApiError::invalid)?;
    if changes.is_break == Some(true) && current.lessons > 0 {
        return Err(ApiError::conflict(
            "period-has-lessons",
            "Lessons are set in this {period}. Clear them before making it a break.",
        )
        .into());
    }
    let next = Span {
        start_time: changes.start_time.clone().unwrap_or(current.start_time),
        end_time: changes.end_time.clone().unwrap_or(current.end_time),
    };
    check_room(conn, &access.workspace_id, Some(&id), &next).await?;
    if !changes.is_empty() {
        sqlx::query(
            "update period set name = coalesce($2, name), start_time = coalesce($3, start_time),
                    end_time = coalesce($4, end_time), is_break = coalesce($5, is_break),
                    updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&id)
        .bind(&changes.name)
        .bind(&changes.start_time)
        .bind(&changes.end_time)
        .bind(changes.is_break)
        .execute(&mut *conn)
        .await
        .map_err(name_taken)?;
    }
    let period = model::period(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(TimetablePeriodEnvelope { period }))
}

/// Remove a slot and the lessons set in it.
#[utoipa::path(
    delete,
    path = "/v1/timetable/periods/{id}",
    tag = "timetable",
    params(("id" = String, Path, description = "The slot")),
    responses(
        (status = 200, body = TimetableRemoved),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn remove(
    State(state): State<AppState>,
    access: Permitted<TimetableDelete>,
    Path(id): Path<String>,
) -> Result<Json<TimetableRemoved>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = model::period(conn, &access.workspace_id, &id).await?;
    sqlx::query("delete from period where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(TimetableRemoved {
        removed_lessons: current.lessons,
    }))
}

/// Lay out a whole school day at once: lessons of one length from a start time, with an optional
/// break. Only for an institution that has no slots yet; `dryRun` shows the day without saving it.
#[utoipa::path(
    post,
    path = "/v1/timetable/periods/generate",
    tag = "timetable",
    request_body(content = Value, description = "start, lessonMinutes, lessons; breakAfter?, breakMinutes?, dryRun?"),
    responses(
        (status = 200, body = TimetablePeriodList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The institution already has slots", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn generate(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<TimetablePeriodList>, AppError> {
    let asked = input::generate_request(&input::generate_body(&body)?);
    let plan = lay_out_day(
        asked.start.as_deref(),
        asked.lesson_minutes,
        asked.lessons,
        asked.break_after,
        asked.break_minutes,
    )
    .map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    hold_periods(conn, &access.workspace_id).await?;
    if !model::periods(conn, &access.workspace_id).await?.is_empty() {
        return Err(ApiError::conflict(
            "periods-exist",
            "This {institution} already has {period.many}. Remove them first.",
        )
        .into());
    }
    if asked.dry_run {
        let periods = plan
            .into_iter()
            .enumerate()
            .map(|(index, slot)| TimetablePeriod {
                id: format!("preview-{index}"),
                name: slot.name,
                start_time: slot.start_time,
                end_time: slot.end_time,
                is_break: slot.is_break,
                lessons: 0,
            })
            .collect();
        return Ok(Json(TimetablePeriodList { periods }));
    }
    for slot in &plan {
        sqlx::query(
            "insert into period (id, workspace_id, name, start_time, end_time, is_break) values ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&access.workspace_id)
        .bind(&slot.name)
        .bind(&slot.start_time)
        .bind(&slot.end_time)
        .bind(slot.is_break)
        .execute(&mut *conn)
        .await?;
    }
    let periods = model::periods(conn, &access.workspace_id).await?;
    tx.commit().await?;
    Ok(Json(TimetablePeriodList { periods }))
}
