//! A child's published exam results and the report cards the school has shared.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::ChildExamResult;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::portal::{input, model::PortalChild};
use crate::{
    error::AppError,
    exams::{Only, SITS, published_results_of},
    extract::kinds::Parent,
    http::{Params, record_id},
    report_cards::{ReportCard, card_of},
    state::AppState,
};

/// A report card the school has shared, by the year and term it covers.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PortalReleasedCard {
    /// The academic year.
    pub year_id: String,
    /// Its name.
    pub year_name: String,
    /// The term, or null for the whole year.
    pub term_id: Option<String>,
    /// Its name.
    pub term_name: Option<String>,
    /// When the school shared it (UTC, ISO 8601).
    pub released_at: String,
}

/// A child's results in the exams whose results are published, and the shared report cards.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalResults {
    /// The child.
    pub child: PortalChild,
    /// False while the child has not been put in a class, so there are no exams to show.
    pub placed: bool,
    /// Latest exam first.
    pub results: Vec<ChildExamResult>,
    /// The report cards the school has shared, latest first.
    pub report_cards: Vec<PortalReleasedCard>,
}

/// The report cards the school has shared that a student has one in, latest first.
async fn released_for(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    student: &str,
) -> Result<Vec<PortalReleasedCard>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct y.id as year_id, y.name as year_name, y.start_date as year_start,
                p.id as term_id, p.name as term_name, p.start_date as term_start,
                to_char(r.released_at, {iso}) as released_at
           from report_release r
           join academic_year y on y.id = r.academic_year_id
           left join academic_period p on p.id = r.period_id
           join exam e on e.class_id = r.class_id and e.academic_year_id = r.academic_year_id
           join student s on s.id = $2 and s.workspace_id = $1 and ({SITS})
          where r.workspace_id = $1
          order by y.start_date desc, p.start_date desc",
        iso = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#
    )))
    .bind(workspace)
    .bind(student)
    .fetch_all(conn)
    .await
}

/// A child's results in the exams whose results are published.
#[utoipa::path(
    get,
    path = "/v1/portal/children/{id}/results",
    tag = "portal",
    params(("id" = String, Path, description = "The child")),
    responses(
        (status = 200, body = PortalResults),
        (status = 404, description = "Not one of the parent's children", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn results(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalResults>, AppError> {
    record_id(&id)?;
    let found = parent.own_child(&id)?;
    let (child, placed) = (PortalChild::from(found), found.class_id.is_some());
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let results = published_results_of(conn, &parent.workspace_id, &id, Only::default()).await?;
    let report_cards = released_for(conn, &parent.workspace_id, &id).await?;
    Ok(Json(PortalResults {
        child,
        placed,
        results,
        report_cards,
    }))
}

/// A report card the school has shared for one of the parent's children.
#[utoipa::path(
    get,
    path = "/v1/portal/children/{id}/report-card",
    tag = "portal",
    params(
        ("id" = String, Path, description = "The child"),
        ("yearId" = Option<String>, Query, description = "The year; the running one by default"),
        ("termId" = Option<String>, Query, description = "A term of that year; the whole year by default"),
    ),
    responses(
        (status = 200, body = ReportCard),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not one of the parent's children, or the card has not been shared", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn report_card(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<ReportCard>, AppError> {
    record_id(&id)?;
    let query = input::term_scope_query(&params)?;
    parent.own_child(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let card = card_of(
        tx.conn(),
        &parent.workspace_id,
        &id,
        query.text("yearId"),
        query.text("termId"),
    )
    .await?;
    if !card.released {
        return Err(ApiError::not_found("This {reportCard} has not been shared yet.").into());
    }
    Ok(Json(card))
}
