//! Who teaches what: the rooms booked twice, everyone's lesson count and one teacher's week.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::timetable::{RoomClash, RoomUse, room_clashes};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::timetable::{
    model::{TimetablePerson, TimetableSubjectRef},
    policy::TimetableView,
    week::place::place_name,
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// A room with more than one lesson in it in a period of a weekday.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimetableClash {
    /// `mon` … `sun`.
    pub day: String,
    /// The slot.
    pub period_id: String,
    /// Its name.
    pub period_name: String,
    /// The room.
    pub room: String,
    /// Every group that has a lesson in the room then, `Class 5 · A`.
    pub places: Vec<String>,
}

impl From<RoomClash> for TimetableClash {
    fn from(clash: RoomClash) -> Self {
        Self {
            day: clash.day,
            period_id: clash.period_id,
            period_name: clash.period_name,
            room: clash.room,
            places: clash.places,
        }
    }
}

/// The rooms booked for two lessons at once.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableClashList {
    /// Each room, weekday and period with more than one lesson in it.
    pub rooms: Vec<TimetableClash>,
}

/// Someone who can teach, with how many lessons a week they do.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TimetableTeacher {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their picture, if they have one.
    pub image: Option<String>,
    /// Their role.
    pub role: String,
    /// Lessons a week.
    pub lessons: i64,
}

/// Everyone who can teach.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableTeacherList {
    /// By name.
    pub teachers: Vec<TimetableTeacher>,
}

/// One lesson in a teacher's week.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimetableTeacherEntry {
    /// The lesson.
    pub id: String,
    /// `mon` … `sun`.
    pub day: String,
    /// The slot.
    pub period_id: String,
    /// The class.
    pub class_name: String,
    /// The section, if it has any.
    pub section_name: Option<String>,
    /// What is taught.
    pub subject: TimetableSubjectRef,
    /// The room, or empty.
    pub room: String,
}

/// One teacher's week across every class.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableTeacherGrid {
    /// The teacher.
    pub teacher: TimetablePerson,
    /// Their lessons.
    pub entries: Vec<TimetableTeacherEntry>,
}

#[derive(FromRow)]
struct UseRow {
    day: String,
    period_id: String,
    period_name: String,
    room: String,
    class_name: String,
    section_name: Option<String>,
}

#[derive(FromRow)]
struct LessonRow {
    id: String,
    day: String,
    period_id: String,
    class_name: String,
    section_name: Option<String>,
    subject_id: String,
    subject_name: String,
    subject_code: String,
    room: String,
}

/// Rooms booked for two lessons at once: each room, weekday and period with more than one lesson
/// in it. A lesson saved now cannot make one, but lessons set before rooms were checked can.
#[utoipa::path(
    get,
    path = "/v1/timetable/clashes",
    tag = "timetable",
    responses(
        (status = 200, body = TimetableClashList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn clashes(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
) -> Result<Json<TimetableClashList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let rows: Vec<UseRow> = sqlx::query_as(
        "select e.day, e.period_id, p.name as period_name, e.room, c.name as class_name, sec.name as section_name
           from timetable_entry e
           join period p on p.id = e.period_id
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
          where e.workspace_id = $1 and e.room <> ''
          order by p.start_time, c.position, c.name, sec.name, e.id",
    )
    .bind(&access.workspace_id)
    .fetch_all(tx.conn())
    .await?;
    let uses: Vec<RoomUse> = rows
        .into_iter()
        .map(|row| RoomUse {
            place: place_name(&row.class_name, row.section_name.as_deref()),
            day: row.day,
            period_id: row.period_id,
            period_name: row.period_name,
            room: row.room,
        })
        .collect();
    Ok(Json(TimetableClashList {
        rooms: room_clashes(&uses)
            .into_iter()
            .map(TimetableClash::from)
            .collect(),
    }))
}

/// Everyone who can teach (any member but a parent), with how many lessons a week they teach.
#[utoipa::path(
    get,
    path = "/v1/timetable/teachers",
    tag = "timetable",
    responses(
        (status = 200, body = TimetableTeacherList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn teachers(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
) -> Result<Json<TimetableTeacherList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let teachers = sqlx::query_as(
        "select m.id, u.name, u.image, m.role,
                (select count(*) from timetable_entry e where e.teacher_id = m.id and e.workspace_id = m.workspace_id) as lessons
           from workspace_member m join \"user\" u on u.id = m.user_id
          where m.workspace_id = $1 and m.role <> $2
          order by lower(u.name), m.id",
    )
    .bind(&access.workspace_id)
    .bind(authz::roles::PORTAL_ROLE)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(TimetableTeacherList { teachers }))
}

/// One teacher's week across every class.
#[utoipa::path(
    get,
    path = "/v1/timetable/teachers/{memberId}",
    tag = "timetable",
    params(("memberId" = String, Path, description = "The membership")),
    responses(
        (status = 200, body = TimetableTeacherGrid),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn teacher_grid(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
    Path(member_id): Path<String>,
) -> Result<Json<TimetableTeacherGrid>, AppError> {
    record_id(&member_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let teacher: TimetablePerson = sqlx::query_as(
        "select m.id, u.name, u.image from workspace_member m join \"user\" u on u.id = m.user_id
          where m.id = $1 and m.workspace_id = $2 and m.role <> $3",
    )
    .bind(&member_id)
    .bind(&access.workspace_id)
    .bind(authz::roles::PORTAL_ROLE)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That person was not found."))?;
    let rows: Vec<LessonRow> = sqlx::query_as(
        "select e.id, e.day, e.period_id, c.name as class_name, sec.name as section_name,
                s.id as subject_id, s.name as subject_name, s.code as subject_code, e.room
           from timetable_entry e
           join subject s on s.id = e.subject_id
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
          where e.workspace_id = $1 and e.teacher_id = $2
          order by e.created_at, e.id",
    )
    .bind(&access.workspace_id)
    .bind(&member_id)
    .fetch_all(conn)
    .await?;
    let entries = rows
        .into_iter()
        .map(|row| TimetableTeacherEntry {
            id: row.id,
            day: row.day,
            period_id: row.period_id,
            class_name: row.class_name,
            section_name: row.section_name,
            subject: TimetableSubjectRef {
                id: row.subject_id,
                name: row.subject_name,
                code: row.subject_code,
            },
            room: row.room,
        })
        .collect();
    Ok(Json(TimetableTeacherGrid { teacher, entries }))
}
