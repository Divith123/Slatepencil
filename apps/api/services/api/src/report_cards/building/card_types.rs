//! What a report card is made of, as it is sent.

use domain_academic::exams::{ChildExamResult, Overall};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::questions::PaperLetterhead;
use crate::report_cards::model::{ReportCardRemarks, ReportCardTerm};

/// A card as the school sees it.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportCard {
    /// The letterhead.
    pub institution: PaperLetterhead,
    /// The year.
    pub year: CardYear,
    /// The term, or null for the whole year.
    pub term: Option<ReportCardTerm>,
    /// The student.
    pub student: CardStudent,
    /// Finished and published exams, earliest first.
    pub exams: Vec<ChildExamResult>,
    /// All the exams together, when there are at least two.
    pub overall: Option<Overall>,
    /// The days marked between `from` and `to`.
    pub attendance: ReportCardAttendance,
    /// The remarks.
    pub remarks: ReportCardRemarks,
    /// What became of the student at the end of the year, once it has ended.
    pub outcome: Option<CardOutcome>,
    /// Shared with the families.
    pub released: bool,
}

/// A year on a card.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardYear {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// First day.
    pub start_date: String,
    /// Last day.
    pub end_date: String,
}

/// The student a card is for.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardStudent {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their admission number.
    pub admission_number: Option<String>,
    /// Their birthday.
    pub date_of_birth: Option<String>,
    /// The group they were in that year, which is where their card is kept.
    pub class_id: Option<String>,
    /// Its name.
    pub class_name: String,
    /// Their section's name.
    pub section_name: String,
    /// Their first guardian.
    pub guardian_name: Option<String>,
}

/// Days marked.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReportCardAttendance {
    /// First day counted.
    pub from: String,
    /// Last day counted.
    pub to: String,
    /// The share present, or null while nothing is marked.
    pub percent: Option<i64>,
    /// Days marked.
    pub marked: i64,
    /// Days present.
    pub present: i64,
    /// Days late.
    pub late: i64,
    /// Days absent.
    pub absent: i64,
    /// Days on leave.
    pub leave: i64,
}

/// What became of a student at the end of a year.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CardOutcome {
    /// `promoted`, `retained`, `graduated`, …
    #[sqlx(rename = "outcome")]
    pub kind: String,
    /// Where they went.
    pub moved_to: String,
}
