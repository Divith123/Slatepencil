//! The weekly timetable: the setup, a section's week, and one cell of it.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_academic::timetable::parse_day;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::timetable::{
    input,
    model::{self, ENTRY_SELECT, EntryRow, TimetableEntry, TimetablePeriod, TimetableSubject},
    policy::TimetableView,
    week::place::{ClassPlace, find_place, place_name, place_of},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object},
    state::AppState,
};

/// What a timetable is built from.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableSetup {
    /// The weekday ids lessons are held on, Monday first.
    pub days: Vec<&'static str>,
    /// The slots of the school day.
    pub periods: Vec<TimetablePeriod>,
    /// The subjects taught.
    pub subjects: Vec<TimetableSubject>,
}

/// One section's week.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClassGrid {
    /// The group.
    pub place: ClassPlace,
    /// Its lessons.
    pub entries: Vec<TimetableEntry>,
}

/// A teacher who is teaching somewhere else in a period.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BusyTeacher {
    /// The teacher.
    pub teacher_id: String,
    /// The group they are with, `Class 5 · A`.
    #[serde(rename = "where")]
    pub place: String,
}

/// A room that is in use somewhere else in a period.
#[derive(Debug, Serialize, ToSchema)]
pub struct BusyRoom {
    /// The room.
    pub room: String,
    /// The group using it.
    #[serde(rename = "where")]
    pub place: String,
}

/// One cell of a section's week.
#[derive(Debug, Serialize, ToSchema)]
pub struct SlotView {
    /// The lesson in the cell, if there is one.
    pub entry: Option<TimetableEntry>,
    /// Teachers busy elsewhere then.
    pub busy: Vec<BusyTeacher>,
    /// Rooms in use elsewhere then.
    pub rooms: Vec<BusyRoom>,
}

/// A lesson that was set.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableEntryEnvelope {
    /// The lesson.
    pub entry: TimetableEntry,
}

#[derive(FromRow)]
struct SlotRow {
    #[sqlx(flatten)]
    entry: EntryRow,
    class_id: String,
    section_id: Option<String>,
    class_name: String,
    section_name: Option<String>,
}

/// The days, the slots of the day and the subjects a timetable is built from.
#[utoipa::path(
    get,
    path = "/v1/timetable/setup",
    tag = "timetable",
    responses(
        (status = 200, body = TimetableSetup),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn setup(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
) -> Result<Json<TimetableSetup>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (days, _) = model::calendar(conn, &access.workspace_id).await?;
    let periods = model::periods(conn, &access.workspace_id).await?;
    let subjects = model::subjects(conn, &access.workspace_id).await?;
    Ok(Json(TimetableSetup {
        days,
        periods,
        subjects,
    }))
}

/// One section's week. With `first=1` and no class named, the first section of the first class.
#[utoipa::path(
    get,
    path = "/v1/timetable/class",
    tag = "timetable",
    params(
        ("classId" = Option<String>, Query, description = "The class"),
        ("sectionId" = Option<String>, Query, description = "Its section, if it has any"),
        ("first" = Option<String>, Query, description = "1 to open on the first group"),
    ),
    responses(
        (status = 200, body = ClassGrid),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn class_grid(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
    params: Params,
) -> Result<Json<ClassGrid>, AppError> {
    let query = input::grid_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let place = place_of(
        conn,
        &access.workspace_id,
        query.text("classId"),
        query.text("sectionId"),
        query.text("first"),
    )
    .await?;
    let rows: Vec<EntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ENTRY_SELECT} where e.workspace_id = $1 and e.class_id = $2 and e.section_id is not distinct from $3
          order by e.created_at, e.id"
    )))
    .bind(&access.workspace_id)
    .bind(&place.class_id)
    .bind(&place.section_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(ClassGrid {
        place,
        entries: rows.into_iter().map(TimetableEntry::from).collect(),
    }))
}

/// One cell of a section's week, and the teachers and rooms busy elsewhere then, so the person
/// choosing is not offered a teacher or a room that is taken.
#[utoipa::path(
    get,
    path = "/v1/timetable/slot",
    tag = "timetable",
    params(
        ("classId" = Option<String>, Query, description = "The class"),
        ("sectionId" = Option<String>, Query, description = "Its section"),
        ("day" = Option<String>, Query, description = "mon … sun"),
        ("periodId" = Option<String>, Query, description = "The slot"),
    ),
    responses(
        (status = 200, body = SlotView),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn slot(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
    params: Params,
) -> Result<Json<SlotView>, AppError> {
    let query = input::slot_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let ws = &access.workspace_id;
    let place = find_place(conn, ws, query.text("classId"), query.text("sectionId")).await?;
    let day = query
        .text("day")
        .and_then(parse_day)
        .ok_or_else(|| ApiError::invalid("Choose a day."))?;
    let period = model::find_period(conn, ws, query.text("periodId")).await?;
    let rows: Vec<SlotRow> = sqlx::query_as(
        "select e.id, e.day, e.period_id, s.id as subject_id, s.name as subject_name, s.code as subject_code,
                m.id as teacher_id, u.name as teacher_name, u.image as teacher_image, e.room,
                e.class_id, e.section_id, c.name as class_name, sec.name as section_name
           from timetable_entry e
           join subject s on s.id = e.subject_id
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
           left join workspace_member m on m.id = e.teacher_id
           left join \"user\" u on u.id = m.user_id
          where e.workspace_id = $1 and e.day = $2 and e.period_id = $3
          order by c.position, c.name, sec.name, e.id",
    )
    .bind(ws)
    .bind(day)
    .bind(&period.id)
    .fetch_all(&mut *conn)
    .await?;
    let mut view = SlotView {
        entry: None,
        busy: Vec::new(),
        rooms: Vec::new(),
    };
    for row in rows {
        let mine = row.class_id == place.class_id && row.section_id == place.section_id;
        let elsewhere = place_name(&row.class_name, row.section_name.as_deref());
        let entry = TimetableEntry::from(row.entry);
        if mine {
            view.entry = Some(entry);
            continue;
        }
        if let Some(teacher) = &entry.teacher {
            view.busy.push(BusyTeacher {
                teacher_id: teacher.id.clone(),
                place: elsewhere.clone(),
            });
        }
        if !entry.room.is_empty() {
            view.rooms.push(BusyRoom {
                room: entry.room,
                place: elsewhere,
            });
        }
    }
    Ok(Json(view))
}
