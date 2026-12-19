//! What the exam routes return, and the reads every one of them starts from.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_academic::exams::{MarkFact, ScaleId, SheetPaper};
use domain_core::names::full_name;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// The students who sat (or sit) the exam `e` of the year `y`: written down once its year has
/// closed, otherwise whoever is in the group.
pub(crate) const SITS: &str = "case when y.status in ('completed', 'archived')
         then exists (select 1 from exam_student es where es.exam_id = e.id and es.student_id = s.id)
         else s.class_id = e.class_id end";

pub(super) const NOT_FOUND: &str = "That {exam} was not found.";

/// How far the marking has got.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExamProgress {
    /// Papers in the exam.
    pub papers: i64,
    /// Students who sit it.
    pub students: i64,
    /// Marks in, of those the students and papers call for.
    pub entered: i64,
    /// Marks the papers and students call for.
    pub expected: i64,
}

/// An exam of one group in one year.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Exam {
    /// The exam.
    pub id: String,
    /// The group.
    pub class_id: String,
    /// The group's name.
    pub class_name: String,
    /// The year.
    pub year_id: String,
    /// The year's name.
    pub year_name: String,
    /// The year is closed: nothing about the exam can change until it is reopened.
    pub locked: bool,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: Option<String>,
    /// Last day.
    pub end_date: Option<String>,
    /// `letter`, `points10`, `gpa4` or `percent`.
    pub grade_scale: ScaleId,
    /// `draft` while marks are entered, `published` once the families may see them.
    pub status: String,
    /// How far the marking has got.
    pub progress: ExamProgress,
}

/// A paper of an exam.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExamPaper {
    /// The paper.
    pub id: String,
    /// The subject.
    pub subject_id: String,
    /// The subject's name.
    pub subject_name: String,
    /// The subject's code.
    pub subject_code: String,
    /// The marks available.
    pub max_marks: i32,
    /// The marks that pass.
    pub pass_marks: i32,
    /// The day it is sat.
    pub exam_date: Option<String>,
}

impl From<ExamPaper> for SheetPaper {
    fn from(p: ExamPaper) -> Self {
        Self {
            id: p.id,
            subject_id: p.subject_id,
            subject_name: p.subject_name,
            subject_code: p.subject_code,
            max_marks: i64::from(p.max_marks),
            pass_marks: i64::from(p.pass_marks),
            exam_date: p.exam_date,
        }
    }
}

/// An exam with its papers.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExamDetail {
    /// The exam.
    #[serde(flatten)]
    pub exam: Exam,
    /// Its papers, in order.
    pub papers: Vec<ExamPaper>,
}

/// An exam as stored, with the group and the year it belongs to.
#[derive(Debug, Clone, FromRow)]
pub(crate) struct ExamRow {
    pub(crate) id: String,
    pub(crate) workspace_id: String,
    pub(crate) class_id: String,
    pub(crate) class_name: String,
    pub(crate) year_id: String,
    pub(crate) year_name: String,
    pub(crate) locked: bool,
    pub(crate) name: String,
    pub(crate) start_date: Option<String>,
    pub(crate) end_date: Option<String>,
    pub(crate) grade_scale: String,
    pub(crate) status: String,
}

impl ExamRow {
    pub(crate) fn scale(&self) -> ScaleId {
        ScaleId::parse(&self.grade_scale).unwrap_or(ScaleId::Letter)
    }

    pub(super) fn into_exam(self, progress: ExamProgress) -> Exam {
        Exam {
            grade_scale: self.scale(),
            id: self.id,
            class_id: self.class_id,
            class_name: self.class_name,
            year_id: self.year_id,
            year_name: self.year_name,
            locked: self.locked,
            name: self.name,
            start_date: self.start_date,
            end_date: self.end_date,
            status: self.status,
            progress,
        }
    }
}

/// The columns of an exam with its group and year, over `exam e`, `school_class c`, `academic_year y`.
pub(super) const EXAM_SELECT: &str = "select e.id, e.workspace_id, e.class_id, c.name as class_name,
        e.academic_year_id as year_id, y.name as year_name,
        (y.closed_at is not null and y.reopened_at is null) as locked,
        e.name, e.start_date::text as start_date, e.end_date::text as end_date, e.grade_scale, e.status
   from exam e
   join school_class c on c.id = e.class_id
   join academic_year y on y.id = e.academic_year_id";

/// The exam, joined to its group and year, or a 404.
pub(crate) async fn find(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<ExamRow, AppError> {
    let sql = format!("{EXAM_SELECT} where e.id = $1 and e.workspace_id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiError::not_found(NOT_FOUND).into())
}

/// The exam, held for the rest of the transaction so marks and publishing cannot cross. The row is
/// locked in its own statement and read afterwards, so what is decided on is what the last writer left.
pub(crate) async fn lock(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<ExamRow, AppError> {
    sqlx::query("select 1 from exam where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(NOT_FOUND))?;
    find(conn, workspace_id, id).await
}

/// Nothing about an exam changes once its year is closed, or while its results are published.
pub(crate) fn assert_editable(row: &ExamRow) -> Result<(), ApiError> {
    if row.locked {
        return Err(closed(row));
    }
    if row.status == "published" {
        return Err(ApiError::conflict(
            "results-published",
            "The results are published. Take them back to a draft before changing anything.",
        ));
    }
    Ok(())
}

pub(crate) fn closed(row: &ExamRow) -> ApiError {
    ApiError::conflict(
        "year-closed",
        format!(
            "This {{exam}} belongs to {}, which is closed. Reopen the year to change it.",
            domain_core::text::escape_braces(&row.year_name)
        ),
    )
}

#[derive(FromRow)]
struct ProgressRow {
    id: String,
    papers: i32,
    students: i32,
    entered: i32,
}

/// Papers, students and marks in, for the exams given, counting only those who sat each.
pub(super) async fn progress_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    ids: &[String],
) -> Result<HashMap<String, ExamProgress>, sqlx::Error> {
    let sql = format!(
        "select e.id,
                (select count(*) from exam_paper p where p.exam_id = e.id)::int as papers,
                (select count(*) from student s where s.workspace_id = e.workspace_id and ({SITS}))::int as students,
                (select count(*) from exam_mark m
                   join exam_paper p on p.id = m.paper_id
                   join student s on s.id = m.student_id
                  where p.exam_id = e.id and ({SITS}))::int as entered
           from exam e join academic_year y on y.id = e.academic_year_id
          where e.workspace_id = $1 and e.id = any($2)"
    );
    let rows: Vec<ProgressRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(workspace_id)
        .bind(ids)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let (papers, students) = (i64::from(r.papers), i64::from(r.students));
            (
                r.id,
                ExamProgress {
                    papers,
                    students,
                    entered: i64::from(r.entered),
                    expected: papers * students,
                },
            )
        })
        .collect())
}

/// The papers of an exam, in order.
pub(crate) async fn papers_of(
    conn: &mut PgConnection,
    exam_id: &str,
) -> Result<Vec<ExamPaper>, sqlx::Error> {
    sqlx::query_as(
        "select p.id, p.subject_id, s.name as subject_name, s.code as subject_code, p.max_marks, p.pass_marks,
                p.exam_date::text as exam_date
           from exam_paper p join subject s on s.id = p.subject_id
          where p.exam_id = $1
          order by p.position, s.name, p.id",
    )
    .bind(exam_id)
    .fetch_all(conn)
    .await
}

/// One exam with its papers and how far the marking has got: what every detail screen shows.
pub(crate) async fn detail(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<ExamDetail, AppError> {
    let row = find(&mut *conn, workspace_id, id).await?;
    let papers = papers_of(&mut *conn, id).await?;
    let progress = progress_of(conn, workspace_id, &[id.to_owned()])
        .await?
        .remove(id)
        .unwrap_or(ExamProgress {
            papers: 0,
            students: 0,
            entered: 0,
            expected: 0,
        });
    Ok(ExamDetail {
        exam: row.into_exam(progress),
        papers,
    })
}

/// A student who sits an exam.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExamSitter {
    /// The student.
    pub id: String,
    /// Their name.
    #[sqlx(skip)]
    pub name: String,
    /// Their admission number.
    pub admission_number: Option<String>,
    /// Their section.
    pub section_id: Option<String>,
    /// The section's name.
    pub section_name: Option<String>,
    #[serde(skip)]
    first_name: String,
    #[serde(skip)]
    last_name: Option<String>,
}

/// The students who sit an exam, narrowed to a section when one is named (`none` for those with
/// no section), by first name then last name.
pub(crate) async fn sitters(
    conn: &mut PgConnection,
    exam: &ExamRow,
    section: Option<&str>,
) -> Result<Vec<ExamSitter>, sqlx::Error> {
    let sql = format!(
        "select s.id, s.admission_number, s.section_id, cs.name as section_name, s.first_name, s.last_name
           from student s
           join exam e on e.id = $2 and e.workspace_id = s.workspace_id
           join academic_year y on y.id = e.academic_year_id
           left join class_section cs on cs.id = s.section_id
          where s.workspace_id = $1 and ({SITS})
            and ($3::text is null or ($3 = 'none' and s.section_id is null) or s.section_id = $3)
          order by lower(s.first_name), lower(s.last_name), s.id"
    );
    let section = section.filter(|s| !s.is_empty());
    let mut rows: Vec<ExamSitter> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&exam.workspace_id)
        .bind(&exam.id)
        .bind(section)
        .fetch_all(conn)
        .await?;
    for row in &mut rows {
        row.name = full_name(&row.first_name, row.last_name.as_deref());
    }
    Ok(rows)
}

#[derive(FromRow)]
struct MarkRow {
    paper_id: String,
    student_id: String,
    marks: Option<String>,
    absent: bool,
}

/// What is entered for these papers and students, by `(student, paper)`.
pub(crate) async fn marks_for(
    conn: &mut PgConnection,
    paper_ids: &[String],
    student_ids: &[String],
) -> Result<HashMap<(String, String), MarkFact>, sqlx::Error> {
    if paper_ids.is_empty() || student_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<MarkRow> = sqlx::query_as(
        "select paper_id, student_id, marks::text as marks, absent from exam_mark
          where paper_id = any($1) and student_id = any($2)",
    )
    .bind(paper_ids)
    .bind(student_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            (
                (r.student_id, r.paper_id),
                MarkFact {
                    marks: r.marks.and_then(|m| m.parse().ok()),
                    absent: r.absent,
                },
            )
        })
        .collect())
}

/// The year, for the date readers' upper bound.
pub(super) async fn this_year(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
        .fetch_one(conn)
        .await
}
