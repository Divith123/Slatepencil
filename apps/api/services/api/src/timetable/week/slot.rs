//! Setting and emptying one cell of a section's week.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_academic::timetable::parse_day;
use domain_core::text::{clean_text, escape_braces};
use persistence::tenant::TenantTx;
use uuid::Uuid;

use crate::timetable::{
    input,
    model::{self, CELL},
    policy::TimetableEdit,
    week::cells,
    week::grid::TimetableEntryEnvelope,
    week::place::{ClassPlace, find_place},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Done, JsonBody},
    state::AppState,
};

const ROOM_MAX: usize = 30;

/// Refuses a lesson whose room is used by another group then, or whose teacher is booked to cover
/// a lesson or is teaching elsewhere then, naming where.
async fn refuse_clash(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    place: &ClassPlace,
    cell: (&str, &str),
    (teacher, room): (Option<&str>, &str),
    today: &str,
) -> Result<(), AppError> {
    if let Some(using) = cells::room_taken_by(conn, workspace, place, cell, room).await? {
        return Err(ApiError::conflict(
            "room-taken",
            format!(
                "{} is already used by {} in that {{period}}.",
                escape_braces(room),
                escape_braces(&using)
            ),
        )
        .into());
    }
    let Some(teacher) = teacher else {
        return Ok(());
    };
    if let Some((date, whereabouts)) =
        cells::cover_held_by(conn, workspace, teacher, cell, today).await?
    {
        return Err(ApiError::conflict(
            "teacher-covering",
            format!(
                "That {{staff}} is covering {} in that {{period}} on {}. Remove the cover first.",
                escape_braces(&whereabouts),
                escape_braces(&date)
            ),
        )
        .into());
    }
    if let Some((name, whereabouts)) =
        cells::teaching_then(conn, workspace, teacher, cell, place).await?
    {
        return Err(ApiError::conflict(
            "teacher-busy",
            format!(
                "{} is already teaching {} in that {{period}}.",
                escape_braces(&name),
                escape_braces(&whereabouts)
            ),
        )
        .into());
    }
    Ok(())
}

/// Set the lesson in one cell, replacing what was there. A room holds one lesson at a time, and a
/// teacher booked to cover a lesson then is not free.
#[utoipa::path(
    put,
    path = "/v1/timetable/slot",
    tag = "timetable",
    request_body(content = Value, description = "classId, sectionId?, day, periodId, subjectId; teacherId?, room?"),
    responses(
        (status = 200, body = TimetableEntryEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The room or the teacher is taken then", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn save_slot(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<TimetableEntryEnvelope>, AppError> {
    let kept = input::slot_body(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let place = find_place(conn, ws, kept.text("classId"), kept.text("sectionId")).await?;
    let (days, today) = model::calendar(conn, ws).await?;
    let day = model::teaching_day(&days, kept.text("day"))?;
    let period = model::find_period(conn, ws, kept.text("periodId")).await?;
    if period.is_break {
        return Err(ApiError::invalid("No lessons are held during a break.").into());
    }
    let subject_id = kept.text("subjectId").unwrap_or_default();
    match model::subject(conn, ws, subject_id).await {
        Err(AppError(error)) if error.status() == 404 => {
            return Err(ApiError::invalid("Choose {a subject} from the list.").into());
        }
        other => other?,
    };
    let teacher = input::id_of(&kept, "teacherId");
    if let Some(teacher) = teacher {
        model::require_member(conn, ws, teacher).await?;
    }
    let room = clean_text(kept.text("room").unwrap_or_default(), ROOM_MAX);
    let cell = (day, period.id.as_str());
    model::lock_period(conn, ws, day, &period.id).await?;
    refuse_clash(conn, ws, &place, cell, (teacher, &room), &today).await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from timetable_entry e where {CELL}"
    )))
    .bind(ws)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(day)
    .bind(&period.id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "insert into timetable_entry (id, workspace_id, class_id, section_id, day, period_id, subject_id, teacher_id, room)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(ws)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(day)
    .bind(&period.id)
    .bind(subject_id)
    .bind(teacher)
    .bind(&room)
    .execute(&mut *conn)
    .await?;
    let entry = model::entry_in(conn, ws, &place, day, &period.id)
        .await?
        .ok_or(ApiError::Internal)?;
    tx.commit().await?;
    Ok(Json(TimetableEntryEnvelope { entry }))
}

/// Empty one cell. Emptying a cell that is already empty is fine. Cover arranged for the lesson
/// from today on goes with it, so nobody stays booked for a lesson that is no longer held.
#[utoipa::path(
    post,
    path = "/v1/timetable/slot/clear",
    tag = "timetable",
    request_body(content = Value, description = "classId, sectionId?, day, periodId"),
    responses(
        (status = 200, body = Done),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn clear_slot(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<Done>, AppError> {
    let kept = input::slot_place_body(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let place = find_place(conn, ws, kept.text("classId"), kept.text("sectionId")).await?;
    let day = kept
        .text("day")
        .and_then(parse_day)
        .ok_or_else(|| ApiError::invalid("Choose a day."))?;
    let period = model::find_period(conn, ws, kept.text("periodId")).await?;
    let (_, today) = model::calendar(conn, ws).await?;
    model::lock_period(conn, ws, day, &period.id).await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from timetable_entry e where {CELL}"
    )))
    .bind(ws)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(day)
    .bind(&period.id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "delete from timetable_cover where workspace_id = $1 and class_id = $2
            and section_id is not distinct from $3 and period_id = $4 and day = $5 and date >= $6::date",
    )
    .bind(ws)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(&period.id)
    .bind(day)
    .bind(&today)
    .execute(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
