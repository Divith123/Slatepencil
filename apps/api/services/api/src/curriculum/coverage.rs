//! Marking a topic taught to a section, by the person who teaches it there or one who oversees
//! teaching. Only a topic of the plan in force can be marked, on a day inside the year and not
//! after today; taking a mark back removes it.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;

use super::{
    input,
    model::{SyllabusEnvelope, Year, find, may_mark},
    policy::CurriculumEdit,
    syllabus::read::detail,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::pipe::Kept,
    http::{Field, JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
    timetable::staffing::teaching::teaching_of,
};

/// Mark a topic taught to a section, or take the mark back.
#[utoipa::path(
    put,
    path = "/v1/curriculum/{id}/coverage",
    tag = "curriculum",
    params(("id" = String, Path, description = "The syllabus")),
    request_body(content = Value, description = "lineage, sectionId|null, covered; coveredOn?, note?"),
    responses(
        (status = 200, body = SyllabusEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The topic is not in the plan in force, or the year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn mark(
    State(state): State<AppState>,
    access: Permitted<CurriculumEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<SyllabusEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::coverage(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let read = find(conn, ws, &id).await?;
    let year = read.year();
    year.editable()?;
    let teaching = teaching_of(conn, ws, &read.class_id, &read.subject_id).await?;
    let section_id = match kept.field("sectionId") {
        Field::Set(value) => value.as_str(),
        _ => None,
    };
    let section = teaching
        .iter()
        .find(|s| s.section_id.as_deref() == section_id)
        .ok_or_else(|| ApiError::invalid("That {section} is not part of this {group}."))?;
    if !may_mark(&access, section) {
        return Err(ApiError::Forbidden(
            "Topics are marked by the person who teaches it to that {section}, or who oversees teaching."
                .to_owned(),
        )
        .into());
    }
    let lineage = kept.text("lineage").unwrap_or_default();
    if kept.flag("covered") == Some(true) {
        put_mark(conn, &access, &read.year(), &id, section_id, &kept).await?;
    } else {
        sqlx::query(
            "delete from syllabus_coverage where syllabus_id = $1 and section_id is not distinct from $2 and lineage = $3",
        )
        .bind(&id)
        .bind(section_id)
        .bind(lineage)
        .execute(&mut *conn)
        .await?;
    }
    let syllabus = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SyllabusEnvelope { syllabus }))
}

/// Marks a topic of the plan in force taught on a day inside the year and not after today; marking
/// it again changes the day, the note and who marked it.
async fn put_mark(
    conn: &mut PgConnection,
    access: &Access,
    year: &Year,
    id: &str,
    section_id: Option<&str>,
    kept: &Kept,
) -> Result<(), AppError> {
    let ws = &access.workspace_id;
    let lineage = kept.text("lineage").unwrap_or_default();
    let in_plan: bool = sqlx::query_scalar(
        "select exists (select 1 from syllabus_topic t join syllabus_version v on v.id = t.version_id
                         where v.syllabus_id = $1 and v.status = 'published' and t.lineage = $2)",
    )
    .bind(id)
    .bind(lineage)
    .fetch_one(&mut *conn)
    .await?;
    if !in_plan {
        return Err(ApiError::conflict(
            "topic-not-in-plan",
            "That topic is not in the plan in force.",
        )
        .into());
    }
    let today = workspace_now::today(conn, ws).await?;
    let on = kept.text("coveredOn").unwrap_or(&today);
    if on > today.as_str() {
        return Err(ApiError::invalid("A topic cannot be marked taught on a day to come.").into());
    }
    if on < year.start_date.as_str() || on > year.end_date.as_str() {
        return Err(ApiError::invalid("Choose a day inside the {academicYear}.").into());
    }
    let note = kept
        .text("note")
        .unwrap_or_default()
        .trim_matches(domain_core::text::is_js_space);
    let changed = sqlx::query(
        "update syllabus_coverage set covered_on = $4::date, note = $5, marked_by_id = $6, marked_by_name = $7
          where syllabus_id = $1 and section_id is not distinct from $2 and lineage = $3",
    )
    .bind(id)
    .bind(section_id)
    .bind(lineage)
    .bind(on)
    .bind(note)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    if changed.rows_affected() == 0 {
        // Someone marking it in the same moment is fine: it is marked either way.
        sqlx::query(
            "insert into syllabus_coverage (id, workspace_id, syllabus_id, section_id, lineage, covered_on, note,
                    marked_by_id, marked_by_name)
             values ($1, $2, $3, $4, $5, $6::date, $7, $8, $9) on conflict do nothing",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(ws)
        .bind(id)
        .bind(section_id)
        .bind(lineage)
        .bind(on)
        .bind(note)
        .bind(&access.member_id)
        .bind(&access.user.name)
        .execute(conn)
        .await?;
    }
    Ok(())
}
