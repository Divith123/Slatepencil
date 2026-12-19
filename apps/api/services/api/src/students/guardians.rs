//! The adults responsible for a student: adding, changing, removing, and who is the first contact.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    input::{self, GuardianInput},
    list::StudentEnvelope,
    model,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    shared::policies::StudentsEdit,
    state::AppState,
};

/// The most guardians one student has.
const MAX_GUARDIANS: i64 = 6;

/// A guardian of this institution's student.
async fn find(
    conn: &mut PgConnection,
    workspace_id: &str,
    guardian_id: &str,
) -> Result<(String, bool, String, String, String, String), AppError> {
    let row: Option<(String, bool, String, String, String, String)> = sqlx::query_as(
        "select g.student_id, g.is_primary, g.name, g.relation, g.phone, g.email
           from guardian g join student s on s.id = g.student_id
          where g.id = $1 and s.workspace_id = $2 for update of g",
    )
    .bind(guardian_id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found("That {guardian} was not found.").into())
}

async fn note(
    conn: &mut PgConnection,
    access: &Access,
    student: &str,
    kind: &str,
    summary: String,
) -> Result<(), sqlx::Error> {
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "student",
            target_id: student,
            kind,
            summary,
            details: serde_json::json!({}),
        },
    )
    .await
}

/// Add a guardian to a student.
#[utoipa::path(
    post,
    path = "/v1/students/{id}/guardians",
    tag = "students",
    params(("id" = String, Path, description = "The student")),
    request_body(content = Value, description = "name; relation?, phone?, email?, isPrimary?"),
    responses(
        (status = 201, body = StudentEnvelope),
        (status = 400, description = "Not understood, or the student has the most guardians", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn add(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<StudentEnvelope>), AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // Held so two adds at once cannot pass the cap together or both become the first contact.
    model::find(conn, &access.workspace_id, &id, true).await?;
    let GuardianInput {
        name,
        relation,
        phone,
        email,
        primary,
    } = input::guardian(&body, true)?;
    let existing: i64 = sqlx::query_scalar("select count(*) from guardian where student_id = $1")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    if existing >= MAX_GUARDIANS {
        return Err(ApiError::invalid(format!(
            "{{A person}} can have at most {MAX_GUARDIANS} {{guardian.many}}."
        ))
        .into());
    }
    let first = existing == 0 || primary;
    if first {
        sqlx::query("update guardian set is_primary = false where student_id = $1")
            .bind(&id)
            .execute(&mut *conn)
            .await?;
    }
    let name = name.unwrap_or_default();
    let relation = relation.unwrap_or("guardian");
    sqlx::query(
        "insert into guardian (id, student_id, name, relation, phone, email, is_primary, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&id)
    .bind(&name)
    .bind(relation)
    .bind(phone.unwrap_or_default())
    .bind(email.unwrap_or_default())
    .bind(first)
    .execute(&mut *conn)
    .await?;
    let summary = if name.is_empty() {
        format!("added {{a guardian}} ({relation})")
    } else {
        format!(
            "added {} ({relation}) as {{a guardian}}",
            domain_core::text::escape_braces(&name)
        )
    };
    note(conn, &access, &id, "guardian.added", summary).await?;
    let student = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(StudentEnvelope { student })))
}

/// Change a guardian, or make them the first contact.
#[utoipa::path(
    patch,
    path = "/v1/students/guardians/{guardianId}",
    tag = "students",
    params(("guardianId" = String, Path, description = "The guardian")),
    request_body(content = Value, description = "name?, relation?, phone?, email?, isPrimary?"),
    responses(
        (status = 200, body = StudentEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    Path(guardian_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<StudentEnvelope>, AppError> {
    record_id(&guardian_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (student, _primary, name, relation, phone, email) =
        find(conn, &access.workspace_id, &guardian_id).await?;
    let values = input::guardian(&body, false)?;
    if values.primary {
        sqlx::query("update guardian set is_primary = false where student_id = $1")
            .bind(&student)
            .execute(&mut *conn)
            .await?;
    }
    let touched = values.name.is_some()
        || values.relation.is_some()
        || values.phone.is_some()
        || values.email.is_some()
        || values.primary;
    if touched {
        sqlx::query(
            "update guardian set name = coalesce($2, name), relation = coalesce($3, relation), phone = coalesce($4, phone),
                    email = coalesce($5, email), is_primary = is_primary or $6, updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&guardian_id)
        .bind(&values.name)
        .bind(values.relation)
        .bind(&values.phone)
        .bind(&values.email)
        .bind(values.primary)
        .execute(&mut *conn)
        .await?;
    }
    let mut parts: Vec<&str> = Vec::new();
    if values.name.as_deref().is_some_and(|v| v != name) {
        parts.push("name");
    }
    if values.relation.is_some_and(|v| v != relation) {
        parts.push("relation");
    }
    if values.phone.as_deref().is_some_and(|v| v != phone) {
        parts.push("phone");
    }
    if values.email.as_deref().is_some_and(|v| v != email) {
        parts.push("email");
    }
    let named = domain_core::text::escape_braces(values.name.as_deref().unwrap_or(&name));
    let summary = if values.primary && parts.is_empty() {
        format!("made {named} the first contact")
    } else if parts.is_empty() {
        format!("saved {{guardian}} {named}")
    } else {
        format!("updated the {} of {{guardian}} {named}", parts.join(", "))
    };
    note(conn, &access, &student, "guardian.updated", summary).await?;
    let student = model::get(conn, &access.workspace_id, &student).await?;
    tx.commit().await?;
    Ok(Json(StudentEnvelope { student }))
}

/// Remove a guardian.
#[utoipa::path(
    delete,
    path = "/v1/students/guardians/{guardianId}",
    tag = "students",
    params(("guardianId" = String, Path, description = "The guardian")),
    responses(
        (status = 200, body = StudentEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    Path(guardian_id): Path<String>,
) -> Result<Json<StudentEnvelope>, AppError> {
    record_id(&guardian_id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (student, primary, name, ..) = find(conn, &access.workspace_id, &guardian_id).await?;
    sqlx::query("delete from guardian where id = $1")
        .bind(&guardian_id)
        .execute(&mut *conn)
        .await?;
    if primary {
        // Someone must stay first in line: the guardian added earliest takes over.
        sqlx::query(
            "update guardian set is_primary = true
              where id = (select id from guardian where student_id = $1 order by created_at, id limit 1)",
        )
        .bind(&student)
        .execute(&mut *conn)
        .await?;
    }
    note(
        conn,
        &access,
        &student,
        "guardian.removed",
        format!(
            "removed {{guardian}} {}",
            domain_core::text::escape_braces(&name)
        ),
    )
    .await?;
    let student = model::get(conn, &access.workspace_id, &student).await?;
    tx.commit().await?;
    Ok(Json(StudentEnvelope { student }))
}
