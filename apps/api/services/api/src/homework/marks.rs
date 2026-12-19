//! Recording what came in: the marks of one assignment, saved all together or not at all.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::homework::{
    MarkInput, MarkState, Submission, apply_mark, homework_mark_problems, state_label,
};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::{
    input,
    model::{ISO, Placement, detail, member_names, missing},
    policy::HomeworkEdit,
    scope::may_teach,
    write::{HomeworkEnvelope, lock_assignment},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    shared::workspace_now,
    state::AppState,
};

#[derive(FromRow)]
struct Existing {
    student_id: String,
    id: String,
    state: String,
    turn: i32,
    handed_on: Option<String>,
    note: String,
    feedback: String,
    returned_at: Option<String>,
    returned_by_id: Option<String>,
    returned_by_name: String,
}

impl From<&Existing> for Submission {
    fn from(row: &Existing) -> Self {
        Self {
            state: row.state.clone(),
            turn: row.turn,
            handed_on: row.handed_on.clone(),
            note: row.note.clone(),
            feedback: row.feedback.clone(),
            returned_at: row.returned_at.clone(),
            returned_by_id: row.returned_by_id.clone(),
            returned_by_name: row.returned_by_name.clone(),
        }
    }
}

async fn existing(
    conn: &mut PgConnection,
    assignment: &str,
    students: &[&str],
) -> Result<Vec<Existing>, AppError> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select student_id, id, state, turn, handed_on::text as handed_on, note, feedback,
                to_char(returned_at, {ISO}) as returned_at, returned_by_id, returned_by_name
           from homework_submission where assignment_id = $1 and student_id = any($2)"
    )))
    .bind(assignment)
    .bind(students)
    .fetch_all(conn)
    .await?)
}

/// Writes what a mark leaves on a learner's row.
async fn write(
    conn: &mut PgConnection,
    access: &Access,
    assignment: &str,
    student: &str,
    row: Option<&Existing>,
    patch: &Submission,
) -> Result<(), AppError> {
    let keep_return = row.is_some_and(|r| r.returned_at == patch.returned_at);
    sqlx::query(
        "insert into homework_submission (id, workspace_id, assignment_id, student_id, state, turn, handed_on, note,
                feedback, returned_at, returned_by_id, returned_by_name)
         values ($1, $2, $3, $4, $5, $6, $7::date, $8, $9, ($10::timestamptz at time zone 'utc'), $11, $12)
         on conflict (assignment_id, student_id) do update
            set state = excluded.state, turn = excluded.turn, handed_on = excluded.handed_on, note = excluded.note,
                feedback = excluded.feedback,
                returned_at = case when $13 then homework_submission.returned_at else excluded.returned_at end,
                returned_by_id = excluded.returned_by_id, returned_by_name = excluded.returned_by_name,
                updated_at = now() at time zone 'utc'",
    )
    .bind(row.map_or_else(|| Uuid::new_v4().to_string(), |r| r.id.clone()))
    .bind(&access.workspace_id)
    .bind(assignment)
    .bind(student)
    .bind(&patch.state)
    .bind(patch.turn)
    .bind(&patch.handed_on)
    .bind(&patch.note)
    .bind(&patch.feedback)
    .bind(&patch.returned_at)
    .bind(&patch.returned_by_id)
    .bind(&patch.returned_by_name)
    .bind(keep_return)
    .execute(conn)
    .await?;
    Ok(())
}

async fn timeline(
    conn: &mut PgConnection,
    access: &Access,
    student: &str,
    title: &str,
    from: &str,
    to: &str,
) -> Result<(), AppError> {
    let title = escape_braces(title);
    let summary = if to == "assigned" {
        format!("took {title} back")
    } else {
        format!("recorded {title} as {}", state_label(to))
    };
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "student",
            target_id: student,
            kind: &format!("homework.{to}"),
            summary,
            details: json!({"from": from, "to": to}),
        },
    )
    .await?;
    Ok(())
}

/// Save the marks of one assignment. Every learner named must belong to it; a learner left out
/// keeps whatever they had. All of it is saved or none of it is, and each learner's timeline is
/// written in the same transaction, so the two always agree.
#[utoipa::path(
    post,
    path = "/v1/homework/{id}/marks",
    tag = "homework",
    params(("id" = String, Path, description = "The assignment")),
    request_body(content = Value, description = "marks [{studentId, state, handedOn?, note?, feedback?}]"),
    responses(
        (status = 201, body = HomeworkEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Returned work cannot be excused", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn marks(
    State(state): State<AppState>,
    access: Permitted<HomeworkEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<HomeworkEnvelope>), AppError> {
    record_id(&id)?;
    let kept = input::marks(&body)?;
    let sent = input::mark_inputs(&kept);
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    lock_assignment(conn, &access, &id).await?;
    let (class_id, section_id, subject, title): (String, Option<String>, String, String) =
        sqlx::query_as(
            "select class_id, section_id, subject_id, title from homework_assignment where id = $1 and workspace_id = $2",
        )
        .bind(&id)
        .bind(ws)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(missing)?;
    let placement = Placement {
        class: class_id,
        subject,
        section: section_id,
    };
    if !may_teach(conn, &access, &placement).await? {
        return Err(ApiError::Forbidden(
            "Only someone who teaches this {subject} to that {group}, by the timetable, or who oversees homework can record it."
                .to_owned(),
        )
        .into());
    }
    let today = workspace_now::today(conn, ws).await?;
    let names = member_names(conn, ws, &id, &placement).await?;
    let students: Vec<&str> = sent.iter().map(|(student, _)| student.as_str()).collect();
    let before = existing(conn, &id, &students).await?;
    let at: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select to_char(now() at time zone 'utc', {ISO})"
    )))
    .fetch_one(&mut *conn)
    .await?;
    for (student, mark) in &sent {
        apply(
            conn,
            &access,
            (&id, &title, &today, &at),
            (student, mark),
            (
                names.get(student),
                before.iter().find(|r| &r.student_id == student),
            ),
        )
        .await?;
    }
    let homework = detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(HomeworkEnvelope { homework })))
}

/// Judges one mark against the row it lands on, writes it and its timeline entry.
async fn apply(
    conn: &mut PgConnection,
    access: &Access,
    assignment: (&str, &str, &str, &str),
    sent: (&str, &MarkInput),
    known: (Option<&String>, Option<&Existing>),
) -> Result<(), AppError> {
    let (id, title, today, at) = assignment;
    let (student, mark) = sent;
    let name = known
        .0
        .ok_or_else(|| ApiError::invalid("One of those {person.many} is not in this register."))?;
    let row = known.1;
    let current = row.map_or_else(Submission::untouched, Submission::from);
    let from = current.state.clone();
    if from == "returned" && mark.state == "excused" {
        return Err(ApiError::conflict(
            "returned-work",
            "Work that has been returned cannot be excused — take the return back first.",
        )
        .into());
    }
    let state = MarkState {
        handed_on: current.handed_on.clone(),
        note: current.note.clone(),
        feedback: current.feedback.clone(),
    };
    if let Some(first) = homework_mark_problems(&from, mark, &state, today).first() {
        return Err(ApiError::invalid(format!("{name}: {first}")).into());
    }
    let patch = apply_mark(
        &from,
        &current,
        mark,
        (&access.member_id, &access.user.name, at),
    );
    write(conn, access, id, student, row, &patch).await?;
    if from != patch.state {
        timeline(conn, access, student, title, &from, &patch.state).await?;
    }
    Ok(())
}
