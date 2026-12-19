//! Cover for the lessons of one date: someone takes a lesson whose teacher is away. The weekly
//! timetable stays as it is; cover is kept beside it, for one date. Nobody covers a lesson in a
//! period in which they teach their own, or cover another.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_academic::timetable::{parse_iso_date, week_day_of};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::timetable::{
    input,
    model::{self, TimetablePerson, TimetableSubjectRef},
    policy::TimetableView,
    week::place::place_name,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object},
    state::AppState,
};

/// The cover arranged for a lesson.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CoverArrangement {
    /// Who takes the lesson.
    pub substitute: TimetablePerson,
    /// Why its teacher is away.
    pub reason: String,
    /// Who arranged it.
    pub by_name: String,
}

/// One lesson on a date, and the cover arranged for it if its teacher is away.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CoverLesson {
    /// The class.
    pub class_id: String,
    /// The section, if it has any.
    pub section_id: Option<String>,
    /// `Class 5 · A`.
    pub place: String,
    /// The slot.
    pub period_id: String,
    /// What is taught.
    pub subject: TimetableSubjectRef,
    /// Who teaches it.
    pub teacher: Option<TimetablePerson>,
    /// The room, or empty.
    pub room: String,
    /// The cover, if any.
    pub cover: Option<CoverArrangement>,
}

/// Who cannot take another lesson in a period.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CoverBusy {
    /// The slot.
    pub period_id: String,
    /// Everyone teaching their own lesson or covering one then.
    pub member_ids: Vec<String>,
}

/// The lessons of one date, and who cannot take another lesson in each period.
#[derive(Debug, Serialize, ToSchema)]
pub struct CoverDay {
    /// The date asked for.
    pub date: String,
    /// Today where the institution is, so a screen can step from it.
    pub today: String,
    /// The weekday id of the date.
    pub day: &'static str,
    /// Whether lessons are held on that weekday.
    pub teaching: bool,
    /// The lessons, in the order of the day.
    pub lessons: Vec<CoverLesson>,
    /// Per period: who is busy.
    pub busy: Vec<CoverBusy>,
}

/// A lesson that now has cover.
#[derive(Debug, Serialize, ToSchema)]
pub struct CoverLessonEnvelope {
    /// The lesson, with its cover.
    pub lesson: CoverLesson,
}

#[derive(FromRow)]
struct LessonRow {
    class_id: String,
    section_id: Option<String>,
    class_name: String,
    section_name: Option<String>,
    period_id: String,
    subject_id: String,
    subject_name: String,
    subject_code: String,
    room: String,
    teacher_id: Option<String>,
    teacher_name: Option<String>,
    teacher_image: Option<String>,
    substitute_id: Option<String>,
    substitute_name: Option<String>,
    substitute_image: Option<String>,
    reason: Option<String>,
    cover_by: Option<String>,
}

impl From<LessonRow> for CoverLesson {
    fn from(row: LessonRow) -> Self {
        Self {
            place: place_name(&row.class_name, row.section_name.as_deref()),
            class_id: row.class_id,
            section_id: row.section_id,
            period_id: row.period_id,
            subject: TimetableSubjectRef {
                id: row.subject_id,
                name: row.subject_name,
                code: row.subject_code,
            },
            teacher: row.teacher_id.map(|id| TimetablePerson {
                id,
                name: row.teacher_name.unwrap_or_default(),
                image: row.teacher_image,
            }),
            room: row.room,
            cover: row.substitute_id.map(|id| CoverArrangement {
                substitute: TimetablePerson {
                    id,
                    name: row.substitute_name.unwrap_or_default(),
                    image: row.substitute_image,
                },
                reason: row.reason.unwrap_or_default(),
                by_name: row.cover_by.unwrap_or_default(),
            }),
        }
    }
}

/// The lessons held on a date, in the order of the day, each with its cover.
pub(in crate::timetable) async fn lessons_on(
    conn: &mut PgConnection,
    workspace: &str,
    date: &str,
    day: &str,
) -> Result<Vec<CoverLesson>, AppError> {
    let rows: Vec<LessonRow> = sqlx::query_as(
        "select e.class_id, e.section_id, c.name as class_name, sec.name as section_name, e.period_id,
                s.id as subject_id, s.name as subject_name, s.code as subject_code, e.room,
                tm.id as teacher_id, tu.name as teacher_name, tu.image as teacher_image,
                sm.id as substitute_id, su.name as substitute_name, su.image as substitute_image,
                cv.reason, cv.actor_name as cover_by
           from timetable_entry e
           join subject s on s.id = e.subject_id
           join school_class c on c.id = e.class_id
           left join class_section sec on sec.id = e.section_id
           join period p on p.id = e.period_id
           left join workspace_member tm on tm.id = e.teacher_id
           left join \"user\" tu on tu.id = tm.user_id
           left join timetable_cover cv on cv.workspace_id = $1 and cv.class_id = e.class_id
                and coalesce(cv.section_id, '') = coalesce(e.section_id, '')
                and cv.period_id = e.period_id and cv.date = $3::date
           left join workspace_member sm on sm.id = cv.substitute_id
           left join \"user\" su on su.id = sm.user_id
          where e.workspace_id = $1 and e.day = $2
          order by p.start_time, c.position, c.name, sec.name, e.id",
    )
    .bind(workspace)
    .bind(day)
    .bind(date)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(CoverLesson::from).collect())
}

/// Per period, everyone teaching their own lesson or covering one, in the order first met.
fn busy_by_period(lessons: &[CoverLesson], covers: &[(String, String)]) -> Vec<CoverBusy> {
    let mut busy: Vec<CoverBusy> = Vec::new();
    let teaching = lessons.iter().filter_map(|l| {
        l.teacher
            .as_ref()
            .map(|t| (l.period_id.as_str(), t.id.as_str()))
    });
    let covering = covers.iter().map(|(p, m)| (p.as_str(), m.as_str()));
    for (period_id, member) in teaching.chain(covering) {
        let at = busy
            .iter()
            .position(|b| b.period_id == period_id)
            .unwrap_or_else(|| {
                busy.push(CoverBusy {
                    period_id: period_id.to_owned(),
                    member_ids: Vec::new(),
                });
                busy.len() - 1
            });
        if let Some(entry) = busy.get_mut(at)
            && !entry.member_ids.iter().any(|m| m == member)
        {
            entry.member_ids.push(member.to_owned());
        }
    }
    busy
}

/// The lessons of one date with any cover arranged, and who is busy in each period.
#[utoipa::path(
    get,
    path = "/v1/timetable/cover",
    tag = "timetable",
    params(("date" = Option<String>, Query, description = "YYYY-MM-DD; today when left out")),
    responses(
        (status = 200, body = CoverDay),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn day(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
    params: Params,
) -> Result<Json<CoverDay>, AppError> {
    let query = input::cover_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let (days, today) = model::calendar(conn, ws).await?;
    let date = match query.text("date") {
        None => today.clone(),
        Some(raw) => parse_iso_date(raw)
            .ok_or_else(|| ApiError::invalid("Choose a date."))?
            .to_owned(),
    };
    let weekday = week_day_of(&date).ok_or_else(|| ApiError::invalid("Choose a date."))?;
    if !days.contains(&weekday) {
        return Ok(Json(CoverDay {
            date,
            today,
            day: weekday,
            teaching: false,
            lessons: Vec::new(),
            busy: Vec::new(),
        }));
    }
    let lessons = lessons_on(conn, ws, &date, weekday).await?;
    let covers: Vec<(String, String)> = sqlx::query_as(
        "select period_id, substitute_id from timetable_cover
          where workspace_id = $1 and date = $2::date order by created_at, id",
    )
    .bind(ws)
    .bind(&date)
    .fetch_all(conn)
    .await?;
    let busy = busy_by_period(&lessons, &covers);
    Ok(Json(CoverDay {
        date,
        today,
        day: weekday,
        teaching: true,
        lessons,
        busy,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lesson(period: &str, teacher: Option<&str>) -> CoverLesson {
        CoverLesson {
            class_id: "c".into(),
            section_id: None,
            place: "Class 5".into(),
            period_id: period.into(),
            subject: TimetableSubjectRef {
                id: "s".into(),
                name: "Maths".into(),
                code: String::new(),
            },
            teacher: teacher.map(|id| TimetablePerson {
                id: id.into(),
                name: id.into(),
                image: None,
            }),
            room: String::new(),
            cover: None,
        }
    }

    #[test]
    fn nobody_is_busy_twice_in_a_period_and_a_lesson_without_a_teacher_busies_nobody() {
        let lessons = [
            lesson("p1", Some("a")),
            lesson("p1", Some("a")),
            lesson("p2", None),
            lesson("p1", Some("b")),
        ];
        let covers = [
            ("p1".to_owned(), "c".to_owned()),
            ("p2".to_owned(), "a".to_owned()),
            ("p1".to_owned(), "a".to_owned()),
        ];
        let busy = busy_by_period(&lessons, &covers);
        let shown: Vec<_> = busy
            .iter()
            .map(|b| (b.period_id.as_str(), b.member_ids.clone()))
            .collect();
        assert_eq!(
            shown,
            [
                ("p1", vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]),
                ("p2", vec!["a".to_owned()])
            ]
        );
    }
}
