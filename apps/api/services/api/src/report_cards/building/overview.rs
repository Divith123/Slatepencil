//! One group's report cards at a glance: who is in it, how each did across the exams, what has been written.

use axum::{Json, extract::State};
use domain_academic::{exams::entry_of, report_cards::card_percent};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::report_cards::{
    input, model,
    model::{ReportCardReleased, ReportCardTerm, ReportCardYear},
    policy::ReportCardsView,
};
use crate::{
    error::AppError,
    exams::{Only, published_sheets},
    extract::access::Permitted,
    http::Params,
    state::AppState,
};

/// An exam of the group in this stretch, finished or not.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OverviewExam {
    /// The exam.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: Option<String>,
    /// `draft` or `published`.
    pub status: String,
}

/// A student's line in the overview.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OverviewStudent {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their admission number.
    pub admission_number: Option<String>,
    /// Their section.
    pub section_name: Option<String>,
    /// How many published exams they have a result in.
    pub exam_count: usize,
    /// Their overall percentage, or that of their first finished exam.
    #[serde(serialize_with = "domain_academic::exams::wire::optional_number")]
    pub percent: Option<f64>,
    /// The teacher's remark.
    pub teacher_remark: String,
    /// The head's remark.
    pub principal_remark: String,
}

/// One group's report cards.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardsOverview {
    /// The year.
    pub year: ReportCardYear,
    /// The term, or null for the whole year.
    pub term: Option<ReportCardTerm>,
    /// The group.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// Every exam of the group in this stretch, finished or not.
    pub exams: Vec<OverviewExam>,
    /// Who shared the cards with the families, and when; null while they are not shared.
    pub released: Option<ReportCardReleased>,
    /// The students, by name.
    pub students: Vec<OverviewStudent>,
}

/// One group's report cards: its students, results and remarks.
#[utoipa::path(
    get,
    path = "/v1/report-cards",
    tag = "report-cards",
    params(
        ("classId" = Option<String>, Query, description = "The group; with `first=1` and none named, the first group"),
        ("first" = Option<String>, Query, description = "`1` to open on the first group"),
        ("yearId" = Option<String>, Query, description = "The year; the running one by default"),
        ("termId" = Option<String>, Query, description = "A term of that year; the whole year by default"),
    ),
    responses(
        (status = 200, body = ReportCardsOverview),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::report_cards) async fn overview(
    State(state): State<AppState>,
    access: Permitted<ReportCardsView>,
    params: Params,
) -> Result<Json<ReportCardsOverview>, AppError> {
    let query = input::overview_query(&params)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let group = model::group_of(
        conn,
        &access.workspace_id,
        query.text("classId"),
        query.text("first") == Some("1"),
    )
    .await?;
    let model::Scope { year, term } = model::scope(
        conn,
        &access.workspace_id,
        query.text("yearId"),
        query.text("termId"),
    )
    .await?;
    let term_id = term.as_ref().map(|t| t.id.as_str());
    let (from, to) = (
        term.as_ref().map(|t| t.start_date.as_str()),
        term.as_ref().map(|t| t.end_date.as_str()),
    );

    let exams: Vec<OverviewExam> = sqlx::query_as(
        "select id, name, start_date::text as start_date, status from exam
          where class_id = $1 and academic_year_id = $2
            and ($3::text is null or start_date between $3::date and $4::date)
          order by start_date asc nulls last, lower(name), id",
    )
    .bind(&group.id)
    .bind(&year.id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    let sheets = published_sheets(
        conn,
        &access.workspace_id,
        &group.id,
        Only {
            year_id: Some(&year.id),
            from,
            to,
        },
    )
    .await?;
    let roster = model::roster(conn, &access.workspace_id, &group.id, &year).await?;
    let remarks = model::remarks_of(conn, &year.id, term_id).await?;
    let released = model::release_of(conn, &group.id, &year.id, term_id).await?;

    let students = roster
        .into_iter()
        .map(|who| {
            // Earliest first: the sheets come latest first, as a family's list does.
            let entries: Vec<_> = sheets
                .iter()
                .rev()
                .filter_map(|(brief, sheet)| entry_of(brief, sheet, &who.id))
                .collect();
            let written = remarks.iter().find(|(id, _)| *id == who.id).map(|(_, r)| r);
            OverviewStudent {
                exam_count: entries.len(),
                percent: card_percent(&entries),
                teacher_remark: written.map_or_default(|r| r.teacher.clone()),
                principal_remark: written.map_or_default(|r| r.principal.clone()),
                id: who.id,
                name: who.name,
                admission_number: who.admission_number,
                section_name: who.section_name,
            }
        })
        .collect();
    Ok(Json(ReportCardsOverview {
        year,
        term,
        class_id: group.id,
        class_name: group.name,
        exams,
        released,
        students,
    }))
}
