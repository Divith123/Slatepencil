//! The lessons of a day and one lesson's register.

use api_contract::ApiError;
use axum::{Json, extract::State, response::Response};
use domain_academic::{attendance::parse_marks, timetable::week_day_of};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::attendance::{
    input,
    model::{self, Scope},
    policy::{AttendanceEdit, AttendanceView},
    registers::register::{saved, stale},
    registers::save::{Save, Saved, check_members, commit},
    types::LessonRegister,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, query_object},
    state::AppState,
};

const REGISTER_MAX: usize = 500;

/// One lesson of a day that can hold its own register, read off the timetable.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceLesson {
    /// The lesson.
    pub entry_id: String,
    /// The slot's name.
    pub period_name: String,
    /// `HH:MM`.
    pub start_time: String,
    /// `HH:MM`.
    pub end_time: String,
    /// What is taught.
    pub subject_name: String,
    /// Who teaches it.
    pub teacher_name: Option<String>,
    /// The class.
    pub class_name: String,
    /// The section, if it has any.
    pub section_id: Option<String>,
    /// Its name.
    pub section_name: Option<String>,
    /// Whether the lesson's register was taken.
    pub taken: bool,
    /// Students in the group.
    pub students: i64,
    /// Students with a mark in the lesson.
    pub marked: i64,
}

/// Every lesson the timetable holds on a day.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceLessons {
    /// The day.
    pub date: String,
    /// Today where the institution is.
    pub today: String,
    /// Whether the institution is open that day.
    pub working_day: bool,
    /// The lessons, in the order of the day.
    pub slots: Vec<AttendanceLesson>,
}

/// Every lesson the timetable holds on a day, with how far each register is.
#[utoipa::path(
    get,
    path = "/v1/attendance/periods",
    tag = "attendance",
    params(("date" = Option<String>, Query, description = "YYYY-MM-DD; today when left out")),
    responses(
        (status = 200, body = AttendanceLessons),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn periods(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    params: Params,
) -> Result<Json<AttendanceLessons>, AppError> {
    let query = input::date_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let date = model::read_date(query.text("date"), &clock.today, false)?;
    let day = week_day_of(&date).unwrap_or_default();
    let slots = sqlx::query_as(
        "select e.id as entry_id, p.name as period_name, p.start_time, p.end_time, s.name as subject_name,
                u.name as teacher_name, c.name as class_name, e.section_id, sec.name as section_name,
                exists (select 1 from attendance_period_register g
                         where g.workspace_id = e.workspace_id and g.entry_id = e.id and g.date = $3::date) as taken,
                (select count(*) from student st where st.workspace_id = e.workspace_id and st.class_id = e.class_id
                    and st.section_id is not distinct from e.section_id) as students,
                (select count(*) from attendance_period_record r
                  where r.workspace_id = e.workspace_id and r.entry_id = e.id and r.date = $3::date) as marked
           from timetable_entry e
           join period p on p.id = e.period_id
           join subject s on s.id = e.subject_id
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
           left join workspace_member m on m.id = e.teacher_id
           left join \"user\" u on u.id = m.user_id
          where e.workspace_id = $1 and e.day = $2 and not p.is_break
          order by p.start_time, c.position, c.name, sec.name, e.id",
    )
    .bind(ws)
    .bind(day)
    .bind(&date)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(AttendanceLessons {
        working_day: clock.working_day(&date),
        today: clock.today,
        date,
        slots,
    }))
}

/// The students of one lesson and how each was marked in it.
#[utoipa::path(
    get,
    path = "/v1/attendance/period-register",
    tag = "attendance",
    params(
        ("entryId" = String, Query, description = "The lesson"),
        ("date" = Option<String>, Query, description = "YYYY-MM-DD; today when left out"),
    ),
    responses(
        (status = 200, body = LessonRegister),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn period_register(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    params: Params,
) -> Result<Json<LessonRegister>, AppError> {
    let query = input::period_register_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let date = model::read_date(query.text("date"), &clock.today, false)?;
    let lesson =
        model::lesson_of(conn, ws, query.text("entryId").unwrap_or_default(), &date).await?;
    Ok(Json(
        model::period_register(conn, ws, &clock, &lesson, &date).await?,
    ))
}

/// Save the marks of one lesson's register, by the same rules as a day's: the revision the caller
/// read is matched, a resent batch is answered and never applied twice, a mark that stood is not
/// changed or taken back without a reason, and every change is recorded. A lesson's absence tells
/// no one by itself: the day's register decides who was absent for the day.
#[utoipa::path(
    put,
    path = "/v1/attendance/period-register",
    tag = "attendance",
    request_body(content = Value, description = "entryId, date, entries [{studentId, status|null, note?}]; revision?, batchId?, reason?"),
    responses(
        (status = 200, body = LessonRegister),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The register changed since it was read (the body is the register), or the batch id was used for different marks", body = LessonRegister),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn save_period_register(
    State(state): State<AppState>,
    access: Permitted<AttendanceEdit>,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let kept = input::period_register_body(&body)?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let date = model::read_date(kept.text("date"), &clock.today, true)?;
    if date > clock.today {
        return Err(ApiError::invalid("Attendance cannot be marked for a future date.").into());
    }
    let lesson =
        model::lesson_of(conn, ws, kept.text("entryId").unwrap_or_default(), &date).await?;
    let entries = parse_marks(kept.0.get("entries"), REGISTER_MAX).map_err(ApiError::invalid)?;
    let options = input::options_of(&kept);
    let scope = Scope::Lesson(&lesson);
    check_members(conn, ws, scope, &entries).await?;
    let outcome = commit(
        conn,
        &Save {
            access: &access,
            scope,
            date: &date,
            entries: &entries,
            options: &options,
        },
    )
    .await?;
    let current = model::period_register(conn, ws, &clock, &lesson, &date).await?;
    tx.commit().await?;
    Ok(match outcome {
        Saved::Stale => stale(&current),
        Saved::Done { replay } => saved(&current, replay),
    })
}
