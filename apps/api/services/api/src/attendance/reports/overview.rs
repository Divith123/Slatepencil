//! The day across the school: every register and how far along it is, and how well the last school
//! days were covered.

use std::collections::HashMap;

use axum::{Json, extract::State};
use domain_core::names::compare_names;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::attendance::{input, model, policy::AttendanceView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Params, query_object},
    state::AppState,
    timetable::TimetablePerson,
};

/// One register that can be taken: a section of a class, or a class that has no sections.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceOverviewRow {
    /// `classId:sectionId`, or `classId:none`.
    pub key: String,
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, if the register is a section's.
    pub section_id: Option<String>,
    /// Its name.
    pub section_name: Option<String>,
    /// The section's class teacher.
    pub class_teacher: Option<TimetablePerson>,
    /// Students in the group.
    pub students: i64,
    /// How many of the students have a mark for the day.
    pub marked: i64,
    /// Marked present.
    pub present: i64,
    /// Marked late.
    pub late: i64,
    /// Marked absent.
    pub absent: i64,
    /// Marked on leave.
    pub leave: i64,
}

/// Every register for a day and how far along each is.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceOverview {
    /// The day.
    pub date: String,
    /// Today where the institution is.
    pub today: String,
    /// Whether the institution is open that day.
    pub working_day: bool,
    /// The registers.
    pub rows: Vec<AttendanceOverviewRow>,
}

#[derive(FromRow)]
struct StructureRow {
    class_id: String,
    class_name: String,
    position: i32,
    section_id: Option<String>,
    section_name: Option<String>,
    teacher_id: Option<String>,
    teacher_name: Option<String>,
    teacher_image: Option<String>,
}

#[derive(FromRow)]
struct Tally {
    class_id: String,
    section_id: Option<String>,
    present: i64,
    late: i64,
    absent: i64,
    leave: i64,
    students: i64,
}

struct Section {
    id: String,
    name: String,
    teacher: Option<TimetablePerson>,
}

struct ClassEntry {
    id: String,
    name: String,
    position: i32,
    sections: Vec<Section>,
}

fn row_for(
    tallies: &HashMap<(String, Option<String>), &Tally>,
    class: &ClassEntry,
    section: Option<&Section>,
) -> AttendanceOverviewRow {
    let found = tallies.get(&(class.id.clone(), section.map(|s| s.id.clone())));
    let count = |f: fn(&Tally) -> i64| found.map_or(0, |t| f(t));
    let (present, late, absent, leave) = (
        count(|t| t.present),
        count(|t| t.late),
        count(|t| t.absent),
        count(|t| t.leave),
    );
    AttendanceOverviewRow {
        key: format!("{}:{}", class.id, section.map_or("none", |s| s.id.as_str())),
        class_id: class.id.clone(),
        class_name: class.name.clone(),
        section_id: section.map(|s| s.id.clone()),
        section_name: section.map(|s| s.name.clone()),
        class_teacher: section.and_then(|s| s.teacher.clone()),
        students: count(|t| t.students),
        marked: present + late + absent + leave,
        present,
        late,
        absent,
        leave,
    }
}

/// The registers in the order the class list is kept in, each class with its sections in name
/// order. A class without sections is one register; students of a sectioned class who were never
/// given a section make another, shown only when there are any.
fn rows(structure: Vec<StructureRow>, tallies: &[Tally]) -> Vec<AttendanceOverviewRow> {
    let by_group: HashMap<(String, Option<String>), &Tally> = tallies
        .iter()
        .map(|t| ((t.class_id.clone(), t.section_id.clone()), t))
        .collect();
    let mut classes: Vec<ClassEntry> = Vec::new();
    for row in structure {
        let at = classes
            .iter()
            .position(|c| c.id == row.class_id)
            .unwrap_or_else(|| {
                classes.push(ClassEntry {
                    id: row.class_id.clone(),
                    name: row.class_name.clone(),
                    position: row.position,
                    sections: Vec::new(),
                });
                classes.len() - 1
            });
        let entry = classes.get_mut(at);
        if let (Some(entry), Some(id)) = (entry, row.section_id) {
            entry.sections.push(Section {
                id,
                name: row.section_name.unwrap_or_default(),
                teacher: row.teacher_id.map(|id| TimetablePerson {
                    id,
                    name: row.teacher_name.unwrap_or_default(),
                    image: row.teacher_image,
                }),
            });
        }
    }
    classes.sort_by(|a, b| {
        a.position
            .cmp(&b.position)
            .then_with(|| compare_names(&a.name, &b.name))
    });
    let mut out = Vec::new();
    for class in &mut classes {
        class
            .sections
            .sort_by(|a, b| compare_names(&a.name, &b.name));
        for section in &class.sections {
            out.push(row_for(&by_group, class, Some(section)));
        }
        let unplaced = by_group
            .get(&(class.id.clone(), None))
            .map_or(0, |t| t.students);
        if class.sections.is_empty() || unplaced > 0 {
            out.push(row_for(&by_group, class, None));
        }
    }
    out
}

/// Every register for a day and how far along each is.
#[utoipa::path(
    get,
    path = "/v1/attendance/overview",
    tag = "attendance",
    params(("date" = Option<String>, Query, description = "YYYY-MM-DD; today when left out")),
    responses(
        (status = 200, body = AttendanceOverview),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn overview(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    params: Params,
) -> Result<Json<AttendanceOverview>, AppError> {
    let query = input::date_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let date = model::read_date(query.text("date"), &clock.today, false)?;
    let structure: Vec<StructureRow> = sqlx::query_as(
        "select c.id as class_id, c.name as class_name, c.position, sec.id as section_id, sec.name as section_name,
                m.id as teacher_id, u.name as teacher_name, u.image as teacher_image
           from school_class c
           left join class_section sec on sec.class_id = c.id
           left join workspace_member m on m.id = sec.class_teacher_id
           left join \"user\" u on u.id = m.user_id
          where c.workspace_id = $1
          order by c.position, c.name, sec.name, c.id, sec.id",
    )
    .bind(ws)
    .fetch_all(&mut *conn)
    .await?;
    let tallies: Vec<Tally> = sqlx::query_as(
        "select s.class_id, s.section_id,
                count(*) filter (where r.status = 'present') as present,
                count(*) filter (where r.status = 'late') as late,
                count(*) filter (where r.status = 'absent') as absent,
                count(*) filter (where r.status = 'leave') as leave,
                count(*) as students
           from student s
           left join attendance_record r on r.student_id = s.id and r.date = $2::date
          where s.workspace_id = $1 and s.class_id is not null
          group by s.class_id, s.section_id",
    )
    .bind(ws)
    .bind(&date)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(AttendanceOverview {
        working_day: clock.working_day(&date),
        today: clock.today,
        date,
        rows: rows(structure, &tallies),
    }))
}
