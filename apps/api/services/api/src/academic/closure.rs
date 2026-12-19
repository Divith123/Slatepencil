//! The end of a year: the checks before closing it, closing, reopening, archiving and restoring.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::years::{ClosureReport, Period, Severity, YearFacts, closure_report, label};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use super::{
    input::{self, value},
    model::{self, YearRow},
    read::YearDetailEnvelope,
    years::freeze_exams,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::policies::SettingsWorkspace,
    shared::workspace_now,
    state::AppState,
};

async fn checks_for(conn: &mut PgConnection, year: &YearRow) -> Result<ClosureReport, AppError> {
    let statuses: Vec<String> =
        sqlx::query_scalar("select status from academic_period where academic_year_id = $1")
            .bind(&year.id)
            .fetch_all(&mut *conn)
            .await?;
    let events: i64 = sqlx::query_scalar(
        "select count(*) from academic_calendar_event where academic_year_id = $1",
    )
    .bind(&year.id)
    .fetch_one(&mut *conn)
    .await?;
    let today = workspace_now::today(conn, &year.workspace_id).await?;
    let periods: Vec<Period> = statuses
        .into_iter()
        .map(|status| Period { status })
        .collect();
    let facts = YearFacts {
        status: &year.status,
        end_date: &year.end_date,
        working_days: year.working_week.0.len(),
        reopened: year.reopened_at.is_some(),
    };
    Ok(closure_report(
        &facts,
        &periods,
        usize::try_from(events).unwrap_or(0),
        &today,
    ))
}

/// What must be true before a year is closed.
#[utoipa::path(
    get,
    path = "/v1/academic-years/{id}/closure-checks",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    responses(
        (status = 200, description = "Blockers and warnings, and whether closing is allowed", body = ClosureReport),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn closure_checks(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<ClosureReport>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, false).await?;
    Ok(Json(checks_for(conn, &year).await?))
}

/// Close a year and lock its records.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/close",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    responses(
        (status = 200, description = "The closed year", body = YearDetailEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A blocking check has not passed yet, or the year is archived", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn close(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    if year.status == "archived" {
        return Err(
            ApiError::conflict("year-archived", "An archived year cannot be closed.").into(),
        );
    }
    let checks = checks_for(conn, &year).await?;
    if !checks.can_close {
        let failing: Vec<&str> = checks
            .items
            .iter()
            .filter(|item| item.severity == Severity::Blocker && !item.ok)
            .map(|item| item.label)
            .collect();
        return Err(ApiError::conflict(
            "not-ready",
            format!("Not ready to close: {}.", failing.join(", ")),
        )
        .into());
    }

    // A year ends once. The list of who sat its exams is written then, while the groups are still
    // as the year left them. A year closed again (after being reopened) keeps that list: the groups
    // have moved on, and writing it again would put this year's students on last year's exams.
    let ended = sqlx::query(
        "update academic_year set status = 'completed', closed_at = now() at time zone 'utc', reopened_at = null,
                updated_at = now() at time zone 'utc' where id = $1 and status <> 'completed'",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    if ended.rows_affected() > 0 {
        freeze_exams(conn, &id).await?;
    } else {
        sqlx::query(
            "update academic_year set closed_at = now() at time zone 'utc', reopened_at = null,
                    updated_at = now() at time zone 'utc' where id = $1",
        )
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    }
    finish(tx, &access, &id, "closed", "").await
}

/// Writes the entry, reads the year back with its detail and commits.
async fn finish(
    mut tx: TenantTx,
    access: &crate::extract::access::Access,
    id: &str,
    action: &str,
    reason: &str,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    let conn = tx.conn();
    let row = model::year_of(conn, &access.workspace_id, id, false).await?;
    model::record(conn, &row, action, reason, &access.user).await?;
    let detail = model::detail_for(conn, row).await?;
    tx.commit().await?;
    Ok(Json(YearDetailEnvelope { year: detail }))
}

/// Open a closed year again for corrections, with a reason.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/reopen",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    request_body(content = Value, description = "reason: why it is being reopened"),
    responses(
        (status = 200, body = YearDetailEnvelope),
        (status = 400, description = "No reason, or too long", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is not closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn reopen(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    record_id(&id)?;
    let body = input::reopen_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, true).await?;
    if year.status != "completed" {
        return Err(ApiError::conflict(
            "year-not-closed",
            "Only a closed {academicYear} can be reopened.",
        )
        .into());
    }
    let why = label(value(body.field("reason")), 240, "Reason")
        .map_err(|m| AppError(ApiError::invalid(m)))?;
    sqlx::query("update academic_year set reopened_at = now() at time zone 'utc', updated_at = now() at time zone 'utc' where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    finish(tx, &access, &id, "reopened", &why).await
}

async fn move_to(
    state: &AppState,
    access: &crate::extract::access::Access,
    id: &str,
    from: &str,
    refusal: (&'static str, &'static str),
    set: &str,
    action: &str,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    record_id(id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, id, true).await?;
    if year.status != from {
        return Err(ApiError::conflict(refusal.0, refusal.1).into());
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update academic_year set {set}, updated_at = now() at time zone 'utc' where id = $1"
    )))
    .bind(id)
    .execute(&mut *conn)
    .await?;
    finish(tx, access, id, action, "").await
}

/// Archive a completed year so it stops cluttering the list.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/archive",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    responses(
        (status = 200, body = YearDetailEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Only a completed year can be archived", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn archive(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    move_to(
        &state,
        &access,
        &id,
        "completed",
        (
            "year-not-completed",
            "Only a completed {academicYear} can be archived.",
        ),
        "status = 'archived', reopened_at = null",
        "archived",
    )
    .await
}

/// Bring an archived year back into the list.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/restore",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    responses(
        (status = 200, body = YearDetailEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Only an archived year can be restored", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn restore(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    move_to(
        &state,
        &access,
        &id,
        "archived",
        (
            "year-not-archived",
            "Only an archived year can be restored.",
        ),
        "status = 'completed'",
        "restored",
    )
    .await
}
