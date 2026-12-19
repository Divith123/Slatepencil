//! The trail a published result leaves behind. A mark is never changed without saying what it was:
//! every save that alters a mark writes one entry listing each cell's old and new value, in the same
//! transaction, and once the exam has been published at least once the entry is a correction.
//!
//! Published results are never edited in place. Correcting them means taking them back to a draft,
//! changing the marks and publishing again, and each publication is a numbered version that keeps
//! the results the families saw, so a correction can always be set beside what it replaced.

use domain_academic::exams::{MarkFact, ResultsSheet};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::exams::model::ExamRow;
use crate::{
    extract::access::Access,
    shared::activity::{self, Entry, esc},
};

/// What `target_type` the trail's entries are filed under.
const TARGET: &str = "exam";

/// One cell whose entry changed.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::exams) struct CellChange {
    pub(in crate::exams) paper_id: String,
    pub(in crate::exams) student_id: String,
    pub(in crate::exams) before: Option<MarkFact>,
    pub(in crate::exams) after: Option<MarkFact>,
}

fn fact(cell: Option<&MarkFact>) -> Value {
    cell.map_or(
        Value::Null,
        |c| json!({"marks": c.marks, "absent": c.absent}),
    )
}

/// How many times the results of the exam have been published.
async fn publications(
    conn: &mut PgConnection,
    access: &Access,
    exam: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from record_activity
          where workspace_id = $1 and target_type = $2 and target_id = $3 and kind = 'exam.published'",
    )
    .bind(&access.workspace_id)
    .bind(TARGET)
    .bind(exam)
    .fetch_one(conn)
    .await
}

/// Writes down that marks changed. Nothing is written for a save that changed nothing.
pub(in crate::exams) async fn marks_changed(
    conn: &mut PgConnection,
    access: &Access,
    exam: &ExamRow,
    changes: &[CellChange],
) -> Result<(), sqlx::Error> {
    if changes.is_empty() {
        return Ok(());
    }
    let published = publications(conn, access, &exam.id).await?;
    let corrected = published > 0;
    let count = changes.len();
    let plural = if count == 1 { "mark" } else { "marks" };
    let summary = if corrected {
        format!(
            "corrected {count} {plural} of the {{exam}} {} after its results were published",
            esc(&exam.name)
        )
    } else {
        format!(
            "changed {count} {plural} of the {{exam}} {}",
            esc(&exam.name)
        )
    };
    let cells: Vec<Value> = changes
        .iter()
        .map(|c| {
            json!({
                "paperId": c.paper_id,
                "studentId": c.student_id,
                "before": fact(c.before.as_ref()),
                "after": fact(c.after.as_ref()),
            })
        })
        .collect();
    activity::log(
        conn,
        access,
        &Entry {
            target_type: TARGET,
            target_id: &exam.id,
            kind: if corrected {
                "exam.marks_corrected"
            } else {
                "exam.marks_changed"
            },
            summary,
            details: json!({
                "examId": exam.id,
                "afterPublication": corrected,
                "publications": published,
                "correctsVersion": corrected.then_some(published),
                "changes": cells,
            }),
        },
    )
    .await
}

/// Writes down that results were published or taken back. A publication is the next version of the
/// exam's results and keeps them (`results` is what the families were shown).
pub(in crate::exams) async fn publication(
    conn: &mut PgConnection,
    access: &Access,
    exam: &ExamRow,
    published: Option<&ResultsSheet>,
) -> Result<(), sqlx::Error> {
    let (kind, verb) = if published.is_some() {
        ("exam.published", "published")
    } else {
        ("exam.unpublished", "took back")
    };
    let mut details = json!({"examId": exam.id, "classId": exam.class_id, "yearId": exam.year_id});
    if let (Some(sheet), Some(object)) = (published, details.as_object_mut()) {
        let version = publications(conn, access, &exam.id).await? + 1;
        let rows: Vec<&_> = sheet.results.iter().map(|row| &row.result).collect();
        object.insert("version".to_owned(), json!(version));
        object.insert("summary".to_owned(), json!(sheet.summary));
        object.insert("results".to_owned(), json!(rows));
    }
    activity::log(
        conn,
        access,
        &Entry {
            target_type: TARGET,
            target_id: &exam.id,
            kind,
            summary: format!("{verb} the results of the {{exam}} {}", esc(&exam.name)),
            details,
        },
    )
    .await
}

/// Deletes exams of this institution with their marks, and writes down each one that went. Returns
/// how many were deleted.
pub(in crate::exams) async fn delete_exams(
    conn: &mut PgConnection,
    access: &Access,
    ids: &[String],
) -> Result<usize, sqlx::Error> {
    let gone: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "delete from exam where workspace_id = $1 and id = any($2)
         returning id, name, class_id, academic_year_id, status",
    )
    .bind(&access.workspace_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    for (id, name, class_id, year_id, status) in &gone {
        activity::log(
            conn,
            access,
            &Entry {
                target_type: TARGET,
                target_id: id,
                kind: "exam.deleted",
                summary: format!("deleted the {{exam}} {}", esc(name)),
                details: json!({"examId": id, "classId": class_id, "yearId": year_id, "status": status}),
            },
        )
        .await?;
    }
    Ok(gone.len())
}
