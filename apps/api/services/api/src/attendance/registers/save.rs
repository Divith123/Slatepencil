//! Saving the marks of one register, a day's or a lesson's, by one set of rules.
//!
//! Every student named must belong to the register; a student left out keeps whatever they had, and
//! a mark of `null` takes a mark back. All of it is saved or none of it is. The first save takes the
//! register; later saves that change a mark are corrections, counted on the register, written to
//! each student's timeline and recorded with what the mark was, what it became, who changed it and
//! why.
//!
//! A save carries the revision the caller read and the id of its batch. A save naming an older
//! revision is turned away; a batch delivered twice is answered, never applied twice. The batch is
//! remembered on the register and, when its id is a well-formed key, in `idempotency_key`, so a
//! resend is recognised even after other saves have come between.

use std::collections::HashMap;

use api_contract::ApiError;
use domain_academic::attendance::{Mark, MarkChange, Prior, SaveOptions, diff_marks};
use domain_core::idempotency::IdempotencyKey;
use sqlx::PgConnection;

use crate::attendance::{
    model::{Lesson, Scope},
    registers::trail,
    registers::writes::{correct, remember_last_batch, take, write_marks},
};
use crate::{error::AppError, extract::access::Access};

/// What a save came to.
#[derive(Debug)]
pub(in crate::attendance) enum Saved {
    /// The marks were applied (or were already what the register held).
    Done {
        /// This was a resend of a batch that had already been applied.
        replay: bool,
    },
    /// The caller read an older register: nothing was written.
    Stale,
}

/// One save.
pub(in crate::attendance) struct Save<'a> {
    pub(in crate::attendance) access: &'a Access,
    pub(in crate::attendance) scope: Scope<'a>,
    pub(in crate::attendance) date: &'a str,
    pub(in crate::attendance) entries: &'a [(String, Mark)],
    pub(in crate::attendance) options: &'a SaveOptions,
}

pub(in crate::attendance) struct Header {
    pub(in crate::attendance) id: String,
    pub(in crate::attendance) revision: i32,
    pub(in crate::attendance) last_batch_id: Option<String>,
}

/// Refuses a save that names a student who is not in the register.
pub(in crate::attendance) async fn check_members(
    conn: &mut PgConnection,
    workspace: &str,
    scope: Scope<'_>,
    entries: &[(String, Mark)],
) -> Result<(), AppError> {
    let ids: Vec<&str> = entries.iter().map(|(id, _)| id.as_str()).collect();
    let found: i64 = sqlx::query_scalar(
        "select count(*) from student
          where workspace_id = $1 and class_id = $2 and section_id is not distinct from $3 and id = any($4)",
    )
    .bind(workspace)
    .bind(scope.class_id())
    .bind(scope.section_id())
    .bind(&ids)
    .fetch_one(conn)
    .await?;
    if usize::try_from(found).ok() == Some(ids.len()) {
        Ok(())
    } else {
        Err(ApiError::invalid("One of those {person.many} is not in this register.").into())
    }
}

/// One save at a time per register: the lock waits for an earlier save of the same register, so
/// two teachers pressing save together cannot both claim the first take.
async fn lock(conn: &mut PgConnection, save: &Save<'_>) -> Result<(), AppError> {
    let workspace = &save.access.workspace_id;
    let key = match save.scope {
        Scope::Day(place) => format!(
            "{workspace}:{}:{}:{}",
            place.class_id,
            place.section_id.as_deref().unwrap_or_default(),
            save.date
        ),
        Scope::Lesson(lesson) => format!("{workspace}:entry:{}:{}", lesson.entry_id, save.date),
    };
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(key)
        .execute(conn)
        .await?;
    Ok(())
}

async fn header(conn: &mut PgConnection, save: &Save<'_>) -> Result<Option<Header>, AppError> {
    let row: Option<(String, i32, Option<String>)> = match save.scope {
        Scope::Day(place) => {
            sqlx::query_as(
                "select id, revision, last_batch_id from attendance_register
                  where workspace_id = $1 and class_id = $2 and date = $3::date and section_id is not distinct from $4",
            )
            .bind(&save.access.workspace_id)
            .bind(&place.class_id)
            .bind(save.date)
            .bind(&place.section_id)
            .fetch_optional(conn)
            .await?
        }
        Scope::Lesson(Lesson { entry_id, .. }) => {
            sqlx::query_as(
                "select id, revision, last_batch_id from attendance_period_register
                  where workspace_id = $1 and entry_id = $2 and date = $3::date",
            )
            .bind(&save.access.workspace_id)
            .bind(entry_id)
            .bind(save.date)
            .fetch_optional(conn)
            .await?
        }
    };
    Ok(row.map(|(id, revision, last_batch_id)| Header {
        id,
        revision,
        last_batch_id,
    }))
}

/// What the students already had for the day (or in the lesson), whether or not the register was
/// ever taken: an approved leave leaves its own mark, and overwriting it is a correction of a mark
/// that stood, not part of the take.
async fn prior(
    conn: &mut PgConnection,
    save: &Save<'_>,
) -> Result<HashMap<String, Prior>, AppError> {
    let ids: Vec<&str> = save.entries.iter().map(|(id, _)| id.as_str()).collect();
    let rows: Vec<(String, String, String)> = match save.scope.entry_id() {
        None => {
            sqlx::query_as(
                "select student_id, status, note from attendance_record
                  where workspace_id = $1 and date = $2::date and student_id = any($3)",
            )
            .bind(&save.access.workspace_id)
            .bind(save.date)
            .bind(&ids)
            .fetch_all(conn)
            .await?
        }
        Some(entry) => {
            sqlx::query_as(
                "select student_id, status, note from attendance_period_record
                  where workspace_id = $1 and entry_id = $2 and date = $3::date and student_id = any($4)",
            )
            .bind(&save.access.workspace_id)
            .bind(entry)
            .bind(save.date)
            .bind(&ids)
            .fetch_all(conn)
            .await?
        }
    };
    Ok(rows
        .into_iter()
        .map(|(student, status, note)| {
            (
                student,
                Prior {
                    status: Some(status),
                    note,
                },
            )
        })
        .collect())
}

/// The students whose day became an absence with this save.
fn newly_absent(changes: &[MarkChange]) -> Vec<String> {
    changes
        .iter()
        .filter(|c| c.new_status == Some("absent") && c.prior_status.as_deref() != Some("absent"))
        .map(|c| c.student_id.clone())
        .collect()
}

/// Whether the save is answered without writing: a batch seen before, or a register read before
/// someone else saved it.
fn turned_away(save: &Save<'_>, header: Option<&Header>) -> Option<Saved> {
    let head = header?;
    if save.options.batch_id.is_some() && head.last_batch_id == save.options.batch_id {
        return Some(Saved::Done { replay: true });
    }
    save.options
        .revision
        .is_some_and(|r| r != i64::from(head.revision))
        .then_some(Saved::Stale)
}

/// Saves the marks inside the caller's transaction. Call [`check_members`] first.
///
/// # Errors
///
/// 400 when a mark that stands is changed without a reason; 409 when the batch id was used for
/// different marks; the database error otherwise.
pub(in crate::attendance) async fn commit(
    conn: &mut PgConnection,
    save: &Save<'_>,
) -> Result<Saved, AppError> {
    lock(conn, save).await?;
    let workspace = &save.access.workspace_id;
    let key = save
        .options
        .batch_id
        .as_deref()
        .filter(|id| IdempotencyKey::parse(id).is_ok());
    let operation = trail::operation(save.scope, save.date);
    let hash = trail::fingerprint(save.date, save.entries, &save.options.reason);
    if let Some(key) = key
        && let Some(stored) = trail::earlier(conn, workspace, &operation, key).await?
    {
        return if stored == hash {
            Ok(Saved::Done { replay: true })
        } else {
            Err(trail::key_reused())
        };
    }
    let header = header(conn, save).await?;
    if let Some(answer) = turned_away(save, header.as_ref()) {
        return Ok(answer);
    }
    let was = prior(conn, save).await?;
    let (changes, touches_standing) = diff_marks(save.entries, &was);
    if touches_standing && save.options.reason.is_empty() {
        return Err(ApiError::invalid("Say why the mark was changed.").into());
    }
    if let (true, Some(head)) = (changes.is_empty(), &header) {
        // Nothing new: the same marks sent again. Keep the batch id so a resend of this very save
        // is answered, and leave the revision alone.
        remember_last_batch(conn, save, head).await?;
        if let Some(key) = key {
            trail::remember(conn, workspace, &operation, key, &hash, &head.id).await?;
        }
        return Ok(Saved::Done { replay: false });
    }
    write_marks(conn, save).await?;
    // The trail keeps every change once the register has been taken; on the take itself it keeps
    // only the marks that stood and were overwritten, not the take's own fills.
    let kept: Vec<_> = if header.is_some() {
        changes.clone()
    } else {
        changes
            .iter()
            .filter(|c| c.prior_status.is_some())
            .cloned()
            .collect()
    };
    let register_id = match &header {
        None => take(conn, save, kept.len()).await?,
        Some(head) => {
            correct(conn, save, head, changes.len()).await?;
            head.id.clone()
        }
    };
    let lesson = match save.scope {
        Scope::Lesson(lesson) => Some(lesson.period_name.as_str()),
        Scope::Day(_) => None,
    };
    trail::write(
        conn,
        save.access,
        save.scope,
        save.date,
        &kept,
        &save.options.reason,
        lesson,
    )
    .await?;
    if let Some(key) = key {
        trail::remember(conn, workspace, &operation, key, &hash, &register_id).await?;
    }
    if matches!(save.scope, Scope::Day(_)) {
        let absent = newly_absent(&changes);
        trail::announce_absences(conn, save.access, &register_id, save.date, &absent).await?;
    }
    Ok(Saved::Done { replay: false })
}
