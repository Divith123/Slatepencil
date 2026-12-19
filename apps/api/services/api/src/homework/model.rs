//! What homework returns, and the reads its routes share: an assignment, who it reaches and how
//! its work stands.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_academic::homework::{Progress, is_late_hand_in, is_missing_work};
use domain_core::text::collapse_spaces;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::{error::AppError, extract::access::Access, timetable::staffing::teaching::taught_by};

/// `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub(super) const ISO: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

/// A class or section by id and name.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HomeworkNamed {
    /// The id.
    pub id: String,
    /// The name.
    pub name: String,
}

/// How far one assignment's work has come.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct WorkProgress {
    /// Learners the work reaches.
    pub students: i64,
    /// Work handed in and waiting.
    pub submitted: i64,
    /// Work returned.
    pub returned: i64,
    /// Handed in after the due day.
    pub late: i64,
    /// Not handed in and past due.
    pub missing: i64,
    /// Work that is not counted for the learner.
    pub excused: i64,
}

impl From<Progress> for WorkProgress {
    fn from(p: Progress) -> Self {
        Self {
            students: p.students,
            submitted: p.submitted,
            returned: p.returned,
            late: p.late,
            missing: p.missing,
            excused: p.excused,
        }
    }
}

/// One assignment as the register lists it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Homework {
    /// The assignment.
    pub id: String,
    /// The class it is set for.
    pub class: HomeworkNamed,
    /// The section, when the work was given to one section.
    pub section: Option<HomeworkNamed>,
    /// The subject.
    pub subject: HomeworkNamed,
    /// The title.
    pub title: String,
    /// The day it is due, `YYYY-MM-DD`.
    pub due_on: String,
    /// Who set it.
    pub assigned_by_name: String,
    /// How its work stands.
    pub progress: WorkProgress,
    /// Whether the person asking teaches it, or oversees homework.
    pub mine: bool,
}

/// One learner's work as the register shows it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HomeworkSubmission {
    /// The learner.
    pub student_id: String,
    /// Their admission number.
    pub admission_number: Option<String>,
    /// Their name.
    pub name: String,
    /// For work set for the whole class: the learner's section.
    pub section_name: Option<String>,
    /// `assigned`, `submitted`, `returned` or `excused`.
    pub state: String,
    /// How many hand-in cycles the work has had.
    pub turn: i32,
    /// The day it was handed in.
    pub handed_on: Option<String>,
    /// The learner's note, or the reason for an excuse.
    pub note: String,
    /// The teacher's feedback.
    pub feedback: String,
    /// When it was returned (UTC, ISO 8601).
    pub returned_at: Option<String>,
    /// Who returned it.
    pub returned_by_name: String,
    /// Handed in after the due day.
    pub late: bool,
    /// Owed and past due.
    pub missing: bool,
}

/// What the person asking may do with an assignment.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct HomeworkCan {
    /// Record what came in.
    pub evaluate: bool,
    /// Change the wording or the day.
    pub edit: bool,
    /// Remove it.
    pub delete: bool,
}

/// One assignment with everyone it reaches.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HomeworkDetail {
    /// The assignment as the register lists it.
    #[serde(flatten)]
    pub homework: Homework,
    /// What the work asks.
    pub instructions: String,
    /// Everyone it reaches and what came in from each.
    pub rows: Vec<HomeworkSubmission>,
    /// Today where the institution is.
    pub today: String,
    /// What the person asking may do.
    pub can: HomeworkCan,
}

/// The assignment for an operation.
pub(super) struct Placement {
    pub(super) class: String,
    pub(super) subject: String,
    pub(super) section: Option<String>,
}

pub(super) fn missing() -> AppError {
    ApiError::not_found("That assignment was not found.").into()
}

#[derive(FromRow)]
struct AssignmentRow {
    id: String,
    class_id: String,
    class_name: String,
    section_id: Option<String>,
    section_name: Option<String>,
    subject_id: String,
    subject_name: String,
    title: String,
    instructions: String,
    due_on: String,
    assigned_by_name: String,
}

#[derive(FromRow)]
struct RosterRow {
    student_id: String,
    admission_number: Option<String>,
    first_name: String,
    last_name: String,
    section_name: Option<String>,
    state: Option<String>,
    turn: Option<i32>,
    handed_on: Option<String>,
    note: Option<String>,
    feedback: Option<String>,
    returned_at: Option<String>,
    returned_by_name: Option<String>,
}

/// What a person's two name parts make on a row: `Alex Rivera`.
fn person_name(first: &str, last: &str) -> String {
    collapse_spaces(&format!("{first} {last}"))
}

/// Everyone the work reaches, with what has come in from each, left joined so a learner who has
/// nothing yet still has a row. An assignment to a class reaches every learner in it; one to a
/// section reaches that section alone.
async fn roster(
    conn: &mut PgConnection,
    workspace: &str,
    assignment: &str,
    placement: &Placement,
) -> Result<Vec<RosterRow>, AppError> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.id as student_id, s.admission_number, s.first_name, s.last_name, sec.name as section_name,
                w.state, w.turn, w.handed_on::text as handed_on, w.note, w.feedback,
                to_char(w.returned_at, {ISO}) as returned_at, w.returned_by_name
           from student s
           left join homework_submission w on w.student_id = s.id and w.assignment_id = $2
           left join class_section sec on sec.id = s.section_id
          where s.workspace_id = $1 and s.class_id = $3 and ($4::text is null or s.section_id = $4)
          order by lower(s.first_name), lower(s.last_name), s.id"
    )))
    .bind(workspace)
    .bind(assignment)
    .bind(&placement.class)
    .bind(&placement.section)
    .fetch_all(conn)
    .await?)
}

/// The names of the members of the register of an assignment, by student id.
pub(super) async fn member_names(
    conn: &mut PgConnection,
    workspace: &str,
    assignment: &str,
    placement: &Placement,
) -> Result<HashMap<String, String>, AppError> {
    Ok(roster(conn, workspace, assignment, placement)
        .await?
        .into_iter()
        .map(|row| {
            let name = person_name(&row.first_name, &row.last_name);
            (row.student_id, name)
        })
        .collect())
}

/// Whether the person oversees homework for the whole institution: they may set and evaluate any
/// of it.
pub(super) fn oversees(access: &Access) -> bool {
    authz::can(&access.role, "homework.delete")
}

/// Everyone's work as the register shows it. For work set for the whole class, each learner's
/// section is shown.
fn submissions(
    rows: Vec<RosterRow>,
    due_on: &str,
    whole_class: bool,
    today: &str,
) -> Vec<HomeworkSubmission> {
    rows.into_iter()
        .map(|one| {
            let state = one.state.unwrap_or_else(|| "assigned".to_owned());
            HomeworkSubmission {
                late: is_late_hand_in(one.handed_on.as_deref(), due_on),
                missing: is_missing_work(&state, due_on, today),
                name: person_name(&one.first_name, &one.last_name),
                section_name: if whole_class { one.section_name } else { None },
                student_id: one.student_id,
                admission_number: one.admission_number,
                state,
                turn: one.turn.unwrap_or(0),
                handed_on: one.handed_on,
                note: one.note.unwrap_or_default(),
                feedback: one.feedback.unwrap_or_default(),
                returned_at: one.returned_at,
                returned_by_name: one.returned_by_name.unwrap_or_default(),
            }
        })
        .collect()
}

/// How one assignment's work stands, counted from its register.
fn progress_of(rows: &[HomeworkSubmission]) -> WorkProgress {
    let count = |keep: &dyn Fn(&HomeworkSubmission) -> bool| {
        i64::try_from(rows.iter().filter(|r| keep(r)).count()).unwrap_or(0)
    };
    WorkProgress {
        students: i64::try_from(rows.len()).unwrap_or(0),
        submitted: count(&|r| r.state == "submitted"),
        returned: count(&|r| r.state == "returned"),
        late: count(&|r| r.late),
        missing: count(&|r| r.missing),
        excused: count(&|r| r.state == "excused"),
    }
}

/// One assignment with everyone it reaches and what has come in from each.
pub(super) async fn detail(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    today: &str,
) -> Result<HomeworkDetail, AppError> {
    let ws = &access.workspace_id;
    let row: AssignmentRow = sqlx::query_as(
        "select a.id, a.class_id, c.name as class_name, a.section_id, sec.name as section_name, a.subject_id,
                s.name as subject_name, a.title, a.instructions, a.due_on::text as due_on, a.assigned_by_name
           from homework_assignment a
           join school_class c on c.id = a.class_id
           left join class_section sec on sec.id = a.section_id
           join subject s on s.id = a.subject_id
          where a.id = $1 and a.workspace_id = $2",
    )
    .bind(id)
    .bind(ws)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(missing)?;
    let placement = Placement {
        class: row.class_id.clone(),
        subject: row.subject_id.clone(),
        section: row.section_id.clone(),
    };
    let may_record = super::scope::may_teach(conn, access, &placement).await?;
    let taught = taught_by(
        conn,
        ws,
        &access.member_id,
        std::slice::from_ref(&row.class_id),
    )
    .await?;
    let rows = submissions(
        roster(conn, ws, id, &placement).await?,
        &row.due_on,
        row.section_id.is_none(),
        today,
    );
    let progress = progress_of(&rows);
    Ok(HomeworkDetail {
        homework: Homework {
            mine: oversees(access)
                || taught.contains(&format!("{}:{}", row.class_id, row.subject_id)),
            id: row.id,
            class: HomeworkNamed {
                id: row.class_id,
                name: row.class_name,
            },
            section: row.section_id.map(|id| HomeworkNamed {
                id,
                name: row.section_name.unwrap_or_default(),
            }),
            subject: HomeworkNamed {
                id: row.subject_id,
                name: row.subject_name,
            },
            title: row.title,
            due_on: row.due_on,
            assigned_by_name: row.assigned_by_name,
            progress,
        },
        instructions: row.instructions,
        rows,
        today: today.to_owned(),
        can: HomeworkCan {
            evaluate: may_record,
            edit: may_record,
            delete: authz::can(&access.role, "homework.delete"),
        },
    })
}
