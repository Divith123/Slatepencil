//! Reading exams: the list, one exam, and what a screen needs to set one up.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::{Scale, all_scales};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{
    input,
    model::{self, EXAM_SELECT, Exam, ExamDetail, ExamRow},
    policy::ExamsView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern, record_id, search_text},
    state::AppState,
};

/// A page of exams.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamList {
    /// The exams on this page.
    pub exams: Vec<Exam>,
    /// How many match in all.
    pub total: i64,
}

/// One exam with its papers.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamEnvelope {
    /// The exam.
    pub exam: ExamDetail,
}

/// A term of a year.
#[derive(Debug, Serialize, ToSchema, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExamTerm {
    /// The term.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
}

/// A year exams are filed under.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamYear {
    /// The year.
    pub id: String,
    /// Its name.
    pub name: String,
    /// `upcoming`, `current`, `completed` or `archived`.
    pub status: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
    /// How many exams are filed under it.
    pub exams: i32,
    /// Its terms, in order.
    pub terms: Vec<ExamTerm>,
}

/// The years exams are filed under, newest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamYears {
    /// The years.
    pub years: Vec<ExamYear>,
    /// The year that is running, if any.
    pub current_id: Option<String>,
}

/// The grading scales an exam can use.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamScales {
    /// The scales, in the order to show them.
    pub scales: &'static [Scale],
}

/// A subject an exam can have a paper in.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct ExamSubject {
    /// The subject.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its code.
    pub code: String,
}

/// The subjects an exam can have a paper in.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamSubjects {
    /// Every subject the institution has set up, by name.
    pub subjects: Vec<ExamSubject>,
}

/// `name`, `-start` and the like: anything else is the group order, by group and then by name.
fn order_by(sort: Option<&str>) -> String {
    let raw = sort.unwrap_or_default();
    let descending = raw.starts_with('-');
    let word = raw.strip_prefix('-').unwrap_or(raw);
    let (key, descending) = if ["class", "name", "start", "status"].contains(&word) {
        (word, descending)
    } else {
        ("class", false)
    };
    let dir = if descending {
        "desc nulls last"
    } else {
        "asc nulls last"
    };
    let by_group = format!("c.position {dir}, lower(c.name) {dir}");
    let by_name = format!("lower(e.name) {dir}");
    let order = match key {
        "name" => format!("{by_name}, {by_group}"),
        "start" => format!("e.start_date {dir}, {by_group}, {by_name}"),
        "status" => format!("e.status {dir}, {by_group}, {by_name}"),
        _ => format!("{by_group}, {by_name}"),
    };
    format!("{order}, e.id")
}

const FILTER: &str = "e.workspace_id = $1
    and ($2::text is null or e.name ilike $2)
    and ($3::text is null or e.class_id = $3)
    and ($4::text is null or e.academic_year_id = $4)
    and (not $5 or e.academic_year_id = coalesce(
         (select id from academic_year where workspace_id = $1 and status = 'current' limit 1), e.academic_year_id))
    and ($6::text is null or e.status = $6)";

/// Exams, searched, filtered by group, year and status, and paged.
#[utoipa::path(
    get,
    path = "/v1/exams",
    tag = "exams",
    params(
        ("q" = Option<String>, Query, description = "Part of a name (at most 80 characters)"),
        ("classId" = Option<String>, Query, description = "Only this group's exams"),
        ("yearId" = Option<String>, Query, description = "A year's id, or `current` for the one running"),
        ("status" = Option<String>, Query, description = "`draft` or `published`; anything else filters nothing"),
        ("sort" = Option<String>, Query, description = "`class`, `name`, `start` or `status`, with `-` for descending"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = ExamList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<ExamsView>,
    params: Params,
) -> Result<Json<ExamList>, AppError> {
    let query = input::exams_query(&params)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let search = search_text(query.text("q"));
    let pattern = (!search.is_empty()).then(|| like_pattern(&search));
    let year = query.text("yearId").filter(|y| !y.is_empty());
    let status = query
        .text("status")
        .filter(|s| matches!(*s, "draft" | "published"));
    let class = query.text("classId").filter(|c| !c.is_empty());
    let explicit_year = year.filter(|y| *y != "current");
    let sql = format!(
        "{EXAM_SELECT} where {FILTER} order by {} limit $7 offset $8",
        order_by(query.text("sort"))
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<ExamRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&access.workspace_id)
        .bind(&pattern)
        .bind(class)
        .bind(explicit_year)
        .bind(year == Some("current"))
        .bind(status)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(&mut *conn)
        .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from exam e where {FILTER}"
    )))
    .bind(&access.workspace_id)
    .bind(&pattern)
    .bind(class)
    .bind(explicit_year)
    .bind(year == Some("current"))
    .bind(status)
    .fetch_one(&mut *conn)
    .await?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut progress = model::progress_of(conn, &access.workspace_id, &ids).await?;
    let exams = rows
        .into_iter()
        .map(|row| {
            let counted = progress.remove(&row.id).unwrap_or(model::ExamProgress {
                papers: 0,
                students: 0,
                entered: 0,
                expected: 0,
            });
            row.into_exam(counted)
        })
        .collect();
    Ok(Json(ExamList { exams, total }))
}

#[derive(FromRow)]
struct YearRow {
    id: String,
    name: String,
    status: String,
    start_date: String,
    end_date: String,
}

#[derive(FromRow)]
struct TermRow {
    year_id: String,
    #[sqlx(flatten)]
    term: ExamTerm,
}

/// The academic years exams are filed under, newest first, with their terms, and which one is running.
#[utoipa::path(
    get,
    path = "/v1/exams/years",
    tag = "exams",
    responses(
        (status = 200, body = ExamYears),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn years(
    State(state): State<AppState>,
    access: Permitted<ExamsView>,
) -> Result<Json<ExamYears>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let years: Vec<YearRow> = sqlx::query_as(
        "select id, name, status, start_date::text as start_date, end_date::text as end_date
           from academic_year where workspace_id = $1 order by start_date desc, id",
    )
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let terms: Vec<TermRow> = sqlx::query_as(
        "select p.academic_year_id as year_id, p.id, p.name, p.start_date::text as start_date, p.end_date::text as end_date
           from academic_period p join academic_year y on y.id = p.academic_year_id
          where y.workspace_id = $1 order by p.sequence, p.id",
    )
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let counts: Vec<(String, i32)> = sqlx::query_as(
        "select academic_year_id, count(*)::int from exam where workspace_id = $1 group by academic_year_id",
    )
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let current_id = years
        .iter()
        .find(|y| y.status == "current")
        .map(|y| y.id.clone());
    let years = years
        .into_iter()
        .map(|year| ExamYear {
            exams: counts
                .iter()
                .find(|(id, _)| *id == year.id)
                .map_or(0, |(_, n)| *n),
            terms: terms
                .iter()
                .filter(|t| t.year_id == year.id)
                .map(|t| t.term.clone())
                .collect(),
            id: year.id,
            name: year.name,
            status: year.status,
            start_date: year.start_date,
            end_date: year.end_date,
        })
        .collect();
    Ok(Json(ExamYears { years, current_id }))
}

/// The grading scales an exam can use.
#[utoipa::path(
    get,
    path = "/v1/exams/scales",
    tag = "exams",
    responses(
        (status = 200, body = ExamScales),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn scales(_access: Permitted<ExamsView>) -> Json<ExamScales> {
    Json(ExamScales {
        scales: all_scales(),
    })
}

/// The subjects an exam can have a paper in: every subject the institution has set up.
#[utoipa::path(
    get,
    path = "/v1/exams/subjects",
    tag = "exams",
    responses(
        (status = 200, body = ExamSubjects),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn subjects(
    State(state): State<AppState>,
    access: Permitted<ExamsView>,
) -> Result<Json<ExamSubjects>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let subjects = sqlx::query_as(
        "select id, name, code from subject where workspace_id = $1 order by lower(name), id",
    )
    .bind(&access.workspace_id)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(ExamSubjects { subjects }))
}

/// One exam, with its papers.
#[utoipa::path(
    get,
    path = "/v1/exams/{id}",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    responses(
        (status = 200, body = ExamEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<ExamsView>,
    Path(id): Path<String>,
) -> Result<Json<ExamEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let exam = model::detail(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(ExamEnvelope { exam }))
}
