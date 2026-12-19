//! Files attached to a record. The bytes are kept in the object store under a key that names the
//! institution and the record; nothing about them is public. A download is the file sent back
//! through this API as an attachment, after the caller's rights to the record are checked again.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use domain_institution::files::{
    FileCheck, attachment_header, check_file, clean_file_name, storage_key,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::records::{
    attached::file_body::{RawBody, is_octet_stream},
    input,
    model::{FileEntry, ISO},
    target::{Edit, Record, Target, View, can_change, require_change},
};
use crate::{
    error::AppError,
    extract::access::Access,
    http::{Done, Params, query_object, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
    storage::{Failure, Objects},
};

/// The files attached to a record.
#[derive(Debug, Serialize, ToSchema)]
pub struct FileList {
    /// Newest first.
    pub files: Vec<FileEntry>,
}

/// One file.
#[derive(Debug, Serialize, ToSchema)]
pub struct FileEnvelope {
    /// The file.
    pub file: FileEntry,
}

#[derive(FromRow)]
struct FileRow {
    id: String,
    name: String,
    content_type: String,
    size: i32,
    storage_key: String,
    created_by_id: Option<String>,
    created_by_name: String,
    created_at: String,
}

impl FileRow {
    fn present(self, access: &Access, target: &Target) -> FileEntry {
        FileEntry {
            can_manage: can_change(access, self.created_by_id.as_deref(), target.kind),
            id: self.id,
            name: self.name,
            content_type: self.content_type,
            size: self.size,
            created_by_name: self.created_by_name,
            created_at: self.created_at,
        }
    }
}

fn columns() -> String {
    format!(
        "id, name, content_type, size, storage_key, created_by_id, created_by_name,
         to_char(created_at, {ISO}) as created_at"
    )
}

fn missing() -> AppError {
    ApiError::not_found("That file was not found.").into()
}

async fn find(
    conn: &mut PgConnection,
    access: &Access,
    target: &Target,
    id: &str,
    lock: bool,
) -> Result<FileRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from record_file
          where workspace_id = $1 and target_type = $2 and target_id = $3 and id = $4{}",
        columns(),
        if lock { " for update" } else { "" }
    )))
    .bind(&access.workspace_id)
    .bind(target.kind.name)
    .bind(&target.id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

/// Whether a stored key is one this API made for this record of this institution. A key anywhere
/// else is never read or removed, whatever a row says.
fn is_ours(rec: &Record<impl crate::records::target::Mode>, key: &str) -> bool {
    key.starts_with(&format!(
        "workspaces/{}/records/{}/{}/",
        rec.workspace_id, rec.target.kind.name, rec.target.id
    ))
}

/// Files attached to the record, newest first.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/files",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
    ),
    responses(
        (status = 200, body = FileList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn list(
    State(state): State<AppState>,
    rec: Record<View>,
) -> Result<Json<FileList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let rows: Vec<FileRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from record_file
          where workspace_id = $1 and target_type = $2 and target_id = $3
          order by created_at desc, id desc",
        columns()
    )))
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .fetch_all(tx.conn())
    .await?;
    let files = rows
        .into_iter()
        .map(|row| row.present(&rec.access, &rec.target))
        .collect();
    Ok(Json(FileList { files }))
}

/// Attach a file: the body is the file itself (`application/octet-stream`) and `?name=` its name.
///
/// What may be kept is decided by the name's ending and by the first bytes of the file (a file
/// whose name lies is refused), up to 10 MB. The type it is served as is the name's, never the
/// sender's.
#[utoipa::path(
    post,
    path = "/v1/records/{target}/{id}/files",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("name" = Option<String>, Query, description = "The file's name (at most 255 characters)"),
    ),
    request_body(content = Vec<u8>, content_type = "application/octet-stream", description = "The file itself"),
    responses(
        (status = 201, body = FileEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 413, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 503, description = "No storage is set up", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn upload(
    State(state): State<AppState>,
    rec: Record<Edit>,
    objects: Objects,
    params: Params,
    headers: HeaderMap,
    RawBody(bytes): RawBody,
) -> Result<(StatusCode, Json<FileEnvelope>), Failure> {
    let query = input::file_name_query(&query_object(&params))?;
    if !objects.configured() {
        return Err(Failure::not_set_up(
            "File storage is not set up on this server.",
        ));
    }
    if !is_octet_stream(&headers) {
        return Err(ApiError::invalid("Send the file itself as the body.").into());
    }
    let name = clean_file_name(query.text("name").unwrap_or_default());
    let content_type = match check_file(&name, &bytes) {
        FileCheck::Ok(content_type) => content_type,
        FileCheck::Refused(message) => return Err(ApiError::invalid(message).into()),
    };
    let key = storage_key(
        &rec.workspace_id,
        rec.target.kind.name,
        &rec.target.id,
        &name,
        &Uuid::new_v4().to_string(),
    );
    let size = i32::try_from(bytes.len()).unwrap_or(i32::MAX);
    objects
        .put(&key, bytes.to_vec(), content_type, false)
        .await
        .map_err(|_| {
            tracing::error!("the object store refused a file");
            ApiError::Internal
        })?;
    let saved = save(&state, &rec, (&name, content_type, size), &key).await;
    match saved {
        Ok(entry) => Ok((StatusCode::CREATED, Json(FileEnvelope { file: entry }))),
        Err(error) => {
            objects.delete(&[key]).await;
            Err(error.into())
        }
    }
}

async fn save(
    state: &AppState,
    rec: &Record<Edit>,
    (name, content_type, size): (&str, &str, i32),
    key: &str,
) -> Result<FileEntry, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into record_file (id, workspace_id, target_type, target_id, name, content_type, size, storage_key,
                created_by_id, created_by_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&rec.workspace_id)
    .bind(rec.target.kind.name)
    .bind(&rec.target.id)
    .bind(name)
    .bind(content_type)
    .bind(size)
    .bind(key)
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
            kind: "file.uploaded",
            summary: format!("uploaded the file “{}”", esc(name)),
            details: json!({"fileId": id, "size": size}),
        },
    )
    .await?;
    let row = find(conn, &rec.access, &rec.target, &id, false).await?;
    tx.commit().await?;
    Ok(row.present(&rec.access, &rec.target))
}

/// Download a file. It is sent as an attachment and never rendered.
#[utoipa::path(
    get,
    path = "/v1/records/{target}/{id}/files/{fileId}/download",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("fileId" = String, Path, description = "The file"),
    ),
    responses(
        (status = 200, description = "The file", body = Vec<u8>, content_type = "application/octet-stream"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 410, description = "The bytes are no longer in storage", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::records) async fn download(
    State(state): State<AppState>,
    rec: Record<View>,
    objects: Objects,
    Path((_, _, file_id)): Path<(String, String, String)>,
) -> Result<Response, Failure> {
    record_id(&file_id).map_err(AppError::from)?;
    let row = {
        let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
        find(tx.conn(), &rec.access, &rec.target, &file_id, false).await?
    };
    if !is_ours(&rec, &row.storage_key) {
        tracing::error!(file = %row.id, "a file row names a key outside its own record");
        return Err(missing().into());
    }
    let stored = objects.get(&row.storage_key).await.map_err(|_| {
        tracing::error!("the object store could not be read");
        ApiError::Internal
    })?;
    let Some(stored) = stored else {
        return Err(Failure::gone("That file is no longer in storage."));
    };
    let disposition = attachment_header(&row.name);
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, row.content_type),
            (header::CONTENT_DISPOSITION, disposition),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
            (header::CONTENT_LENGTH, stored.bytes.len().to_string()),
        ],
        stored.bytes,
    )
        .into_response())
}

/// Delete a file. Only the person who attached it, or someone who may delete such records.
#[utoipa::path(
    delete,
    path = "/v1/records/{target}/{id}/files/{fileId}",
    tag = "records",
    params(
        ("target" = String, Path, description = "students, staff or applicants"),
        ("id" = String, Path, description = "The record"),
        ("fileId" = String, Path, description = "The file"),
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
    objects: Objects,
    Path((_, _, file_id)): Path<(String, String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&file_id)?;
    let mut tx = TenantTx::begin(&state.pool, &rec.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &rec.access, &rec.target, &file_id, true).await?;
    require_change(&rec.access, row.created_by_id.as_deref(), rec.target.kind)?;
    sqlx::query("delete from record_file where id = $1")
        .bind(&file_id)
        .execute(&mut *conn)
        .await?;
    activity::log(
        conn,
        &rec.access,
        &Entry {
            target_type: rec.target.kind.name,
            target_id: &rec.target.id,
            kind: "file.deleted",
            summary: format!("deleted the file “{}”", esc(&row.name)),
            details: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    // The bytes go only once the row is gone for good; a failure to remove them is logged by the store.
    if is_ours(&rec, &row.storage_key) {
        objects.delete(&[row.storage_key]).await;
    } else {
        tracing::error!(file = %row.id, "a file row named a key outside its own record; the object was left");
    }
    Ok(Json(Done::ok()))
}
