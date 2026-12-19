//! Putting a card together from what was read: the place, the exams, the remarks, the attendance and
//! what became of the student, and the reads those need.

use std::collections::HashMap;

use domain_academic::{
    attendance::{Counts, attendance_percent},
    exams::{ChildExamResult, overall_of},
};
use sqlx::{FromRow, PgConnection};

use crate::questions::PaperLetterhead;
use crate::report_cards::building::card_types::{
    CardOutcome, CardStudent, CardYear, ReportCard, ReportCardAttendance,
};
use crate::report_cards::model::{self, ReportCardRemarks, ReportCardTerm, ReportCardYear};

/// The student a card is built for, and where they were that year.
pub(in crate::report_cards) struct Place {
    pub(in crate::report_cards) class_id: Option<String>,
    pub(in crate::report_cards) class_name: String,
    pub(in crate::report_cards) section_name: String,
}

/// Everything a card is made of, read.
pub(in crate::report_cards) struct Parts {
    pub(in crate::report_cards) institution: PaperLetterhead,
    pub(in crate::report_cards) year: ReportCardYear,
    pub(in crate::report_cards) term: Option<ReportCardTerm>,
    pub(in crate::report_cards) who: model::Rostered,
    pub(in crate::report_cards) place: Place,
    pub(in crate::report_cards) guardian: Option<String>,
    /// Latest first, as the exams come.
    pub(in crate::report_cards) entries: Vec<ChildExamResult>,
    pub(in crate::report_cards) remark: Option<ReportCardRemarks>,
    pub(in crate::report_cards) kept: Option<CardOutcome>,
    pub(in crate::report_cards) counts: Option<Counts>,
    pub(in crate::report_cards) range: (String, String),
    pub(in crate::report_cards) released: bool,
}

pub(in crate::report_cards) fn build(parts: Parts) -> ReportCard {
    let chronological: Vec<ChildExamResult> = parts.entries.into_iter().rev().collect();
    let counts = parts.counts.unwrap_or(Counts {
        present: 0,
        late: 0,
        absent: 0,
        leave: 0,
    });
    ReportCard {
        institution: parts.institution,
        year: CardYear {
            id: parts.year.id,
            name: parts.year.name,
            start_date: parts.year.start_date,
            end_date: parts.year.end_date,
        },
        term: parts.term,
        student: CardStudent {
            id: parts.who.id,
            name: parts.who.name,
            admission_number: parts.who.admission_number,
            date_of_birth: parts.who.date_of_birth,
            class_id: parts.place.class_id,
            class_name: parts.place.class_name,
            section_name: parts.place.section_name,
            guardian_name: parts.guardian,
        },
        overall: overall_of(&chronological),
        exams: chronological,
        attendance: ReportCardAttendance {
            from: parts.range.0,
            to: parts.range.1,
            percent: attendance_percent(&counts),
            marked: counts.marked(),
            present: counts.present,
            late: counts.late,
            absent: counts.absent,
            leave: counts.leave,
        },
        remarks: parts.remark.unwrap_or_default(),
        outcome: parts.kept,
        released: parts.released,
    }
}

#[derive(FromRow)]
struct CountRow {
    student_id: String,
    present: i32,
    late: i32,
    absent: i32,
    leave: i32,
}

/// How many days each of several students was marked present, late, absent or on leave between two
/// dates, in one pass. A student nobody has marked is not in the answer.
pub(in crate::report_cards) async fn counts_of(
    conn: &mut PgConnection,
    workspace_id: &str,
    ids: &[String],
    range: &(String, String),
) -> Result<HashMap<String, Counts>, sqlx::Error> {
    if ids.is_empty() || range.0 > range.1 {
        return Ok(HashMap::new());
    }
    let rows: Vec<CountRow> = sqlx::query_as(
        "select student_id,
                (count(*) filter (where status = 'present'))::int as present,
                (count(*) filter (where status = 'late'))::int as late,
                (count(*) filter (where status = 'absent'))::int as absent,
                (count(*) filter (where status = 'leave'))::int as leave
           from attendance_record
          where workspace_id = $1 and student_id = any($2) and date >= $3::date and date <= $4::date
          group by student_id",
    )
    .bind(workspace_id)
    .bind(ids)
    .bind(&range.0)
    .bind(&range.1)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            (
                r.student_id,
                Counts {
                    present: i64::from(r.present),
                    late: i64::from(r.late),
                    absent: i64::from(r.absent),
                    leave: i64::from(r.leave),
                },
            )
        })
        .collect())
}

#[derive(FromRow)]
pub(in crate::report_cards) struct KeptRow {
    pub(in crate::report_cards) student_id: String,
    pub(in crate::report_cards) class_id: Option<String>,
    pub(in crate::report_cards) class_name: String,
    pub(in crate::report_cards) section_name: String,
    pub(in crate::report_cards) outcome: String,
    pub(in crate::report_cards) moved_to: String,
}

impl KeptRow {
    pub(in crate::report_cards) fn outcome(&self) -> CardOutcome {
        CardOutcome {
            kind: self.outcome.clone(),
            moved_to: self.moved_to.clone(),
        }
    }
}

pub(in crate::report_cards) async fn kept_for(
    conn: &mut PgConnection,
    year_id: &str,
    ids: &[String],
) -> Result<Vec<KeptRow>, sqlx::Error> {
    sqlx::query_as(
        "select student_id, class_id, class_name, section_name, outcome, moved_to
           from student_year where academic_year_id = $1 and student_id = any($2)",
    )
    .bind(year_id)
    .bind(ids)
    .fetch_all(conn)
    .await
}

/// The first guardian of each student: the primary one, else the one added first.
pub(in crate::report_cards) async fn guardians_of(
    conn: &mut PgConnection,
    ids: &[String],
) -> Result<HashMap<String, String>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select student_id, name from guardian where student_id = any($1)
          order by is_primary desc, created_at asc, id",
    )
    .bind(ids)
    .fetch_all(conn)
    .await?;
    let mut lead = HashMap::new();
    for (student, name) in rows {
        lead.entry(student).or_insert(name);
    }
    Ok(lead)
}
