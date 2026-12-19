//! Letting the families see the results, once every mark is in, and taking them back.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::exams::why_not_publish;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use crate::exams::{
    list::ExamEnvelope,
    model::{self, ExamRow, SITS},
    policy::ExamsEdit,
    results::sheet,
    results::trail,
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// Papers, students and the marks in for those students: what publishing needs to know.
async fn counts(conn: &mut PgConnection, exam: &ExamRow) -> Result<(i64, i64, i64), sqlx::Error> {
    let papers: i64 = sqlx::query_scalar("select count(*) from exam_paper where exam_id = $1")
        .bind(&exam.id)
        .fetch_one(&mut *conn)
        .await?;
    let students: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from student s join exam e on e.id = $2
           join academic_year y on y.id = e.academic_year_id
          where s.workspace_id = $1 and ({SITS})"
    )))
    .bind(&exam.workspace_id)
    .bind(&exam.id)
    .fetch_one(&mut *conn)
    .await?;
    let entered: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from exam_mark m
           join exam_paper p on p.id = m.paper_id
           join exam e on e.id = p.exam_id
           join academic_year y on y.id = e.academic_year_id
           join student s on s.id = m.student_id and ({SITS})
          where p.exam_id = $1"
    )))
    .bind(&exam.id)
    .fetch_one(conn)
    .await?;
    Ok((papers, students, entered))
}

async fn set_status(conn: &mut PgConnection, id: &str, status: &str) -> Result<(), sqlx::Error> {
    sqlx::query("update exam set status = $2, updated_at = now() at time zone 'utc' where id = $1")
        .bind(id)
        .bind(status)
        .execute(conn)
        .await?;
    Ok(())
}

/// Publish the results, once every mark is in.
#[utoipa::path(
    post,
    path = "/v1/exams/{id}/publish",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    responses(
        (status = 200, body = ExamEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already published, its year is closed, or marks are missing", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn publish(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path(id): Path<String>,
) -> Result<Json<ExamEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    if row.locked {
        return Err(model::closed(&row).into());
    }
    if row.status == "published" {
        return Err(
            ApiError::conflict("already-published", "The results are already published.").into(),
        );
    }
    let (papers, students, entered) = counts(conn, &row).await?;
    if let Some(refused) = why_not_publish(papers, students, papers * students - entered) {
        return Err(ApiError::conflict("cannot-publish", refused).into());
    }
    set_status(conn, &id, "published").await?;
    let results = sheet::build(conn, &row, None).await?;
    trail::publication(conn, &access, &row, Some(&results)).await?;
    let exam = model::detail(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ExamEnvelope { exam }))
}

/// Take published results back to a draft, so marks can be corrected.
#[utoipa::path(
    post,
    path = "/v1/exams/{id}/unpublish",
    tag = "exams",
    params(("id" = String, Path, description = "The exam")),
    responses(
        (status = 200, body = ExamEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Not published, or its year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::exams) async fn unpublish(
    State(state): State<AppState>,
    access: Permitted<ExamsEdit>,
    Path(id): Path<String>,
) -> Result<Json<ExamEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::lock(conn, &access.workspace_id, &id).await?;
    if row.locked {
        return Err(model::closed(&row).into());
    }
    if row.status == "draft" {
        return Err(ApiError::conflict("not-published", "The results are not published.").into());
    }
    set_status(conn, &id, "draft").await?;
    trail::publication(conn, &access, &row, None).await?;
    let exam = model::detail(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ExamEnvelope { exam }))
}
