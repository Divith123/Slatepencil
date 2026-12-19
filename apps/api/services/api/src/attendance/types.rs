//! What attendance returns: a register, its students and the history of its marks.

use serde::Serialize;
use utoipa::ToSchema;

/// One student in a register and how they were marked.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceStudent {
    /// The student.
    pub id: String,
    /// Given names.
    pub first_name: String,
    /// Family name.
    pub last_name: String,
    /// Admission number, if any.
    pub admission_number: Option<String>,
    /// `present`, `absent`, `late` or `leave`; none when unmarked.
    pub status: Option<String>,
    /// The note on the mark.
    pub note: String,
}

/// One recorded change to a mark: what it was, what it became, who changed it and why.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceChange {
    /// The day of the mark.
    pub date: String,
    /// The student.
    pub student_id: String,
    /// Their name.
    pub student_name: String,
    /// What the mark was.
    pub prior_status: Option<String>,
    /// Its note.
    pub prior_note: String,
    /// What it became.
    pub new_status: Option<String>,
    /// Its note.
    pub new_note: String,
    /// Why it was changed.
    pub reason: String,
    /// Who changed it.
    pub actor_name: String,
    /// When (UTC, ISO 8601).
    pub at: String,
}

/// Who did something to a register, and when.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AttendanceStamp {
    /// Their name.
    pub name: String,
    /// When (UTC, ISO 8601).
    pub at: String,
}

/// What every register carries: its students and its history.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceSheet {
    /// The students, in roll-call order, with their marks.
    pub students: Vec<AttendanceStudent>,
    /// Who first took the register, and when, once someone has.
    pub posted_by: Option<AttendanceStamp>,
    /// Who last changed a mark after the register was first taken, and when.
    pub corrected_by: Option<AttendanceStamp>,
    /// How many marks have been changed since the register was first taken.
    pub corrections: i32,
    /// Bumped by every save that changed something; a save naming an older one is turned away.
    pub revision: i32,
    /// The recorded changes, newest first, capped at fifty.
    pub changes: Vec<AttendanceChange>,
}

/// One group's register for one day.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceRegister {
    /// The day.
    pub date: String,
    /// Today where the institution is.
    pub today: String,
    /// Whether the institution is open that day.
    pub working_day: bool,
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, if it has any.
    pub section_id: Option<String>,
    /// Its name.
    pub section_name: Option<String>,
    /// The students and the history of the register.
    #[serde(flatten)]
    pub sheet: AttendanceSheet,
}

/// One lesson's register for one day.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LessonRegister {
    /// The day.
    pub date: String,
    /// Today where the institution is.
    pub today: String,
    /// Whether the institution is open that day.
    pub working_day: bool,
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, if it has any.
    pub section_id: Option<String>,
    /// Its name.
    pub section_name: Option<String>,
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
    /// The students and the history of the register.
    #[serde(flatten)]
    pub sheet: AttendanceSheet,
}
