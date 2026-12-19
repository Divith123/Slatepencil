//! Results worked out from marks, for one exam and for the published exams a report card reads.

use std::collections::BTreeMap;

use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::{
    ChildExamResult, ExamBrief, PaperFacts, ResultsSheet, SheetRow, compute_results, entry_of,
    summarise,
};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use crate::exams::{
    input,
    model::{self, ExamRow},
    policy::ExamsView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, record_id},
    state::AppState,
};

/// The results of an exam for everyone who sits it (or one section), ranked over the whole group.
/// A rank is a place in the whole group, so it is worked out over everyone and then narrowed.
pub(crate) async fn build(
    conn: &mut PgConnection,
    exam: &ExamRow,
    section: Option<&str>,
) -> Result<ResultsSheet, sqlx::Error> {
    let papers = model::papers_of(conn, &exam.id).await?;
    let everyone = model::sitters(conn, exam, None).await?;
    let paper_ids: Vec<String> = papers.iter().map(|p| p.id.clone()).collect();
    let student_ids: Vec<String> = everyone.iter().map(|s| s.id.clone()).collect();
    let marks = model::marks_for(conn, &paper_ids, &student_ids).await?;
    let facts: Vec<PaperFacts> = papers
        .iter()
        .map(|p| PaperFacts {
            id: p.id.clone(),
            max_marks: i64::from(p.max_marks),
            pass_marks: i64::from(p.pass_marks),
        })
        .collect();
    let found =
        |student: &str, paper: &str| marks.get(&(student.to_owned(), paper.to_owned())).copied();
    let computed = compute_results(&facts, &student_ids, &found, exam.scale());
    let shown: Option<Vec<String>> = match section.filter(|s| !s.is_empty()) {
        Some(_) => Some(
            model::sitters(conn, exam, section)
                .await?
                .into_iter()
                .map(|s| s.id)
                .collect(),
        ),
        None => None,
    };
    let rows: Vec<SheetRow> = computed
        .into_iter()
        .filter(|result| {
            shown
                .as_ref()
                .is_none_or(|ids| ids.contains(&result.student_id))
        })
        .map(|result| {
            let who = everyone.iter().find(|s| s.id == result.student_id);
            let own: BTreeMap<_, _> = papers
                .iter()
                .filter_map(|p| {
                    marks
                        .get(&(result.student_id.clone(), p.id.clone()))
                        .map(|cell| (p.id.clone(), *cell))
                })
                .collect();
            SheetRow {
                name: who.map_or_default(|s| s.name.clone()),
                admission_number: who.and_then(|s| s.admission_number.clone()),
                section_name: who.and_then(|s| s.section_name.clone()),
                marks: own,
                result,
            }
        })
        .collect();
    let summary = summarise(&rows.iter().map(|r| r.result.clone()).collect::<Vec<_>>());
    Ok(ResultsSheet {
        papers: papers.into_iter().map(Into::into).collect(),
        results: rows,
        summary,
    })
}

/// Each student's total, grade, pass or fail and rank (`sectionId` narrows the rows, not the ranks).
#[utoipa::path(
    get,
    path = "/v1/exams/{id}/results",
    tag = "exams",
    params(
        ("id" = String, Path, description = "The exam"),
        ("sectionId" = Option<String>, Query, description = "Only this section's students; `none` for those with no section"),
    ),
    responses(
        (status = 200, body = ResultsSheet),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn results(
    State(state): State<AppState>,
    access: Permitted<ExamsView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<ResultsSheet>, AppError> {
    record_id(&id)?;
    let query = input::section_query(&params)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::find(conn, &access.workspace_id, &id).await?;
    Ok(Json(build(conn, &row, query.text("sectionId")).await?))
}

/// Which published exams to read: of one year, or a stretch of it (by the day each starts).
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Only<'a> {
    /// The year.
    pub(crate) year_id: Option<&'a str>,
    /// The first start day.
    pub(crate) from: Option<&'a str>,
    /// The last start day.
    pub(crate) to: Option<&'a str>,
}

fn brief(row: &ExamRow) -> ExamBrief {
    ExamBrief {
        id: row.id.clone(),
        year_id: row.year_id.clone(),
        name: row.name.clone(),
        start_date: row.start_date.clone(),
        end_date: row.end_date.clone(),
        grade_scale: row.grade_scale.clone(),
    }
}

const PUBLISHED: &str = "e.workspace_id = $1 and e.status = 'published'
    and ($2::text is null or e.academic_year_id = $2)
    and ($3::text is null or e.start_date >= $3::date)
    and ($4::text is null or e.start_date <= $4::date)";
const LATEST_FIRST: &str = "order by e.start_date desc nulls last, lower(e.name), e.id";

/// The published exams of one group in a year, or a stretch of it, latest first, each with its results.
pub(crate) async fn published_sheets(
    conn: &mut PgConnection,
    workspace_id: &str,
    class_id: &str,
    only: Only<'_>,
) -> Result<Vec<(ExamBrief, ResultsSheet)>, sqlx::Error> {
    let sql = format!(
        "{} where {PUBLISHED} and e.class_id = $5 {LATEST_FIRST}",
        model::EXAM_SELECT
    );
    let exams: Vec<ExamRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(workspace_id)
        .bind(only.year_id)
        .bind(only.from)
        .bind(only.to)
        .bind(class_id)
        .fetch_all(&mut *conn)
        .await?;
    let mut sheets = Vec::with_capacity(exams.len());
    for exam in &exams {
        sheets.push((brief(exam), build(conn, exam, None).await?));
    }
    Ok(sheets)
}

/// A student's result in each exam they sat whose results are published, latest first: those of
/// their group now, and those of years that have closed, wherever they have gone since. Nothing in
/// draft is ever included, whatever has been entered.
pub(crate) async fn published_results_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    student_id: &str,
    only: Only<'_>,
) -> Result<Vec<ChildExamResult>, sqlx::Error> {
    let sql = format!(
        "{} join student s on s.id = $5 and s.workspace_id = e.workspace_id
          where {PUBLISHED} and ({}) {LATEST_FIRST}",
        model::EXAM_SELECT,
        model::SITS
    );
    let exams: Vec<ExamRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(workspace_id)
        .bind(only.year_id)
        .bind(only.from)
        .bind(only.to)
        .bind(student_id)
        .fetch_all(&mut *conn)
        .await?;
    let mut entries = Vec::new();
    for exam in &exams {
        let sheet = build(conn, exam, None).await?;
        entries.extend(entry_of(&brief(exam), &sheet, student_id));
    }
    Ok(entries)
}
