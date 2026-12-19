//! Reading years: the list, the year to offer, and one year with its terms, calendar and history.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::years::{YearSpan, year_after, year_containing};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use super::model::{self, ActivePeriod, Counts, Year, YearDetail, YearRow, year_columns};
use crate::{
    error::AppError, extract::access::Permitted, http::record_id,
    shared::policies::SettingsWorkspace, shared::workspace_now, state::AppState,
};

/// One year with its terms, calendar and history.
#[derive(Debug, Serialize, ToSchema)]
pub struct YearDetailEnvelope {
    /// The year.
    pub year: YearDetail,
}

/// Every year of the institution.
#[derive(Debug, Serialize, ToSchema)]
pub struct YearList {
    /// Newest first.
    pub years: Vec<Year>,
}

/// The years of the institution, newest first.
#[utoipa::path(
    get,
    path = "/v1/academic-years",
    tag = "academic",
    responses(
        (status = 200, description = "Newest year first, with term and calendar counts", body = YearList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<YearList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<(YearRow, i64, i64)> = {
        let sql = format!(
            "select {}, (select count(*) from academic_period where academic_year_id = y.id) as periods,
                    (select count(*) from academic_calendar_event where academic_year_id = y.id) as events
               from academic_year y where y.workspace_id = $1 order by y.start_date desc, y.id",
            year_columns("y")
        );
        let raw = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(&access.workspace_id)
            .fetch_all(&mut *conn)
            .await?;
        raw.iter()
            .map(|r| {
                use sqlx::{FromRow, Row};
                Ok((
                    YearRow::from_row(r)?,
                    r.try_get("periods")?,
                    r.try_get("events")?,
                ))
            })
            .collect::<Result<_, sqlx::Error>>()?
    };
    let active: Vec<(String, ActivePeriod)> = sqlx::query(
        "select academic_year_id, id, name, start_date::text as start_date, end_date::text as end_date
           from academic_period where status = 'active'
            and academic_year_id in (select id from academic_year where workspace_id = $1)",
    )
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?
    .iter()
    .map(|r| {
        use sqlx::{FromRow, Row};
        Ok((r.try_get("academic_year_id")?, ActivePeriod::from_row(r)?))
    })
    .collect::<Result<_, sqlx::Error>>()?;

    let years = rows
        .into_iter()
        .map(|(row, periods, events)| {
            let running = active
                .iter()
                .find(|(year, _)| *year == row.id)
                .map(|(_, p)| p.clone());
            row.into_year(Counts { periods, events }, running)
        })
        .collect();
    Ok(Json(YearList { years }))
}

/// The year to offer when one is added.
#[utoipa::path(
    get,
    path = "/v1/academic-years/suggestion",
    tag = "academic",
    responses(
        (status = 200, description = "The twelve months after the latest year, or the usual year of the country", body = YearSpan),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn suggestion(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<YearSpan>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let country: Option<String> =
        sqlx::query_scalar("select country_code from workspace where id = $1")
            .bind(&access.workspace_id)
            .fetch_optional(&mut *conn)
            .await?;
    let latest: Option<String> = sqlx::query_scalar(
        "select end_date::text from academic_year where workspace_id = $1 order by end_date desc limit 1",
    )
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let span = match latest {
        Some(end) => year_after(&end),
        None => year_containing(
            country.as_deref().unwrap_or(""),
            &workspace_now::today(conn, &access.workspace_id).await?,
        ),
    };
    span.map(Json).ok_or(AppError(ApiError::Internal))
}

/// One year with its terms, calendar and recent history.
#[utoipa::path(
    get,
    path = "/v1/academic-years/{id}",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    responses(
        (status = 200, body = YearDetailEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn detail(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<YearDetailEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = model::year_of(conn, &access.workspace_id, &id, false).await?;
    Ok(Json(YearDetailEnvelope {
        year: model::detail_for(conn, year).await?,
    }))
}
