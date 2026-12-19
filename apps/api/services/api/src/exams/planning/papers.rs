//! The papers inside one exam: which subjects are sat, for how many marks, and when. Every change
//! holds the exam row, as publishing and marks entry do, so a paper cannot change under either.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::exams::default_pass_marks;
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::exams::{
    input,
    list::ExamEnvelope,
    model::{self},
    policy::ExamsEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Field, JsonBody, ids_of, record_id},
    state::AppState,
};

#[derive(FromRow)]
struct PaperRow {
    max_marks: i32,
    pass_marks: i32,
    exam_date: Option<String>,
}

/// Add a paper to an exam.
#[utoipa::path(
    post,
    path = "/v1/exams/{id}/papers",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    request_body(content = Value, description = "subjectId; maxMarks?, passMarks?, examDate?"),
    responses(
        (status = 201, body = ExamEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Published, its year is closed, or the subject is already in it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn add(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ExamEnvelope>), AppError> {
    record_id(&id)?;
    let kept = input::paper_body(&body)?;
    let subject_id = kept.text("subjectId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    model::assert_editable(&row)?;
    let known: bool = sqlx::query_scalar(
        "select exists (select 1 from subject where workspace_id = $1 and id = $2)",
    )
    .bind(&access.workspace_id)
    .bind(subject_id)
    .fetch_one(&mut *conn)
    .await?;
    if !known {
        return Err(ApiError::invalid("Choose {subject.many} you have set up.").into());
    }
    let max_marks = input::read_max(kept.0.get("maxMarks"), 100)?;
    let pass_marks = match kept.0.get("passMarks") {
        None => default_pass_marks(max_marks, row.scale()),
        Some(value) => input::read_pass(value, max_marks)?,
    };
    let exam_date = match kept.field("examDate") {
        Field::Set(value) => input::read_date(value, model::this_year(conn).await?)?,
        Field::Missing | Field::Null => None,
    };
    let inserted = sqlx::query(
        "insert into exam_paper (id, exam_id, subject_id, max_marks, pass_marks, exam_date, position)
         select $1, $2, $3, $4, $5, $6::date, count(*)::int from exam_paper where exam_id = $2",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&id)
    .bind(subject_id)
    .bind(i32::try_from(max_marks).unwrap_or(100))
    .bind(i32::try_from(pass_marks).unwrap_or(0))
    .bind(exam_date)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "subject-in-exam",
                "That {subject} is already in this {exam}.",
            )
            .into()
        } else {
            error.into()
        });
    }
    let exam = model::detail(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ExamEnvelope { exam })))
}

/// Change what a paper carries, what passes it, or its date.
#[utoipa::path(
    patch,
    path = "/v1/exams/{id}/papers/{paperId}",
    tag = "exams",
    params(
        ("id" = String, Path, description = "The exam"),
        ("paperId" = String, Path, description = "The paper"),
    ),
    request_body(content = Value, description = "maxMarks?, passMarks?, examDate?"),
    responses(
        (status = 200, body = ExamEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Published, its year is closed, or marks are above the new maximum", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn update(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path((id, paper_id)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<ExamEnvelope>, AppError> {
    record_id(&id)?;
    record_id(&paper_id)?;
    let kept = input::paper_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    model::assert_editable(&row)?;
    let paper: PaperRow = sqlx::query_as(
        "select max_marks, pass_marks, exam_date::text as exam_date from exam_paper
          where id = $1 and exam_id = $2",
    )
    .bind(&paper_id)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That {subject} is not in this {exam}."))?;

    let was = i64::from(paper.max_marks);
    let max_marks = match kept.0.get("maxMarks") {
        None => was,
        value => input::read_max(value, was)?,
    };
    let pass_marks = match kept.0.get("passMarks") {
        None => i64::from(paper.pass_marks).min(max_marks),
        Some(value) => input::read_pass(value, max_marks)?,
    };
    let exam_date = match kept.field("examDate") {
        Field::Missing => paper.exam_date,
        Field::Null => None,
        Field::Set(value) => input::read_date(value, model::this_year(conn).await?)?,
    };
    if max_marks < was {
        too_high(conn, &paper_id, max_marks).await?;
    }
    sqlx::query(
        "update exam_paper set max_marks = $2, pass_marks = $3, exam_date = $4::date,
                updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&paper_id)
    .bind(i32::try_from(max_marks).unwrap_or(100))
    .bind(i32::try_from(pass_marks).unwrap_or(0))
    .bind(exam_date)
    .execute(&mut *conn)
    .await?;
    let exam = model::detail(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ExamEnvelope { exam }))
}

/// Refuses to lower a paper's maximum below marks already entered.
async fn too_high(conn: &mut PgConnection, paper_id: &str, max_marks: i64) -> Result<(), AppError> {
    let over: i64 = sqlx::query_scalar(
        "select count(*) from exam_mark where paper_id = $1 and marks > $2::numeric",
    )
    .bind(paper_id)
    .bind(max_marks)
    .fetch_one(conn)
    .await?;
    if over > 0 {
        return Err(ApiError::conflict(
            "marks-above-maximum",
            format!(
                "{over} {} more than {max_marks} marks in it already. Correct their marks first.",
                if over == 1 {
                    "student has"
                } else {
                    "students have"
                }
            ),
        )
        .into());
    }
    Ok(())
}

/// Take papers out of an exam, with the marks entered for them. All or nothing.
#[utoipa::path(
    post,
    path = "/v1/exams/{id}/papers/delete",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    request_body(content = Value, description = "ids"),
    responses(
        (status = 200, body = ExamEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "The exam, or one of the papers, is not here", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Published or its year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn remove(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ExamEnvelope>, AppError> {
    record_id(&id)?;
    let ids = input::unique(ids_of(&body)?);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    model::assert_editable(&row)?;
    let removed = sqlx::query("delete from exam_paper where exam_id = $1 and id = any($2)")
        .bind(&id)
        .bind(&ids)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if usize::try_from(removed).ok() != Some(ids.len()) {
        return Err(
            ApiError::not_found("Some of those {subject.many} are not in this {exam}.").into(),
        );
    }
    let exam = model::detail(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ExamEnvelope { exam }))
}
