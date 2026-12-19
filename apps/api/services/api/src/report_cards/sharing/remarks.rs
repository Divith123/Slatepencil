//! What teachers write on report cards. Every change is written to the student's trail with what
//! the remark was before.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::report_cards::REMARK_MAX;
use domain_core::text::clean_text;
use persistence::tenant::TenantTx;
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::report_cards::{
    input,
    model::{self, ReportCardRemarks, Scope},
    policy::ReportCardsEdit,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Field, JsonBody, Params, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// Write the teacher's and the head's remarks on a report card. Either may be left out to leave it as it is.
#[utoipa::path(
    patch,
    path = "/v1/report-cards/students/{id}/remarks",
    tag = "report-cards",
    params(
        ("id" = String, Path, description = "The student"),
        ("yearId" = Option<String>, Query, description = "The year; the running one by default"),
        ("termId" = Option<String>, Query, description = "A term of that year; the whole year by default"),
    ),
    request_body(content = Value, description = "teacher?, principal? (each at most 600 characters)"),
    responses(
        (status = 200, body = ReportCardRemarks),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::report_cards) async fn remarks(
    State(state): State<AppState>,
    access: Permitted<ReportCardsEdit>,
    Path(id): Path<String>,
    params: Params,
    JsonBody(body): JsonBody,
) -> Result<Json<ReportCardRemarks>, AppError> {
    record_id(&id)?;
    let query = input::scope_query(&params)?;
    let kept = input::remarks_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let Scope { year, term } = model::scope(
        conn,
        &access.workspace_id,
        query.text("yearId"),
        query.text("termId"),
    )
    .await?;
    model::assert_open(&year)?;
    model::assert_student(conn, &access.workspace_id, &id).await?;

    let clean = |name: &str| match kept.field(name) {
        Field::Set(Value::String(text)) => Some(clean_text(text, REMARK_MAX)),
        _ => None,
    };
    let (teacher, principal) = (clean("teacher"), clean("principal"));
    let term_id = term.as_ref().map(|t| t.id.as_str());
    // Held for the student's card, so the trail records what this writer actually replaced.
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!(
            "remarks:{}:{id}:{}",
            year.id,
            term_id.unwrap_or("")
        ))
        .execute(&mut *conn)
        .await?;
    let before = current(conn, &year.id, &id, term_id).await?;
    let written: ReportCardRemarks = sqlx::query_as(
        "insert into report_remark (id, workspace_id, academic_year_id, period_id, student_id, teacher_remark, principal_remark)
         values ($1, $2, $3, $4, $5, coalesce($6, ''), coalesce($7, ''))
         on conflict (academic_year_id, student_id, (coalesce(period_id, ''))) do update
            set teacher_remark = coalesce($6, report_remark.teacher_remark),
                principal_remark = coalesce($7, report_remark.principal_remark),
                updated_at = case when $6 is null and $7 is null then report_remark.updated_at
                                  else now() at time zone 'utc' end
         returning teacher_remark as teacher, principal_remark as principal",
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(&year.id)
    .bind(term_id)
    .bind(&id)
    .bind(&teacher)
    .bind(&principal)
    .fetch_one(&mut *conn)
    .await?;
    if before.as_ref() != Some(&written) && (teacher.is_some() || principal.is_some()) {
        let was = before.unwrap_or_default();
        let during = term.as_ref().map_or_else(
            || esc(&year.name),
            |t| format!("{} {}", esc(&year.name), esc(&t.name)),
        );
        activity::log(
            conn,
            &access,
            &Entry {
                target_type: "student",
                target_id: &id,
                kind: "report_card.remarks_changed",
                summary: format!("changed the remarks on the {{reportCard}} for {during}"),
                details: json!({
                    "yearId": year.id,
                    "termId": term_id,
                    "before": {"teacher": was.teacher, "principal": was.principal},
                    "after": {"teacher": written.teacher, "principal": written.principal},
                }),
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(written))
}

async fn current(
    conn: &mut PgConnection,
    year_id: &str,
    student_id: &str,
    term_id: Option<&str>,
) -> Result<Option<ReportCardRemarks>, sqlx::Error> {
    sqlx::query_as(
        "select teacher_remark as teacher, principal_remark as principal from report_remark
          where academic_year_id = $1 and student_id = $2 and period_id is not distinct from $3",
    )
    .bind(year_id)
    .bind(student_id)
    .bind(term_id)
    .fetch_optional(conn)
    .await
}
