//! The log of spreadsheet imports that added records.

use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::{
    error::AppError,
    extract::access::Permitted,
    security::{LOCAL_DATE, LOCAL_TIME, ZONE, local},
    shared::policies::SettingsWorkspace,
    state::AppState,
};

/// How many past imports the history shows.
const HISTORY_LIMIT: i64 = 25;

/// One import that added records, as the history shows it.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ImportLogEntry {
    /// The import.
    pub id: String,
    /// `students`, `guardians`, `staff`, `classes`, `subjects`, `fees`, `dues`, `enquiries`, `books`
    /// or `transport`.
    pub kind: String,
    /// Rows in the file.
    pub row_count: i32,
    /// Records the import added, confirmed by the database.
    pub created: i32,
    /// Rows for records the institution already had, left as they were.
    pub already_there: i32,
    /// Rows left out because something was wrong with them.
    pub left_out: i32,
    /// SHA-256 in hex of the rows as they were sent.
    pub checksum: String,
    /// Who imported it.
    pub by_name: String,
    /// The date, in the institution's time zone.
    #[sqlx(rename = "local_date")]
    pub on: String,
    /// The time of day there, `HH:MM`.
    #[sqlx(rename = "local_time")]
    pub time: String,
}

/// The latest imports.
#[derive(Debug, Serialize, ToSchema)]
pub struct ImportLog {
    /// Newest first, at most 25.
    pub imports: Vec<ImportLogEntry>,
}

/// The latest spreadsheet imports that added records, newest first.
#[utoipa::path(
    get,
    path = "/v1/data-records/imports",
    tag = "data-records",
    responses(
        (status = 200, body = ImportLog),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::data_records) async fn history(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<ImportLog>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let imports = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with {ZONE}
         select d.id, d.kind, d.row_count, d.created, d.already_there, d.left_out, d.checksum,
                d.actor_name as by_name, {} as local_date, {} as local_time
           from data_import d, zone
          where d.workspace_id = $1
          order by d.created_at desc, d.id desc
          limit $2",
        local("d.created_at", LOCAL_DATE),
        local("d.created_at", LOCAL_TIME),
    )))
    .bind(&access.workspace_id)
    .bind(HISTORY_LIMIT)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(ImportLog { imports }))
}
