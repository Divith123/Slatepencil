//! What the records routes return, and the reads they share.

use serde::Serialize;
use serde_json::Value;
use sqlx::{FromRow, PgConnection, types::Json};
use utoipa::ToSchema;

use super::{
    fields::MeetingAttendee,
    target::{Target, can_change},
};
use crate::extract::access::Access;

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A note on a record.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    /// The note.
    pub id: String,
    /// Its title; may be empty.
    pub title: String,
    /// Its text; may be empty.
    pub body: String,
    /// Who wrote it.
    pub created_by_name: String,
    /// When.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
    /// Whether the person asking may edit or remove it.
    pub can_manage: bool,
}

/// A task on a record.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    /// The task.
    pub id: String,
    /// What to do.
    pub title: String,
    /// More about it.
    pub body: String,
    /// `todo`, `in-progress` or `done`.
    pub status: String,
    /// The day it is due, `YYYY-MM-DD`.
    pub due_on: Option<String>,
    /// Open and past its due day, on the institution's calendar.
    pub overdue: bool,
    /// The member it is given to.
    pub assignee_id: Option<String>,
    /// Their name, copied when it was given.
    pub assignee_name: String,
    /// When it was ticked off.
    pub completed_at: Option<String>,
    /// Who added it.
    pub created_by_name: String,
    /// When.
    pub created_at: String,
    /// Whether the person asking may rewrite or remove it.
    pub can_manage: bool,
}

/// A meeting about a record.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Meeting {
    /// The meeting.
    pub id: String,
    /// What it is.
    pub title: String,
    /// The day, `YYYY-MM-DD`.
    pub held_on: String,
    /// When it starts, `HH:MM`.
    pub start_time: String,
    /// When it ends, `HH:MM`.
    pub end_time: String,
    /// Where.
    pub location: String,
    /// `scheduled`, `completed` or `cancelled`.
    pub status: String,
    /// `upcoming` while still to come on the institution's clock; a meeting that is not scheduled is always `past`.
    pub phase: &'static str,
    /// Agenda before, minutes after.
    pub notes: String,
    /// Who is invited.
    pub attendees: Vec<MeetingAttendee>,
    /// Who added it.
    pub created_by_name: String,
    /// Whether the person asking may change or remove it.
    pub can_manage: bool,
}

/// A file attached to a record.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    /// The file.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it is served as.
    pub content_type: String,
    /// Its size in bytes.
    pub size: i32,
    /// Who attached it.
    pub created_by_name: String,
    /// When.
    pub created_at: String,
    /// Whether the person asking may remove it.
    pub can_manage: bool,
}

#[derive(FromRow)]
pub(super) struct NoteRow {
    pub id: String,
    pub title: String,
    pub body: String,
    pub created_by_id: Option<String>,
    pub created_by_name: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NoteRow {
    pub(super) fn present(self, access: &Access, target: &Target) -> Note {
        Note {
            can_manage: can_change(access, self.created_by_id.as_deref(), target.kind),
            id: self.id,
            title: self.title,
            body: self.body,
            created_by_name: self.created_by_name,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(FromRow)]
pub(super) struct TaskRow {
    pub id: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub due_on: Option<String>,
    pub assignee_id: Option<String>,
    pub assignee_name: String,
    pub completed_at: Option<String>,
    pub created_by_id: Option<String>,
    pub created_by_name: String,
    pub created_at: String,
}

/// Open and past its due day, on the institution's calendar.
pub(super) fn overdue(status: &str, due_on: Option<&str>, today: &str) -> bool {
    status != "done" && due_on.is_some_and(|due| due < today)
}

impl TaskRow {
    pub(super) fn present(self, access: &Access, target: &Target, today: &str) -> Task {
        Task {
            overdue: overdue(&self.status, self.due_on.as_deref(), today),
            can_manage: can_change(access, self.created_by_id.as_deref(), target.kind),
            id: self.id,
            title: self.title,
            body: self.body,
            status: self.status,
            due_on: self.due_on,
            assignee_id: self.assignee_id,
            assignee_name: self.assignee_name,
            completed_at: self.completed_at,
            created_by_name: self.created_by_name,
            created_at: self.created_at,
        }
    }
}

#[derive(FromRow)]
pub(super) struct MeetingRow {
    pub id: String,
    pub title: String,
    pub held_on: String,
    pub start_time: String,
    pub end_time: String,
    pub location: String,
    pub status: String,
    pub notes: String,
    pub attendees: Json<Value>,
    pub created_by_id: Option<String>,
    pub created_by_name: String,
}

/// Whether a meeting that ends at `end_time` on `held_on` is still to come, at the moment `now` of
/// the institution's clock. A meeting that is not scheduled is always past.
#[must_use]
pub fn phase_of(
    held_on: &str,
    end_time: &str,
    status: &str,
    today: &str,
    time: &str,
) -> &'static str {
    if status != "scheduled" {
        return "past";
    }
    if held_on != today {
        return if held_on > today { "upcoming" } else { "past" };
    }
    if end_time > time { "upcoming" } else { "past" }
}

impl MeetingRow {
    pub(super) fn present(
        self,
        access: &Access,
        target: &Target,
        today: &str,
        time: &str,
    ) -> Meeting {
        let attendees = self.attendees.0.as_array().map_or_default(|list| {
            list.iter()
                .map(|item| MeetingAttendee {
                    name: item["name"].as_str().unwrap_or_default().to_owned(),
                    role: item["role"].as_str().unwrap_or_default().to_owned(),
                })
                .collect()
        });
        Meeting {
            phase: phase_of(&self.held_on, &self.end_time, &self.status, today, time),
            can_manage: can_change(access, self.created_by_id.as_deref(), target.kind),
            id: self.id,
            title: self.title,
            held_on: self.held_on,
            start_time: self.start_time,
            end_time: self.end_time,
            location: self.location,
            status: self.status,
            notes: self.notes,
            attendees,
            created_by_name: self.created_by_name,
        }
    }
}

/// The day and the time of day at the institution, read from one moment so the two never
/// disagree across midnight.
///
/// # Errors
///
/// The database error.
pub(super) async fn now_at(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<(String, String), sqlx::Error> {
    sqlx::query_as(
        "with zone as (
             select case when exists (select 1 from pg_timezone_names where name = w.timezone)
                         then w.timezone else 'UTC' end as name
               from workspace w where w.id = $1
         )
         select to_char(now() at time zone zone.name, 'YYYY-MM-DD'),
                to_char(now() at time zone zone.name, 'HH24:MI')
           from zone",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await
}

/// The columns of a note, a task, a meeting: `{ISO}` timestamps.
pub(super) fn note_columns() -> String {
    format!(
        "id, title, body, created_by_id, created_by_name,
         to_char(created_at, {ISO}) as created_at, to_char(updated_at, {ISO}) as updated_at"
    )
}

/// See [`note_columns`].
pub(super) fn task_columns() -> String {
    format!(
        "id, title, body, status, due_on::text as due_on, assignee_id, assignee_name,
         to_char(completed_at, {ISO}) as completed_at, created_by_id, created_by_name,
         to_char(created_at, {ISO}) as created_at"
    )
}

/// See [`note_columns`].
pub(super) const MEETING_COLUMNS: &str =
    "id, title, held_on::text as held_on, start_time, end_time, location,
         status, notes, attendees, created_by_id, created_by_name";
