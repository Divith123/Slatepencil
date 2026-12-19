//! The statements of a save: the marks, the register's header and the batch it remembers.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::attendance::{
    model::Scope,
    registers::save::{Header, Save},
};
use crate::error::AppError;
use domain_academic::attendance::split_marks;

pub(in crate::attendance) async fn write_marks(
    conn: &mut PgConnection,
    save: &Save<'_>,
) -> Result<(), AppError> {
    let split = split_marks(save.entries);
    let workspace = &save.access.workspace_id;
    if !split.cleared.is_empty() {
        match save.scope.entry_id() {
            None => {
                sqlx::query("delete from attendance_record where workspace_id = $1 and date = $2::date and student_id = any($3)")
                    .bind(workspace)
                    .bind(save.date)
                    .bind(&split.cleared)
                    .execute(&mut *conn)
                    .await?;
            }
            Some(entry) => {
                sqlx::query("delete from attendance_period_record where workspace_id = $1 and entry_id = $2 and date = $3::date and student_id = any($4)")
                    .bind(workspace)
                    .bind(entry)
                    .bind(save.date)
                    .bind(&split.cleared)
                    .execute(&mut *conn)
                    .await?;
            }
        }
    }
    if split.marks.is_empty() {
        return Ok(());
    }
    let ids: Vec<String> = split
        .marks
        .iter()
        .map(|_| Uuid::new_v4().to_string())
        .collect();
    let students: Vec<&str> = split.marks.iter().map(|m| m.0.as_str()).collect();
    let statuses: Vec<&str> = split.marks.iter().map(|m| m.1).collect();
    let notes: Vec<&str> = split.marks.iter().map(|m| m.2.as_str()).collect();
    match save.scope.entry_id() {
        None => {
            sqlx::query(
                "insert into attendance_record (id, workspace_id, student_id, date, status, note, marked_by_id, marked_by_name)
                 select t.id, $1, t.student_id, $2::date, t.status, t.note, $3, $4
                   from unnest($5::text[], $6::text[], $7::text[], $8::text[]) as t(id, student_id, status, note)
                 on conflict (student_id, date) do update
                    set status = excluded.status, note = excluded.note, marked_by_id = excluded.marked_by_id,
                        marked_by_name = excluded.marked_by_name, updated_at = now() at time zone 'utc'",
            )
            .bind(workspace)
            .bind(save.date)
            .bind(&save.access.member_id)
            .bind(&save.access.user.name)
            .bind(&ids)
            .bind(&students)
            .bind(&statuses)
            .bind(&notes)
            .execute(conn)
            .await?;
        }
        Some(entry) => {
            sqlx::query(
                "insert into attendance_period_record (id, workspace_id, student_id, date, entry_id, status, note, marked_by_id, marked_by_name)
                 select t.id, $1, t.student_id, $2::date, $3, t.status, t.note, $4, $5
                   from unnest($6::text[], $7::text[], $8::text[], $9::text[]) as t(id, student_id, status, note)
                 on conflict (student_id, entry_id, date) do update
                    set status = excluded.status, note = excluded.note, marked_by_id = excluded.marked_by_id,
                        marked_by_name = excluded.marked_by_name, updated_at = now() at time zone 'utc'",
            )
            .bind(workspace)
            .bind(save.date)
            .bind(entry)
            .bind(&save.access.member_id)
            .bind(&save.access.user.name)
            .bind(&ids)
            .bind(&students)
            .bind(&statuses)
            .bind(&notes)
            .execute(conn)
            .await?;
        }
    }
    Ok(())
}

/// Takes the register (the first save) and returns its id.
pub(in crate::attendance) async fn take(
    conn: &mut PgConnection,
    save: &Save<'_>,
    corrections: usize,
) -> Result<String, AppError> {
    let id = Uuid::new_v4().to_string();
    let corrections = i32::try_from(corrections).unwrap_or(i32::MAX);
    let workspace = &save.access.workspace_id;
    let actor = (&save.access.member_id, &save.access.user.name);
    match save.scope {
        Scope::Day(place) => {
            sqlx::query(
                "insert into attendance_register (id, workspace_id, class_id, section_id, date, posted_by_id,
                        posted_by_name, corrections, revision, last_batch_id)
                 values ($1, $2, $3, $4, $5::date, $6, $7, $8, 1, $9)",
            )
            .bind(&id)
            .bind(workspace)
            .bind(&place.class_id)
            .bind(&place.section_id)
            .bind(save.date)
            .bind(actor.0)
            .bind(actor.1)
            .bind(corrections)
            .bind(&save.options.batch_id)
            .execute(conn)
            .await?;
        }
        Scope::Lesson(lesson) => {
            sqlx::query(
                "insert into attendance_period_register (id, workspace_id, entry_id, date, posted_by_id,
                        posted_by_name, corrections, revision, last_batch_id)
                 values ($1, $2, $3, $4::date, $5, $6, $7, 1, $8)",
            )
            .bind(&id)
            .bind(workspace)
            .bind(&lesson.entry_id)
            .bind(save.date)
            .bind(actor.0)
            .bind(actor.1)
            .bind(corrections)
            .bind(&save.options.batch_id)
            .execute(conn)
            .await?;
        }
    }
    Ok(id)
}

/// Records a correction on a register that was already taken.
pub(in crate::attendance) async fn correct(
    conn: &mut PgConnection,
    save: &Save<'_>,
    header: &Header,
    changes: usize,
) -> Result<(), AppError> {
    let table = if save.scope.entry_id().is_some() {
        "attendance_period_register"
    } else {
        "attendance_register"
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {table} set corrected_by_id = $2, corrected_by_name = $3, corrected_at = now() at time zone 'utc',
                corrections = corrections + $4, revision = $5, last_batch_id = $6,
                updated_at = now() at time zone 'utc'
          where id = $1"
    )))
    .bind(&header.id)
    .bind(&save.access.member_id)
    .bind(&save.access.user.name)
    .bind(i32::try_from(changes).unwrap_or(i32::MAX))
    .bind(header.revision + 1)
    .bind(&save.options.batch_id)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::attendance) async fn remember_last_batch(
    conn: &mut PgConnection,
    save: &Save<'_>,
    header: &Header,
) -> Result<(), AppError> {
    if save.options.batch_id.is_none() {
        return Ok(());
    }
    let table = if save.scope.entry_id().is_some() {
        "attendance_period_register"
    } else {
        "attendance_register"
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {table} set last_batch_id = $2 where id = $1"
    )))
    .bind(&header.id)
    .bind(&save.options.batch_id)
    .execute(conn)
    .await?;
    Ok(())
}
