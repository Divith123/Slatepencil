//! Notes, tasks, meetings, files and the timeline on a record.
//!
//! One set of tables serves every kind of record that carries them: a student, a member of staff
//! or an applicant, named in the address (`/v1/records/students/{id}/…`). Who may reach what is
//! attached depends on the kind: see the module that names the record. Everything is scoped to the caller's institution,
//! and a record of another institution is a 404.

mod attached;
mod fields;
pub mod input;
mod mine;
mod model;
mod target;
mod timeline;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use attached::file_body::FILE_BODY_LIMIT;
pub use attached::files::{FileEnvelope, FileList};
pub use attached::meetings::{MeetingEnvelope, MeetingList};
pub use attached::notes::{NoteEnvelope, NoteList};
pub use attached::tasks::{TaskEnvelope, TaskList};
pub use fields::{
    MEETING_STATUSES, MeetingAttendee, MeetingValues, NoteValues, TASK_STATUSES, TaskValues,
    clean_body, read_meeting, read_note, read_task,
};
pub use mine::{MyTask, MyTasks};
pub use model::{FileEntry, Meeting, Note, Task, phase_of};
pub use target::{Edit, Kind, Record, Target, View, can_change, kind_of_segment};
pub use timeline::{ActivityEntry, Summary, Timeline};

use crate::state::AppState;

/// The records routes.
pub fn routes() -> OpenApiRouter<AppState> {
    // Only a file may be as large as a file; every other body keeps the default limit.
    let files = OpenApiRouter::new()
        .routes(routes!(attached::files::list, attached::files::upload))
        .layer(DefaultBodyLimit::max(FILE_BODY_LIMIT));
    OpenApiRouter::new()
        .routes(routes!(timeline::summary))
        .routes(routes!(timeline::timeline))
        .routes(routes!(attached::notes::list, attached::notes::create))
        .routes(routes!(attached::notes::change, attached::notes::remove))
        .routes(routes!(attached::tasks::list, attached::tasks::create))
        .routes(routes!(attached::tasks::change, attached::tasks::remove))
        .routes(routes!(
            attached::meetings::list,
            attached::meetings::create
        ))
        .routes(routes!(
            attached::meetings::change,
            attached::meetings::remove
        ))
        .routes(routes!(attached::files::download))
        .routes(routes!(attached::files::remove))
        .routes(routes!(mine::mine))
        .merge(files)
}
