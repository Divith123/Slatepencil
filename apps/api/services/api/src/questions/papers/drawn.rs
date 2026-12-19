//! Drawn papers as they are read: the summaries, one paper with its questions, and the shapes both
//! return.

use api_contract::ApiError;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::questions::{
    model::{ISO, QuestionChoice},
    papers::letterhead::{PaperLetterhead, letterhead_of},
};
use crate::{error::AppError, http::Page};

/// The exam paper a drawn paper was made for.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaperExamLink {
    /// The exam paper.
    pub paper_id: String,
    /// Its exam.
    pub exam_id: String,
    /// The exam's name.
    pub exam_name: String,
    /// The group's name.
    pub class_name: String,
    /// The marks the exam paper carries.
    pub max_marks: i32,
    /// The day it is sat.
    pub exam_date: Option<String>,
}

/// A drawn paper in a list.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaperDrawSummary {
    /// The paper.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its subject.
    pub subject_id: String,
    /// The subject's name.
    pub subject_name: String,
    /// The blueprint it was drawn from.
    pub blueprint_id: String,
    /// The blueprint's name.
    pub blueprint_name: String,
    /// The seed it was drawn with: the same seed over the same bank draws the same paper.
    pub seed: String,
    /// Who drew it.
    pub created_by_name: String,
    /// When.
    pub created_at: String,
    /// How many questions it holds.
    pub question_count: i32,
    /// Their marks together.
    pub total_marks: i32,
    /// The exam paper it was made for.
    pub exam: Option<PaperExamLink>,
}

/// A page of drawn papers.
#[derive(Debug, Serialize, ToSchema)]
pub struct PaperDrawList {
    /// The papers, newest first.
    pub papers: Vec<PaperDrawSummary>,
    /// How many there are in all.
    pub total: i64,
}

/// One question of a drawn paper, as drawn.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaperQuestion {
    /// Its place on the paper.
    pub position: i32,
    /// The question.
    pub question_id: String,
    /// The version drawn.
    pub version_id: String,
    /// Its number.
    pub version: i32,
    /// The question.
    pub stem: String,
    /// `easy`, `medium` or `hard`.
    pub difficulty: String,
    /// The tags.
    pub tags: Vec<String>,
    /// The marks it carries on this paper.
    pub marks: i32,
    /// The choices; the key only when asked for.
    pub options: Vec<QuestionChoice>,
}

/// A drawn paper with its questions.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaperDraw {
    /// The paper.
    #[serde(flatten)]
    pub summary: PaperDrawSummary,
    /// Who issued it.
    pub institution: PaperLetterhead,
    /// Its questions, in order.
    pub questions: Vec<PaperQuestion>,
}

/// A drawn paper in an envelope.
#[derive(Debug, Serialize, ToSchema)]
pub struct PaperDrawEnvelope {
    /// The paper.
    pub paper: PaperDraw,
}

/// An exam paper a drawn paper may be made for.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExamPaperChoice {
    /// The exam paper.
    pub paper_id: String,
    /// Its exam.
    pub exam_id: String,
    /// The exam's name.
    pub exam_name: String,
    /// The group's name.
    pub class_name: String,
    /// The marks it carries.
    pub max_marks: i32,
    /// The day it is sat.
    pub exam_date: Option<String>,
    /// The papers already drawn for it, so a second one is not made by accident.
    pub drawn: i32,
}

/// The exam papers a paper may be drawn for.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamPaperChoices {
    /// Newest exam first.
    pub papers: Vec<ExamPaperChoice>,
}

#[derive(FromRow)]
struct SummaryRow {
    id: String,
    name: String,
    blueprint_id: String,
    seed: String,
    created_by_name: String,
    created_at: String,
    exam_paper_id: Option<String>,
    blueprint_name: String,
    subject_id: String,
    subject_name: String,
    question_count: i32,
    total_marks: i32,
    exam_id: Option<String>,
    exam_name: Option<String>,
    class_name: Option<String>,
    max_marks: Option<i32>,
    exam_date: Option<String>,
}

impl SummaryRow {
    fn dto(self) -> PaperDrawSummary {
        let exam = match (self.exam_paper_id, self.exam_id) {
            (Some(paper_id), Some(exam_id)) => Some(PaperExamLink {
                paper_id,
                exam_id,
                exam_name: self.exam_name.unwrap_or_default(),
                class_name: self.class_name.unwrap_or_default(),
                max_marks: self.max_marks.unwrap_or(0),
                exam_date: self.exam_date,
            }),
            _ => None,
        };
        PaperDrawSummary {
            id: self.id,
            name: self.name,
            subject_id: self.subject_id,
            subject_name: self.subject_name,
            blueprint_id: self.blueprint_id,
            blueprint_name: self.blueprint_name,
            seed: self.seed,
            created_by_name: self.created_by_name,
            created_at: self.created_at,
            question_count: self.question_count,
            total_marks: self.total_marks,
            exam,
        }
    }
}

/// Which drawn papers a read is narrowed to.
pub(in crate::questions) struct Narrowed<'a> {
    pub(in crate::questions) subject: Option<&'a str>,
    pub(in crate::questions) blueprint: Option<&'a str>,
    pub(in crate::questions) draw: Option<&'a str>,
}

const SUMMARY_FILTER: &str = "d.workspace_id = $1
    and ($2::text is null or b.subject_id = $2)
    and ($3::text is null or d.blueprint_id = $3)
    and ($4::text is null or d.id = $4)";

/// Drawn papers with their subject, blueprint, size and the exam paper they were made for.
pub(in crate::questions) async fn summaries(
    conn: &mut PgConnection,
    workspace_id: &str,
    narrowed: &Narrowed<'_>,
    page: Page,
) -> Result<(Vec<PaperDrawSummary>, i64), sqlx::Error> {
    let rows: Vec<SummaryRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.id, d.name, d.blueprint_id, d.seed, d.created_by_name, to_char(d.created_at, {ISO}) as created_at,
                d.exam_paper_id, b.name as blueprint_name, b.subject_id, s.name as subject_name,
                (select count(*) from paper_draw_question x where x.draw_id = d.id)::int as question_count,
                (select coalesce(sum(x.marks), 0) from paper_draw_question x where x.draw_id = d.id)::int as total_marks,
                e.id as exam_id, e.name as exam_name, c.name as class_name, p.max_marks, p.exam_date::text as exam_date
           from paper_draw d
           join paper_blueprint b on b.id = d.blueprint_id
           join subject s on s.id = b.subject_id
           left join exam_paper p on p.id = d.exam_paper_id
           left join exam e on e.id = p.exam_id
           left join school_class c on c.id = e.class_id
          where {SUMMARY_FILTER}
          order by d.created_at desc, d.id limit $5 offset $6"
    )))
    .bind(workspace_id)
    .bind(narrowed.subject)
    .bind(narrowed.blueprint)
    .bind(narrowed.draw)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from paper_draw d join paper_blueprint b on b.id = d.blueprint_id where {SUMMARY_FILTER}"
    )))
    .bind(workspace_id)
    .bind(narrowed.subject)
    .bind(narrowed.blueprint)
    .bind(narrowed.draw)
    .fetch_one(conn)
    .await?;
    Ok((rows.into_iter().map(SummaryRow::dto).collect(), total))
}

#[derive(FromRow)]
struct QuestionRow {
    position: i32,
    marks: i32,
    question_id: String,
    version_id: String,
    version: i32,
    stem: String,
    difficulty: String,
    tags: Vec<String>,
    options: sqlx::types::Json<Vec<QuestionChoice>>,
}

/// A drawn paper. The answer key comes only when asked for, and only to those who may ask.
pub(in crate::questions) async fn read(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
    with_key: bool,
) -> Result<PaperDraw, AppError> {
    let narrowed = Narrowed {
        subject: None,
        blueprint: None,
        draw: Some(id),
    };
    let (mut found, _) = summaries(
        conn,
        workspace_id,
        &narrowed,
        Page {
            limit: 1,
            offset: 0,
        },
    )
    .await?;
    let summary = found
        .pop()
        .ok_or_else(|| ApiError::not_found("That paper was not found."))?;
    let rows: Vec<QuestionRow> = sqlx::query_as(
        "select x.position, x.marks, v.question_id, v.id as version_id, v.version, v.stem, v.difficulty,
                v.tags, v.options
           from paper_draw_question x join question_version v on v.id = x.question_version_id
          where x.draw_id = $1 order by x.position",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let institution = letterhead_of(conn, workspace_id).await?;
    Ok(PaperDraw {
        summary,
        institution,
        questions: rows
            .into_iter()
            .map(|r| PaperQuestion {
                position: r.position,
                question_id: r.question_id,
                version_id: r.version_id,
                version: r.version,
                stem: r.stem,
                difficulty: r.difficulty,
                tags: r.tags,
                marks: r.marks,
                options: r.options.0.iter().map(|o| o.shown(with_key)).collect(),
            })
            .collect(),
    })
}
