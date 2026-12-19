//! Notes on a record.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::cut_utf16;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::records::{
    fields::read_note,
    input,
    model::{Note, NoteRow, note_columns},
    target::{Edit, Record, Target, View, require_change},
};
use crate::{
    error::AppError,
    http::{Done, JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// The notes on a record.
#[derive(Debug, Serialize, ToSchema)]
pub struct NoteList {
    /// Newest first.
    pub notes: Vec<Note>,
}

/// One note.
#[derive(Debug, Serialize, ToSchema)]
pub struct NoteEnvelope {
    /// The note.
    pub note: Note,
}

fn missing() -> AppError {
    ApiError::not_found("That note was not found.").into()
}

/// A note of this record, locked for the rest of the transaction.
async fn find(
    conn: &mut PgConnection,
    access: &crate::extract::access::Access,
    target: &Target,
    id: &str,
) -> Result<NoteRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from record_note
          where workspace_id = $1 and target_type = $2 and target_id = $3 and id = $4 for update",
        note_columns()
    )))
    .bind(&access.workspace_id)
    .bind(target.kind.name)
    .bind(&target.id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// Notes on the record, newest first.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/notes",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    responses(
        (status = 200, body = NoteList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn list(
    State(state): State<AppState>,
    rec: Record<View>,
) -> Result<Json<NoteList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let rows: Vec<NoteRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from record_note
          where workspace_id = $1 and target_type = $2 and target_id = $3
          order by created_at desc, id desc",
        note_columns()
    )))
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .fetch_all(tx.conn())
    .await?;
    let notes = rows
        .into_iter()
        .map(|row| row.present(&rec.access, &rec.target))
        .collect();
    Ok(Json(NoteList { notes }))
}

/// Add a note.
#[utoipa::path(
    post,
    path = "/v1/records/{target}/{id}/notes",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    request_body(content = Value, description = "title?, body?: either may be empty, not both"),
    responses(
        (status = 201, body = NoteEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn create(
    State(state): State<AppState>,
    rec: Record<Edit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<NoteEnvelope>), AppError> {
    let kept = input::note_body(&body)?;
    let values = read_note(&kept.0, None).map_err(ApiError::invalid)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into record_note (id, workspace_id, target_type, target_id, title, body, created_by_id, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .bind(&values.title)
    .bind(&values.body)
    .bind(&rec.member_id)
    .bind(&rec.user.name)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "note.created",
            summary: if values.title.is_empty() {
                "added a note".to_owned()
            } else {
                format!("added the note “{}”", esc(&values.title))
            },
            details: json!({"noteId": id, "preview": cut_utf16(&values.body, 160)}),
        },
    )
    .await?;
    let row = find(conn, &rec.access, &rec.target, &id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(NoteEnvelope {
            note: row.present(&rec.access, &rec.target),
        }),
    ))
}

/// Change a note. Only the person who added it, or someone who may delete such records.
#[utoipa::path(
    patch,
    path = "/v1/records/{target}/{id}/notes/{noteId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("noteId" = String, Path, description = "The note"),
    ),
    request_body(content = Value, description = "title?, body?: what is left out is kept"),
    responses(
        (status = 200, body = NoteEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn change(
    State(state): State<AppState>,
    rec: Record<Edit>,
    Path((_, _, note_id)): Path<(String, String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<NoteEnvelope>, AppError> {
    record_id(&note_id)?;
    let kept = input::note_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &rec.access, &rec.target, &note_id).await?;
    require_change(
        &rec.access,
        current.created_by_id.as_deref(),
        rec.target.kind,
    )?;
    let values =
        read_note(&kept.0, Some((&current.title, &current.body))).map_err(ApiError::invalid)?;
    sqlx::query(
        "update record_note set title = $2, body = $3, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&note_id)
    .bind(&values.title)
    .bind(&values.body)
    .execute(&mut *conn)
    .await?;
    let row = find(conn, &rec.access, &rec.target, &note_id).await?;
    tx.commit().await?;
    Ok(Json(NoteEnvelope {
        note: row.present(&rec.access, &rec.target),
    }))
}

/// Delete a note.
#[utoipa::path(
    delete,
    path = "/v1/records/{target}/{id}/notes/{noteId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("noteId" = String, Path, description = "The note"),
    ),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn remove(
    State(state): State<AppState>,
    rec: Record<Edit>,
    Path((_, _, note_id)): Path<(String, String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&note_id)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let current = find(conn, &rec.access, &rec.target, &note_id).await?;
    require_change(
        &rec.access,
        current.created_by_id.as_deref(),
        rec.target.kind,
    )?;
    sqlx::query("delete from record_note where id = $1")
        .bind(&note_id)
        .execute(&mut *conn)
        .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "note.deleted",
            summary: if current.title.is_empty() {
                "deleted a note".to_owned()
            } else {
                format!("deleted the note “{}”", esc(&current.title))
            },
            details: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
