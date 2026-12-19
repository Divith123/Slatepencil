//! What attendance returns, and the reads its routes share: the clock, the roster, the header and
//! the trail of a register.

use api_contract::ApiError;
use domain_academic::{
    attendance::is_working_day,
    timetable::{parse_iso_date, week_day_of},
};
use domain_core::names::full_name;
use sqlx::{FromRow, PgConnection};

use super::types::{
    AttendanceChange, AttendanceRegister, AttendanceSheet, AttendanceStamp, AttendanceStudent,
    LessonRegister,
};
use crate::{error::AppError, shared::workspace_now, timetable::ClassPlace};

/// The most changes a register or a history answers with.
pub(super) const CHANGES_MAX: i64 = 50;

/// `YYYY-MM-DDTHH:MM:SS.mmmZ`, as `Date#toISOString` writes a moment kept in UTC.
pub(super) const ISO: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

/// One lesson of the timetable, with the names its register is read by.
#[derive(Debug, Clone, FromRow)]
pub(super) struct Lesson {
    pub(super) entry_id: String,
    pub(super) class_id: String,
    pub(super) class_name: String,
    pub(super) section_id: Option<String>,
    pub(super) section_name: Option<String>,
    pub(super) period_name: String,
    pub(super) start_time: String,
    pub(super) end_time: String,
    pub(super) subject_name: String,
    pub(super) teacher_name: Option<String>,
}

/// Which register: a day's for a group, or a lesson's.
#[derive(Debug, Clone, Copy)]
pub(super) enum Scope<'a> {
    Day(&'a ClassPlace),
    Lesson(&'a Lesson),
}

impl Scope<'_> {
    pub(super) fn class_id(&self) -> &str {
        match self {
            Self::Day(place) => &place.class_id,
            Self::Lesson(lesson) => &lesson.class_id,
        }
    }

    pub(super) fn section_id(&self) -> Option<&str> {
        match self {
            Self::Day(place) => place.section_id.as_deref(),
            Self::Lesson(lesson) => lesson.section_id.as_deref(),
        }
    }

    pub(super) fn entry_id(&self) -> Option<&str> {
        match self {
            Self::Day(_) => None,
            Self::Lesson(lesson) => Some(&lesson.entry_id),
        }
    }
}

/// The institution's date today, and what it needs to judge whether a date is a school day.
pub(super) struct Clock {
    pub(super) today: String,
    week: Vec<String>,
    saturday_off: String,
}

impl Clock {
    /// Whether the institution is open on `date`.
    pub(super) fn working_day(&self, date: &str) -> bool {
        let week: Vec<&str> = self.week.iter().map(String::as_str).collect();
        is_working_day(date, &week, &self.saturday_off)
    }
}

pub(super) async fn clock(conn: &mut PgConnection, workspace: &str) -> Result<Clock, AppError> {
    let row: Option<(sqlx::types::Json<Vec<serde_json::Value>>, String)> =
        sqlx::query_as("select working_week, saturday_off from workspace where id = $1")
            .bind(workspace)
            .fetch_optional(&mut *conn)
            .await?;
    let (week, saturday_off) = row.map_or_else(
        || (Vec::new(), "none".to_owned()),
        |(week, off)| {
            (
                week.0
                    .into_iter()
                    .filter_map(|d| d.as_str().map(str::to_owned))
                    .collect(),
                off,
            )
        },
    );
    Ok(Clock {
        today: workspace_now::today(conn, workspace).await?,
        week,
        saturday_off,
    })
}

/// The date asked for, today when none was, or a 400 when it is not a real date.
pub(super) fn read_date(
    raw: Option<&str>,
    today: &str,
    required: bool,
) -> Result<String, AppError> {
    match raw {
        None | Some("") if required => Err(ApiError::invalid("Choose the date.").into()),
        None | Some("") => Ok(today.to_owned()),
        Some(text) => parse_iso_date(text)
            .map(str::to_owned)
            .ok_or_else(|| ApiError::invalid("Choose a real date.").into()),
    }
}

#[derive(FromRow)]
struct RosterRow {
    id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    status: Option<String>,
    note: Option<String>,
}

/// The students of a register and how each was marked, in roll-call order. A day's register reads
/// the day's marks; a lesson's reads the marks of that lesson alone.
async fn roster(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
    date: &str,
) -> Result<Vec<AttendanceStudent>, AppError> {
    let join = match scope {
        Scope::Day(_) => {
            "left join attendance_record r on r.student_id = s.id and r.date = $4::date"
        }
        Scope::Lesson(_) => {
            "left join attendance_period_record r on r.student_id = s.id and r.date = $4::date and r.entry_id = $5"
        }
    };
    let query = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.id, s.first_name, s.last_name, s.admission_number, r.status, r.note
           from student s {join}
          where s.workspace_id = $1 and s.class_id = $2 and s.section_id is not distinct from $3
          order by lower(s.first_name), lower(s.last_name), s.id"
    )))
    .bind(workspace)
    .bind(scope.class_id())
    .bind(scope.section_id())
    .bind(date);
    let rows: Vec<RosterRow> = match scope.entry_id() {
        Some(entry) => query.bind(entry).fetch_all(conn).await?,
        None => query.fetch_all(conn).await?,
    };
    Ok(rows
        .into_iter()
        .map(|row| AttendanceStudent {
            id: row.id,
            first_name: row.first_name,
            last_name: row.last_name,
            admission_number: row.admission_number,
            status: row.status,
            note: row.note.unwrap_or_default(),
        })
        .collect())
}

#[derive(FromRow)]
struct TrailRow {
    student_id: String,
    first_name: String,
    last_name: String,
    prior_status: Option<String>,
    prior_note: String,
    new_status: Option<String>,
    new_note: String,
    reason: String,
    actor_name: String,
    at: String,
}

/// The recorded changes of one register, newest first, capped. A day's register keeps the changes
/// of its class and section that belong to no lesson; a lesson's keeps its own.
async fn trail(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
    date: &str,
) -> Result<Vec<AttendanceChange>, AppError> {
    let which = match scope {
        Scope::Day(_) => {
            "c.class_id = $3 and c.section_id is not distinct from $4 and c.entry_id is null"
        }
        Scope::Lesson(_) => "c.entry_id = $3",
    };
    let query = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.student_id, s.first_name, s.last_name, c.prior_status, c.prior_note, c.new_status, c.new_note,
                c.reason, c.actor_name, to_char(c.created_at, {ISO}) as at
           from attendance_correction c join student s on s.id = c.student_id
          where c.workspace_id = $1 and c.date = $2::date and {which}
          order by c.created_at desc, c.id limit {CHANGES_MAX}"
    )))
    .bind(workspace)
    .bind(date);
    let rows: Vec<TrailRow> = match scope {
        Scope::Day(place) => {
            query
                .bind(&place.class_id)
                .bind(&place.section_id)
                .fetch_all(conn)
                .await?
        }
        Scope::Lesson(lesson) => query.bind(&lesson.entry_id).fetch_all(conn).await?,
    };
    Ok(rows
        .into_iter()
        .map(|row| AttendanceChange {
            date: date.to_owned(),
            student_id: row.student_id,
            student_name: full_name(&row.first_name, Some(&row.last_name)),
            prior_status: row.prior_status,
            prior_note: row.prior_note,
            new_status: row.new_status,
            new_note: row.new_note,
            reason: row.reason,
            actor_name: row.actor_name,
            at: row.at,
        })
        .collect())
}

#[derive(FromRow)]
struct HeaderRow {
    posted_by_name: String,
    posted_at: String,
    corrected_by_name: String,
    corrected_at: Option<String>,
    corrections: i32,
    revision: i32,
}

async fn header(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
    date: &str,
) -> Result<Option<HeaderRow>, AppError> {
    let columns = format!(
        "posted_by_name, to_char(posted_at, {ISO}) as posted_at, corrected_by_name,
         to_char(corrected_at, {ISO}) as corrected_at, corrections, revision"
    );
    Ok(match scope {
        Scope::Day(place) => {
            sqlx::query_as(sqlx::AssertSqlSafe(format!(
                "select {columns} from attendance_register
                  where workspace_id = $1 and class_id = $2 and date = $3::date and section_id is not distinct from $4"
            )))
            .bind(workspace)
            .bind(&place.class_id)
            .bind(date)
            .bind(&place.section_id)
            .fetch_optional(conn)
            .await?
        }
        Scope::Lesson(lesson) => {
            sqlx::query_as(sqlx::AssertSqlSafe(format!(
                "select {columns} from attendance_period_register
                  where workspace_id = $1 and entry_id = $2 and date = $3::date"
            )))
            .bind(workspace)
            .bind(&lesson.entry_id)
            .bind(date)
            .fetch_optional(conn)
            .await?
        }
    })
}

/// A register's students, header and trail.
pub(super) async fn sheet(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
    date: &str,
) -> Result<AttendanceSheet, AppError> {
    let students = roster(conn, workspace, scope, date).await?;
    let head = header(conn, workspace, scope, date).await?;
    let changes = trail(conn, workspace, scope, date).await?;
    Ok(AttendanceSheet {
        students,
        corrected_by: head.as_ref().and_then(|h| {
            h.corrected_at.as_ref().map(|at| AttendanceStamp {
                name: h.corrected_by_name.clone(),
                at: at.clone(),
            })
        }),
        corrections: head.as_ref().map_or(0, |h| h.corrections),
        revision: head.as_ref().map_or(0, |h| h.revision),
        posted_by: head.map(|h| AttendanceStamp {
            name: h.posted_by_name,
            at: h.posted_at,
        }),
        changes,
    })
}

/// A day's register as the screens read it.
pub(super) async fn register(
    conn: &mut PgConnection,
    workspace: &str,
    clock: &Clock,
    place: &ClassPlace,
    date: &str,
) -> Result<AttendanceRegister, AppError> {
    Ok(AttendanceRegister {
        date: date.to_owned(),
        today: clock.today.clone(),
        working_day: clock.working_day(date),
        class_id: place.class_id.clone(),
        class_name: place.class_name.clone(),
        section_id: place.section_id.clone(),
        section_name: place.section_name.clone(),
        sheet: sheet(conn, workspace, Scope::Day(place), date).await?,
    })
}

/// A lesson's register as the screens read it.
pub(super) async fn period_register(
    conn: &mut PgConnection,
    workspace: &str,
    clock: &Clock,
    lesson: &Lesson,
    date: &str,
) -> Result<LessonRegister, AppError> {
    Ok(LessonRegister {
        date: date.to_owned(),
        today: clock.today.clone(),
        working_day: clock.working_day(date),
        class_id: lesson.class_id.clone(),
        class_name: lesson.class_name.clone(),
        section_id: lesson.section_id.clone(),
        section_name: lesson.section_name.clone(),
        entry_id: lesson.entry_id.clone(),
        period_name: lesson.period_name.clone(),
        start_time: lesson.start_time.clone(),
        end_time: lesson.end_time.clone(),
        subject_name: lesson.subject_name.clone(),
        teacher_name: lesson.teacher_name.clone(),
        sheet: sheet(conn, workspace, Scope::Lesson(lesson), date).await?,
    })
}

/// One lesson of the timetable, or 400 when it is not ours or is not on that day.
pub(super) async fn lesson_of(
    conn: &mut PgConnection,
    workspace: &str,
    entry_id: &str,
    date: &str,
) -> Result<Lesson, AppError> {
    let found: Option<(Lesson, String)> = sqlx::query_as::<_, LessonWithDay>(
        "select e.id as entry_id, e.class_id, c.name as class_name, e.section_id, sec.name as section_name,
                p.name as period_name, p.start_time, p.end_time, s.name as subject_name, u.name as teacher_name,
                e.day
           from timetable_entry e
           join period p on p.id = e.period_id
           join subject s on s.id = e.subject_id
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
           left join workspace_member m on m.id = e.teacher_id
           left join \"user\" u on u.id = m.user_id
          where e.id = $1 and e.workspace_id = $2",
    )
    .bind(entry_id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .map(|row| (row.lesson, row.day));
    let (lesson, day) = found.ok_or_else(|| ApiError::invalid("Choose the lesson."))?;
    if Some(day.as_str()) != week_day_of(date) {
        return Err(ApiError::invalid("That lesson is not on the timetable that day.").into());
    }
    Ok(lesson)
}

#[derive(FromRow)]
struct LessonWithDay {
    #[sqlx(flatten)]
    lesson: Lesson,
    day: String,
}
