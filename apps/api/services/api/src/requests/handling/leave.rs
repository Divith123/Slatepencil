//! The attendance marks an approved leave writes, and takes back.

use domain_operations::requests::{leave_note, school_days};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::requests::model::RequestRow;

/// The school days a leave covers: working days that are not a holiday, vacation or closure.
async fn days_of(
    conn: &mut PgConnection,
    workspace: &str,
    from: &str,
    to: &str,
) -> Result<Vec<String>, sqlx::Error> {
    let (week, saturday_off): (sqlx::types::Json<Vec<String>>, String) =
        sqlx::query_as("select working_week, saturday_off from workspace where id = $1")
            .bind(workspace)
            .fetch_one(&mut *conn)
            .await?;
    let off: Vec<(String, String)> = sqlx::query_as(
        "select e.start_date::text, e.end_date::text from academic_calendar_event e
           join academic_year y on y.id = e.academic_year_id
          where y.workspace_id = $1 and e.event_type in ('holiday', 'vacation', 'closure')
            and e.start_date <= $3::date and e.end_date >= $2::date",
    )
    .bind(workspace)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    Ok(school_days(from, to, &week.0, &saturday_off, &off))
}

/// The leave a request asks for, when it is one.
fn leave_of(row: &RequestRow) -> Option<(&str, &str, &str)> {
    match (&row.student_id, &row.from_date, &row.to_date) {
        (Some(student), Some(from), Some(to)) if row.r#type == "leave" => {
            Some((student.as_str(), from.as_str(), to.as_str()))
        }
        _ => None,
    }
}

/// Marks the student as on leave for each school day of an approved leave. A day someone already
/// marked keeps its mark: the register is the record of what happened, the leave only fills in.
///
/// # Errors
///
/// The database error.
pub(in crate::requests) async fn mark_leave(
    conn: &mut PgConnection,
    workspace: &str,
    row: &RequestRow,
    marked_by: &str,
) -> Result<u64, sqlx::Error> {
    let Some((student, from, to)) = leave_of(row) else {
        return Ok(0);
    };
    let days = days_of(conn, workspace, from, to).await?;
    if days.is_empty() {
        return Ok(0);
    }
    let ids: Vec<String> = days.iter().map(|_| Uuid::new_v4().to_string()).collect();
    let written = sqlx::query(
        "insert into attendance_record (id, workspace_id, student_id, date, status, note,
            marked_by_name, created_at, updated_at)
         select i.id, $1, $2, i.day::date, 'leave', $3, $4, now() at time zone 'utc', now() at time zone 'utc'
           from unnest($5::text[], $6::text[]) as i(id, day)
         on conflict (student_id, date) do nothing",
    )
    .bind(workspace)
    .bind(student)
    .bind(leave_note(i64::from(row.number)))
    .bind(marked_by)
    .bind(&ids)
    .bind(&days)
    .execute(conn)
    .await?;
    Ok(written.rows_affected())
}

/// Takes back the marks an approved leave wrote, and only those.
///
/// # Errors
///
/// The database error.
pub(in crate::requests) async fn unmark_leave(
    conn: &mut PgConnection,
    workspace: &str,
    row: &RequestRow,
) -> Result<(), sqlx::Error> {
    let Some((student, from, to)) = leave_of(row) else {
        return Ok(());
    };
    sqlx::query(
        "delete from attendance_record
          where workspace_id = $1 and student_id = $2 and status = 'leave' and note = $3
            and date >= $4::date and date <= $5::date",
    )
    .bind(workspace)
    .bind(student)
    .bind(leave_note(i64::from(row.number)))
    .bind(from)
    .bind(to)
    .execute(conn)
    .await?;
    Ok(())
}
