//! Setting exams up: one for each group chosen.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_academic::exams::{ScaleId, default_pass_marks, default_scale};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::exams::{
    input::{self, BATCH_MAX},
    model::{self, ExamDetail},
    planning::year,
    policy::ExamsEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Field, JsonBody},
    state::AppState,
};

pub(in crate::exams) const NAME_SAID: &str = "Give the {exam} a name.";
const ENDS_BEFORE: &str = "The {exam} cannot end before it starts.";

/// The exams set up, one for each group.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExamsMade {
    /// The exams, with their papers.
    pub exams: Vec<ExamDetail>,
}

pub(in crate::exams) fn assert_ordered(
    start: Option<&str>,
    end: Option<&str>,
) -> Result<(), ApiError> {
    match (start, end) {
        (Some(start), Some(end)) if end < start => Err(ApiError::invalid(ENDS_BEFORE)),
        _ => Ok(()),
    }
}

pub(in crate::exams) fn day_in(
    kept: &crate::http::pipe::Kept,
    name: &str,
    year: i64,
) -> Result<Option<String>, ApiError> {
    match kept.field(name) {
        Field::Set(value) => input::read_date(value, year),
        Field::Missing | Field::Null => Ok(None),
    }
}

/// The subjects a group is taught on its timetable, in the order of their names.
async fn taught_to(
    conn: &mut PgConnection,
    workspace_id: &str,
    class_id: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "select s.id from subject s
          where s.id in (select subject_id from timetable_entry where workspace_id = $1 and class_id = $2)
          order by s.name, s.id",
    )
    .bind(workspace_id)
    .bind(class_id)
    .fetch_all(conn)
    .await
}

/// Refuses subject ids that are not this institution's.
async fn assert_subjects(
    conn: &mut PgConnection,
    workspace_id: &str,
    ids: &[String],
) -> Result<(), AppError> {
    if ids.is_empty() {
        return Ok(());
    }
    let found: i64 =
        sqlx::query_scalar("select count(*) from subject where workspace_id = $1 and id = any($2)")
            .bind(workspace_id)
            .bind(ids)
            .fetch_one(conn)
            .await?;
    if usize::try_from(found).ok() != Some(ids.len()) {
        return Err(ApiError::invalid("Choose {subject.many} you have set up.").into());
    }
    Ok(())
}

fn strings(kept: &crate::http::pipe::Kept, name: &str) -> Option<Vec<String>> {
    kept.list(name)
        .map(|items| input::unique(items.iter().filter_map(|v| v.as_str().map(str::to_owned))))
}

struct Plan {
    name: String,
    start: Option<String>,
    end: Option<String>,
    max_marks: i64,
    scale: ScaleId,
}

/// Set up an exam for each group chosen: the same name and dates, a paper for each subject (the ones
/// the group is taught on its timetable unless subjects are named), each carrying `maxMarks` with the
/// pass mark the scale usually calls for. A group that already has an exam of that name is refused,
/// and then none are made.
#[utoipa::path(
    post,
    path = "/v1/exams",
    tag = "exams",
    request_body(content = Value, description = "name, classIds; startDate?, endDate?, maxMarks?, gradeScale?, subjectIds?"),
    responses(
        (status = 201, body = ExamsMade),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A group already has an exam of that name this year", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn create(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ExamsMade>), AppError> {
    let kept = input::exam_body(&body)?;
    let name = input::clean_name(kept.text("name").unwrap_or_default());
    if name.is_empty() {
        return Err(ApiError::invalid(NAME_SAID).into());
    }
    let class_ids = strings(&kept, "classIds").unwrap_or_default();
    if class_ids.is_empty() {
        return Err(ApiError::invalid("Choose at least one {group} to set the {exam} for.").into());
    }
    if class_ids.len() > BATCH_MAX {
        return Err(ApiError::invalid(format!(
            "Set up at most {BATCH_MAX} {{exam.many}} at a time."
        ))
        .into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let this_year = model::this_year(conn).await?;
    let start = day_in(&kept, "startDate", this_year)?;
    let end = day_in(&kept, "endDate", this_year)?;
    assert_ordered(start.as_deref(), end.as_deref())?;
    let max_marks = input::read_max(kept.0.get("maxMarks"), 100)?;

    let (kind, country): (String, String) =
        sqlx::query_as("select type, country_code from workspace where id = $1")
            .bind(&access.workspace_id)
            .fetch_optional(&mut *conn)
            .await?
            .unwrap_or_default();
    let scale = input::read_scale(kept.0.get("gradeScale"), default_scale(&kind, &country))?;

    let groups: Vec<String> = sqlx::query_scalar(
        "select id from school_class where workspace_id = $1 and id = any($2)
          order by position, lower(name), id",
    )
    .bind(&access.workspace_id)
    .bind(&class_ids)
    .fetch_all(&mut *conn)
    .await?;
    if groups.len() != class_ids.len() {
        return Err(ApiError::invalid("Choose groups you have set up.").into());
    }
    let named = strings(&kept, "subjectIds");
    if let Some(ids) = &named {
        assert_subjects(conn, &access.workspace_id, ids).await?;
    }
    let plan = Plan {
        name,
        start,
        end,
        max_marks,
        scale,
    };
    let made = insert_exams(conn, &access.workspace_id, &groups, named, &plan).await?;
    let mut exams = Vec::with_capacity(made.len());
    for id in &made {
        exams.push(model::detail(conn, &access.workspace_id, id).await?);
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ExamsMade { exams })))
}

async fn insert_exams(
    conn: &mut PgConnection,
    workspace_id: &str,
    groups: &[String],
    named: Option<Vec<String>>,
    plan: &Plan,
) -> Result<Vec<String>, AppError> {
    let year_id = year::ensure_current(conn, workspace_id).await?;
    let mut exam_rows: Vec<(String, String)> = Vec::new();
    let mut papers: Vec<(String, String, String, i32)> = Vec::new();
    for group in groups {
        let id = Uuid::new_v4().to_string();
        let subjects = match &named {
            Some(ids) => ids.clone(),
            None => taught_to(conn, workspace_id, group).await?,
        };
        for (position, subject) in subjects.into_iter().enumerate() {
            papers.push((
                Uuid::new_v4().to_string(),
                id.clone(),
                subject,
                i32::try_from(position).unwrap_or(i32::MAX),
            ));
        }
        exam_rows.push((id, group.clone()));
    }
    let inserted = sqlx::query(
        "insert into exam (id, workspace_id, class_id, academic_year_id, name, start_date, end_date, grade_scale)
         select id, $1, class_id, $2, $3, $4::date, $5::date, $6
           from unnest($7::text[], $8::text[]) as t(id, class_id)",
    )
    .bind(workspace_id)
    .bind(&year_id)
    .bind(&plan.name)
    .bind(&plan.start)
    .bind(&plan.end)
    .bind(plan.scale.as_str())
    .bind(exam_rows.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>())
    .bind(exam_rows.iter().map(|(_, class)| class.clone()).collect::<Vec<_>>())
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "exam-name-taken",
                format!(
                    "{{A group}} already has {{an exam}} called {} this year.",
                    escape_braces(&plan.name)
                ),
            )
            .into()
        } else {
            error.into()
        });
    }
    if !papers.is_empty() {
        sqlx::query(
            "insert into exam_paper (id, exam_id, subject_id, max_marks, pass_marks, position)
             select id, exam_id, subject_id, $1, $2, position
               from unnest($3::text[], $4::text[], $5::text[], $6::int[]) as t(id, exam_id, subject_id, position)",
        )
        .bind(i32::try_from(plan.max_marks).unwrap_or(100))
        .bind(i32::try_from(default_pass_marks(plan.max_marks, plan.scale)).unwrap_or(0))
        .bind(papers.iter().map(|p| p.0.clone()).collect::<Vec<_>>())
        .bind(papers.iter().map(|p| p.1.clone()).collect::<Vec<_>>())
        .bind(papers.iter().map(|p| p.2.clone()).collect::<Vec<_>>())
        .bind(papers.iter().map(|p| p.3).collect::<Vec<_>>())
        .execute(&mut *conn)
        .await?;
    }
    Ok(exam_rows.into_iter().map(|(id, _)| id).collect())
}
