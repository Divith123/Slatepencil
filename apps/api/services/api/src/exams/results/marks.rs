//! Marks in: the marks sheet of a group and saving what was typed into it.

use std::collections::{BTreeMap, HashMap, HashSet};

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::{MarkFact, MarksInput, parse_marks};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::exams::{
    input,
    model::{self, ExamPaper, ExamSitter},
    policy::{ExamsEdit, ExamsView},
    results::trail::{self, CellChange},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, record_id},
    state::AppState,
};

/// One student's row of the marks sheet.
#[derive(Debug, Serialize, ToSchema)]
pub struct MarksStudent {
    /// Who they are.
    #[serde(flatten)]
    pub student: ExamSitter,
    /// What they have in each paper, by paper id; a paper with no entry has none here.
    pub marks: BTreeMap<String, MarkFact>,
}

/// The marks sheet: every student of the group and what they have so far.
#[derive(Debug, Serialize, ToSchema)]
pub struct MarksSheet {
    /// The papers.
    pub papers: Vec<ExamPaper>,
    /// The students, by name.
    pub students: Vec<MarksStudent>,
}

/// How many cells were saved.
#[derive(Debug, Serialize, ToSchema)]
pub struct MarksSaved {
    /// Cells set or cleared.
    pub saved: usize,
}

/// The marks sheet: every student of the group (or one section) and what they have so far.
#[utoipa::path(
    get,
    path = "/v1/exams/{id}/marks",
    tag = "exams",
    params(
        ("id" = String, Path, description = "The exam"),
        ("sectionId" = Option<String>, Query, description = "Only this section's students; `none` for those with no section"),
    ),
    responses(
        (status = 200, body = MarksSheet),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn sheet(
    State(state): State<AppState>,
    access: Permitted<ExamsView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<MarksSheet>, AppError> {
    record_id(&id)?;
    let query = input::section_query(&params)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::find(conn, &access.workspace_id, &id).await?;
    let papers = model::papers_of(conn, &id).await?;
    let students = model::sitters(conn, &row, query.text("sectionId")).await?;
    let paper_ids: Vec<String> = papers.iter().map(|p| p.id.clone()).collect();
    let student_ids: Vec<String> = students.iter().map(|s| s.id.clone()).collect();
    let marks = model::marks_for(conn, &paper_ids, &student_ids).await?;
    let students = students
        .into_iter()
        .map(|student| MarksStudent {
            marks: papers
                .iter()
                .filter_map(|p| {
                    marks
                        .get(&(student.id.clone(), p.id.clone()))
                        .map(|cell| (p.id.clone(), *cell))
                })
                .collect(),
            student,
        })
        .collect();
    Ok(Json(MarksSheet { papers, students }))
}

/// What the last entry for a cell says to do with it.
enum Cell {
    Clear,
    Set { marks: Option<String>, absent: bool },
}

impl Cell {
    fn fact(&self) -> Option<MarkFact> {
        match self {
            Self::Clear => None,
            Self::Set { marks, absent } => Some(MarkFact {
                marks: marks.as_ref().and_then(|m| m.parse().ok()),
                absent: *absent,
            }),
        }
    }
}

/// Reads every entry, in order; the last entry for a cell is the one that counts. Either every entry
/// is understood or the first five problems are returned in one sentence.
fn read_entries(
    entries: &[Value],
    maxima: &HashMap<String, i32>,
    sitters: &HashSet<String>,
) -> Result<BTreeMap<(String, String), Cell>, ApiError> {
    let mut problems: Vec<String> = Vec::new();
    let mut finals: BTreeMap<(String, String), Cell> = BTreeMap::new();
    for (at, entry) in entries.iter().enumerate() {
        let number = at + 1;
        let paper_id = entry
            .get("paperId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let student_id = entry
            .get("studentId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(max) = maxima.get(paper_id) else {
            problems.push(format!(
                "Entry {number}: that {{subject}} is not in this {{exam}}."
            ));
            continue;
        };
        if !sitters.contains(student_id) {
            problems.push(format!(
                "Entry {number}: that {{person}} is not in this {{group}}."
            ));
            continue;
        }
        let cell = match parse_marks(entry.get("value"), i64::from(*max)) {
            MarksInput::Error(message) => {
                problems.push(format!("Entry {number}: {message}"));
                continue;
            }
            MarksInput::Clear => Cell::Clear,
            MarksInput::Absent => Cell::Set {
                marks: None,
                absent: true,
            },
            MarksInput::Marks(value) => Cell::Set {
                marks: Some(format!("{value:.2}")),
                absent: false,
            },
        };
        finals.insert((paper_id.to_owned(), student_id.to_owned()), cell);
    }
    if problems.is_empty() {
        Ok(finals)
    } else {
        Err(ApiError::invalid(
            problems.into_iter().take(5).collect::<Vec<_>>().join(" "),
        ))
    }
}

/// Record marks: a number, A for absent, or empty to take an entry away. Either every cell is
/// accepted or none is, with a message for each that was not. Nothing can change once the results
/// are published. Every change is written to the exam's trail with what the mark was.
#[utoipa::path(
    post,
    path = "/v1/exams/{id}/marks",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    request_body(content = Value, description = "entries: [{ paperId, studentId, value? }], at most 1000"),
    responses(
        (status = 200, body = MarksSaved),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Published, or its year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn save(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<MarksSaved>, AppError> {
    record_id(&id)?;
    let kept = input::marks_body(&body)?;
    let entries = kept.list("entries").cloned().unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    model::assert_editable(&row)?;

    let maxima: HashMap<String, i32> = sqlx::query_as::<_, (String, i32)>(
        "select id, max_marks from exam_paper where exam_id = $1",
    )
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let sitters: HashSet<String> = model::sitters(conn, &row, None)
        .await?
        .into_iter()
        .map(|s| s.id)
        .collect();
    let finals = read_entries(&entries, &maxima, &sitters)?;

    let changes = changes_of(conn, &finals).await?;
    write(conn, &finals).await?;
    trail::marks_changed(conn, &access, &row, &changes).await?;
    tx.commit().await?;
    Ok(Json(MarksSaved {
        saved: finals.len(),
    }))
}

/// Which cells really change: what is stored now against what the save says.
async fn changes_of(
    conn: &mut PgConnection,
    finals: &BTreeMap<(String, String), Cell>,
) -> Result<Vec<CellChange>, sqlx::Error> {
    let papers: Vec<String> = finals.keys().map(|(p, _)| p.clone()).collect();
    let students: Vec<String> = finals.keys().map(|(_, s)| s.clone()).collect();
    let before = model::marks_for(conn, &papers, &students).await?;
    Ok(finals
        .iter()
        .filter_map(|((paper, student), cell)| {
            let was = before.get(&(student.clone(), paper.clone())).copied();
            let now = cell.fact();
            (was != now).then(|| CellChange {
                paper_id: paper.clone(),
                student_id: student.clone(),
                before: was,
                after: now,
            })
        })
        .collect())
}

async fn write(
    conn: &mut PgConnection,
    finals: &BTreeMap<(String, String), Cell>,
) -> Result<(), sqlx::Error> {
    let mut sets: (Vec<String>, Vec<String>, Vec<Option<String>>, Vec<bool>) = Default::default();
    let mut clears: (Vec<String>, Vec<String>) = Default::default();
    for ((paper, student), cell) in finals {
        match cell {
            Cell::Clear => {
                clears.0.push(paper.clone());
                clears.1.push(student.clone());
            }
            Cell::Set { marks, absent } => {
                sets.0.push(paper.clone());
                sets.1.push(student.clone());
                sets.2.push(marks.clone());
                sets.3.push(*absent);
            }
        }
    }
    if !sets.0.is_empty() {
        sqlx::query(
            "insert into exam_mark (paper_id, student_id, marks, absent)
             select p, s, m::numeric, a from unnest($1::text[], $2::text[], $3::text[], $4::bool[]) as t(p, s, m, a)
             on conflict (paper_id, student_id) do update
                set marks = excluded.marks, absent = excluded.absent,
                    updated_at = now() at time zone 'utc'",
        )
        .bind(&sets.0)
        .bind(&sets.1)
        .bind(&sets.2)
        .bind(&sets.3)
        .execute(&mut *conn)
        .await?;
    }
    if !clears.0.is_empty() {
        sqlx::query(
            "delete from exam_mark where (paper_id, student_id) in
               (select p, s from unnest($1::text[], $2::text[]) as t(p, s))",
        )
        .bind(&clears.0)
        .bind(&clears.1)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
