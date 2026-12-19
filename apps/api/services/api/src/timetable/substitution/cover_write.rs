//! Arranging cover for a lesson on a date, and taking it off.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_academic::timetable::{parse_iso_date, week_day_of};
use domain_core::text::{clean_text, escape_braces};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::timetable::{
    input, model,
    policy::TimetableEdit,
    substitution::cover::{CoverLessonEnvelope, lessons_on},
    week::cells,
    week::place::{ClassPlace, find_place, place_name},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Done, JsonBody, pipe::Kept},
    state::AppState,
};

const REASON_MAX: usize = 120;

/// The group, period and date a request names, checked to be this institution's and a school day.
pub(in crate::timetable) async fn read_lesson(
    conn: &mut PgConnection,
    workspace: &str,
    kept: &Kept,
) -> Result<(ClassPlace, String, String, &'static str), AppError> {
    let place = find_place(
        conn,
        workspace,
        input::id_of(kept, "classId"),
        input::id_of(kept, "sectionId"),
    )
    .await?;
    let date = parse_iso_date(kept.text("date").unwrap_or_default())
        .ok_or_else(|| ApiError::invalid("Choose a date."))?
        .to_owned();
    let weekday = week_day_of(&date).ok_or_else(|| ApiError::invalid("Choose a date."))?;
    let (days, _) = model::calendar(conn, workspace).await?;
    if !days.contains(&weekday) {
        return Err(ApiError::invalid("Lessons are not held on that day.").into());
    }
    let period = model::find_period(conn, workspace, kept.text("periodId")).await?;
    if period.is_break {
        return Err(ApiError::invalid("No lessons are held during a break.").into());
    }
    Ok((place, period.id, date, weekday))
}

/// Why a member cannot take a lesson in a period on a date: they teach a lesson of their own then,
/// or cover another. `None` when they are free.
async fn busy_elsewhere(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
    place: &ClassPlace,
    cell: (&str, &str),
    date: &str,
) -> Result<Option<String>, AppError> {
    if let Some((name, whereabouts)) =
        cells::teaching_then(conn, workspace, member, cell, place).await?
    {
        return Ok(Some(format!(
            "{} teaches {} in that period.",
            escape_braces(&name),
            escape_braces(&whereabouts)
        )));
    }
    let covering: Option<(String, Option<String>, String)> = sqlx::query_as(
        "select c.name, sec.name, u.name
           from timetable_cover cv
           join school_class c on c.id = cv.class_id
           left join class_section sec on sec.id = cv.section_id
           join workspace_member m on m.id = cv.substitute_id
           join \"user\" u on u.id = m.user_id
          where cv.workspace_id = $1 and cv.substitute_id = $2 and cv.period_id = $3 and cv.date = $4::date
            and not (cv.class_id = $5 and coalesce(cv.section_id, '') = $6)
          limit 1",
    )
    .bind(workspace)
    .bind(member)
    .bind(cell.1)
    .bind(date)
    .bind(&place.class_id)
    .bind(place.section_id.as_deref().unwrap_or_default())
    .fetch_optional(conn)
    .await?;
    Ok(covering.map(|(class, section, name)| {
        format!(
            "{} is already covering {} in that period.",
            escape_braces(&name),
            escape_braces(&place_name(&class, section.as_deref()))
        )
    }))
}

async fn drop_cover(
    conn: &mut PgConnection,
    workspace: &str,
    place: &ClassPlace,
    period_id: &str,
    date: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "delete from timetable_cover where workspace_id = $1 and class_id = $2
            and section_id is not distinct from $3 and period_id = $4 and date = $5::date",
    )
    .bind(workspace)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(period_id)
    .bind(date)
    .execute(conn)
    .await?;
    Ok(())
}

/// Arrange cover for one lesson on one date, replacing any cover it had.
#[utoipa::path(
    put,
    path = "/v1/timetable/cover",
    tag = "timetable",
    request_body(content = Value, description = "classId, sectionId?, periodId, date, substituteId; reason?"),
    responses(
        (status = 200, body = CoverLessonEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such group, period or person, or no lesson to cover", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The substitute is busy then", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn arrange(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<CoverLessonEnvelope>, AppError> {
    let kept = input::cover_body(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let (place, period_id, date, weekday) = read_lesson(conn, ws, &kept).await?;
    let substitute = input::id_of(&kept, "substituteId")
        .ok_or_else(|| ApiError::invalid("Choose who takes the lesson."))?;
    model::require_member(conn, ws, substitute).await?;
    let reason = clean_text(kept.text("reason").unwrap_or_default(), REASON_MAX);
    model::lock_period(conn, ws, weekday, &period_id).await?;
    let lesson = model::entry_in(conn, ws, &place, weekday, &period_id)
        .await?
        .ok_or_else(|| ApiError::not_found("There is no lesson in that {period} to cover."))?;
    let absent = lesson.teacher.map(|teacher| teacher.id);
    if absent.as_deref() == Some(substitute) {
        return Err(
            ApiError::invalid("That is the lesson's own {staff}. Choose someone else.").into(),
        );
    }
    let cell = (weekday, period_id.as_str());
    if let Some(sentence) = busy_elsewhere(conn, ws, substitute, &place, cell, &date).await? {
        return Err(ApiError::conflict("substitute-busy", sentence).into());
    }
    drop_cover(conn, ws, &place, &period_id, &date).await?;
    insert_cover(
        conn,
        &access,
        &place,
        (&period_id, &date, weekday),
        substitute,
        absent.as_deref(),
        &reason,
    )
    .await?;
    let found = lessons_on(conn, ws, &date, weekday)
        .await?
        .into_iter()
        .find(|l| {
            l.class_id == place.class_id
                && l.section_id == place.section_id
                && l.period_id == period_id
        })
        .filter(|l| l.cover.is_some())
        .ok_or(ApiError::Internal)?;
    tx.commit().await?;
    Ok(Json(CoverLessonEnvelope { lesson: found }))
}

async fn insert_cover(
    conn: &mut PgConnection,
    access: &Access,
    place: &ClassPlace,
    when: (&str, &str, &str),
    substitute: &str,
    absent: Option<&str>,
    reason: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "insert into timetable_cover (id, workspace_id, class_id, section_id, period_id, date, day, substitute_id,
                                       absent_teacher_id, reason, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6::date, $7, $8, $9, $10, $11, $12)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .bind(when.0)
    .bind(when.1)
    .bind(when.2)
    .bind(substitute)
    .bind(absent)
    .bind(reason)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Take the cover off one lesson on one date. Taking it off a lesson with none is fine.
#[utoipa::path(
    post,
    path = "/v1/timetable/cover/clear",
    tag = "timetable",
    request_body(content = Value, description = "classId, sectionId?, periodId, date"),
    responses(
        (status = 200, body = Done),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn clear(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<Done>, AppError> {
    let kept = input::cover_place_body(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let (place, period_id, date, _) = read_lesson(conn, ws, &kept).await?;
    drop_cover(conn, ws, &place, &period_id, &date).await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
