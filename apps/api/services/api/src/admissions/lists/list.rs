//! The applicants list and the board.

use std::collections::BTreeMap;

use axum::{Json, extract::State};
use domain_institution::admissions::{STAGES, read_sort};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{PgConnection, postgres::PgRow};
use utoipa::ToSchema;

use crate::admissions::{
    input,
    lists::filter::{Filter, Want, applicant_filter, applicant_order},
    model::{Applicant, ApplicantRow, COLUMNS, JOINS},
    policy::AdmissionsView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params},
    state::AppState,
};

/// How many cards each column of the board starts with.
const BOARD_CARDS: i64 = 20;

/// A page of applicants.
#[derive(Debug, Serialize, ToSchema)]
pub struct ApplicantList {
    /// The applicants on this page.
    pub applicants: Vec<Applicant>,
    /// How many match in all.
    pub total: i64,
    /// How many applicants sit at every stage of the road, the stages with none counted as zero.
    pub counts: BTreeMap<String, i64>,
}

/// One stage of the board.
#[derive(Debug, Serialize, ToSchema)]
pub struct Column {
    /// The first cards of the stage, newest first.
    pub applicants: Vec<Applicant>,
    /// How many are at the stage.
    pub total: i64,
}

/// One page of rows that match `filter`, with `extra` columns beside the applicant's own.
pub(in crate::admissions) async fn rows<T>(
    conn: &mut PgConnection,
    filter: &Filter,
    order: &str,
    extra: &str,
    window: (i64, i64),
) -> Result<Vec<T>, sqlx::Error>
where
    T: for<'r> sqlx::FromRow<'r, PgRow> + Send + Unpin,
{
    let at = filter.binds.len();
    let mut query = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS}{extra} {JOINS} where {} order by {order} limit ${} offset ${}",
        filter.sql,
        at + 1,
        at + 2
    )));
    for value in &filter.binds {
        query = query.bind(value);
    }
    query.bind(window.0).bind(window.1).fetch_all(conn).await
}

/// How many applicants a filter matches.
pub(in crate::admissions) async fn count(
    conn: &mut PgConnection,
    filter: &Filter,
) -> Result<i64, sqlx::Error> {
    let mut query = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from applicant where {}",
        filter.sql
    )));
    for value in &filter.binds {
        query = query.bind(value);
    }
    query.fetch_one(conn).await
}

/// How many applicants sit at every stage of the road, the stages with none counted as zero.
pub(in crate::admissions) async fn stage_counts(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<BTreeMap<String, i64>, sqlx::Error> {
    let found: Vec<(String, i64)> = sqlx::query_as(
        "select stage, count(*) from applicant where workspace_id = $1 group by stage",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    let mut counts: BTreeMap<String, i64> = STAGES.iter().map(|s| ((*s).to_owned(), 0)).collect();
    counts.extend(found);
    Ok(counts)
}

/// Applicants, searched, filtered by stage, sorted and paged.
#[utoipa::path(
    get,
    path = "/v1/admissions",
    tag = "admissions",
    params(
        ("q" = Option<String>, Query, description = "Part of a name, a contact person, a phone number or an email (at most 80 characters)"),
        ("stage" = Option<String>, Query, description = "Stages to keep, comma-separated"),
        ("classId" = Option<String>, Query, description = "The group applied for"),
        ("sort" = Option<String>, Query, description = "name, stage, class, source, enquired, applied, phone or recent; a leading - reverses it"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = ApplicantList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn list(
    State(state): State<AppState>,
    access: Permitted<AdmissionsView>,
    params: Params,
) -> Result<Json<ApplicantList>, AppError> {
    let query = input::query(&params, input::applicants_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let filter = applicant_filter(
        &access.workspace_id,
        &Want {
            q: query.text("q"),
            stage: query.text("stage"),
            class_id: query.text("classId"),
            ..Want::default()
        },
    );
    let order = applicant_order(read_sort(query.text("sort")));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let found: Vec<ApplicantRow> =
        rows(conn, &filter, &order, "", (page.limit, page.offset)).await?;
    let total = count(conn, &filter).await?;
    let counts = stage_counts(conn, &access.workspace_id).await?;
    Ok(Json(ApplicantList {
        applicants: found
            .into_iter()
            .map(ApplicantRow::into_applicant)
            .collect(),
        total,
        counts,
    }))
}

/// The first cards of every stage at once, for the board.
#[utoipa::path(
    get,
    path = "/v1/admissions/board",
    tag = "admissions",
    params(
        ("q" = Option<String>, Query, description = "Part of a name, a contact person, a phone number or an email (at most 80 characters)"),
        ("classId" = Option<String>, Query, description = "The group applied for"),
    ),
    responses(
        (status = 200, description = "Every stage by name, each with its first twenty cards, newest first", body = BTreeMap<String, Column>),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn board(
    State(state): State<AppState>,
    access: Permitted<AdmissionsView>,
    params: Params,
) -> Result<Json<BTreeMap<String, Column>>, AppError> {
    let query = input::query(&params, input::board_query)?;
    let order = applicant_order(read_sort(Some("recent")));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let mut columns = BTreeMap::new();
    for stage in STAGES {
        let filter = applicant_filter(
            &access.workspace_id,
            &Want {
                q: query.text("q"),
                stage: Some(stage),
                class_id: query.text("classId"),
                ..Want::default()
            },
        );
        let found: Vec<ApplicantRow> = rows(conn, &filter, &order, "", (BOARD_CARDS, 0)).await?;
        let total = count(conn, &filter).await?;
        columns.insert(
            stage.to_owned(),
            Column {
                applicants: found
                    .into_iter()
                    .map(ApplicantRow::into_applicant)
                    .collect(),
                total,
            },
        );
    }
    Ok(Json(columns))
}

/// One applicant, with their papers.
#[utoipa::path(
    get,
    path = "/v1/admissions/{id}",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    responses(
        (status = 200, body = crate::admissions::model::ApplicantEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn one(
    State(state): State<AppState>,
    access: Permitted<AdmissionsView>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<crate::admissions::model::ApplicantEnvelope>, AppError> {
    crate::http::record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let applicant = crate::admissions::model::get(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(crate::admissions::model::ApplicantEnvelope {
        applicant,
    }))
}
