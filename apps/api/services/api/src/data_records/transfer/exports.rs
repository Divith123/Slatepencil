//! Downloading an institution's records: which lists a person may take, the log of downloads, and
//! the download itself, handed over only after it is written into the log.

use authz::roles::can;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::exports::Cell;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, Postgres, Transaction};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::data_records::{
    context::settings,
    dataset::{ALL, Dataset},
    input::dataset_param,
    transfer::snapshot::read_snapshot,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    security::{LOCAL_DATE, LOCAL_TIME, ZONE, local},
    shared::policies::SettingsWorkspace,
    shared::workspace_now,
    state::AppState,
    storage::Failure,
};

/// How many past downloads the history shows.
const HISTORY_LIMIT: i64 = 25;

/// A list the person may download, and how many rows it holds now.
#[derive(Debug, Serialize, ToSchema)]
pub struct CatalogueEntry {
    /// `students`, `guardians`, `staff`, `classes`, `fee-structure`, `fee-dues`,
    /// `accounting-journal` or `books`.
    pub dataset: &'static str,
    /// How many rows it holds now.
    pub rows: i64,
}

/// The lists the person may download.
#[derive(Debug, Serialize, ToSchema)]
pub struct Catalogue {
    /// In the order they are shown.
    pub datasets: Vec<CatalogueEntry>,
}

/// One finished download, as the history shows it.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExportLogEntry {
    /// The download.
    pub id: String,
    /// The list.
    pub dataset: String,
    /// How many rows it held.
    pub row_count: i32,
    /// SHA-256 in hex of the rows as they were sent.
    pub checksum: String,
    /// Who took it.
    pub by_name: String,
    /// The date it happened on in the institution's time zone, `YYYY-MM-DD`.
    #[sqlx(rename = "local_date")]
    pub on: String,
    /// The time of day there, `HH:MM`.
    #[sqlx(rename = "local_time")]
    pub time: String,
}

/// The latest downloads.
#[derive(Debug, Serialize, ToSchema)]
pub struct ExportLog {
    /// Newest first, at most 25.
    pub exports: Vec<ExportLogEntry>,
}

/// A whole list, read from one moment of the database.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExportPayload {
    /// The list.
    pub dataset: &'static str,
    /// The headings, in the institution's words.
    pub columns: Vec<String>,
    /// The rows: text, numbers or `null`. Dates are `YYYY-MM-DD`; money is in whole currency units.
    #[schema(value_type = Vec<Vec<Object>>)]
    pub rows: Vec<Vec<Cell>>,
    /// How many rows the database held when the list was read. It equals the length of `rows`.
    pub row_count: i64,
    /// SHA-256 in hex of `{"columns":…,"rows":…}` as JSON.
    pub checksum: String,
    /// The date of the download in the institution's time zone, `YYYY-MM-DD`.
    pub exported_on: String,
    /// The id of this download in the history.
    pub export_id: String,
}

/// A transaction that sees one moment of the database, bound to the institution.
pub(in crate::data_records) async fn snapshot_tx(
    state: &AppState,
    workspace: &str,
    read_only: bool,
) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
    let mut tx = state.pool.begin().await?;
    sqlx::query(if read_only {
        "set transaction isolation level repeatable read read only"
    } else {
        "set transaction isolation level repeatable read"
    })
    .execute(&mut *tx)
    .await?;
    sqlx::query("select set_config('app.workspace_id', $1, true)")
        .bind(workspace)
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// The list, when this person may read it: besides running the institution, its own permission.
pub(in crate::data_records) fn readable(access: &Access, id: &str) -> Result<Dataset, Failure> {
    let dataset = dataset_param(id)?;
    if can(&access.role, dataset.permission()) {
        Ok(dataset)
    } else {
        Err(
            api_contract::ApiError::Forbidden("You do not have access to that list.".to_owned())
                .into(),
        )
    }
}

/// The lists this person may download, with their row counts.
#[utoipa::path(
    get,
    path = "/v1/data-records/exports/datasets",
    tag = "data-records",
    responses(
        (status = 200, body = Catalogue),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::data_records) async fn datasets(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<Catalogue>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let context = settings(conn, &access.workspace_id).await?;
    let mut datasets = Vec::new();
    for dataset in ALL.into_iter().filter(|d| d.readable_by(&access)) {
        datasets.push(CatalogueEntry {
            dataset: dataset.id(),
            rows: dataset.count(conn, &context).await?,
        });
    }
    Ok(Json(Catalogue { datasets }))
}

/// The latest downloads of this institution's records, newest first.
#[utoipa::path(
    get,
    path = "/v1/data-records/exports",
    tag = "data-records",
    responses(
        (status = 200, body = ExportLog),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::data_records) async fn history(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<ExportLog>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let exports = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with {ZONE}
         select e.id, e.dataset, e.row_count, e.checksum, e.actor_name as by_name,
                {} as local_date, {} as local_time
           from data_export e, zone
          where e.workspace_id = $1
          order by e.created_at desc, e.id desc
          limit $2",
        local("e.created_at", LOCAL_DATE),
        local("e.created_at", LOCAL_TIME),
    )))
    .bind(&access.workspace_id)
    .bind(HISTORY_LIMIT)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(ExportLog { exports }))
}

/// Download one whole list, checked against the database and logged.
///
/// The list is read in one transaction that sees a single moment, so the count and the rows cannot
/// disagree, and the entry in the log is written in the same transaction: a download whose entry
/// cannot be written is never handed over. A list of more than 50,000 rows is refused, not cut
/// short.
#[utoipa::path(
    post,
    path = "/v1/data-records/exports/{dataset}",
    tag = "data-records",
    params(("dataset" = String, Path, description = "students, guardians, staff, classes, fee-structure, fee-dues, accounting-journal or books")),
    responses(
        (status = 200, body = ExportPayload),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 422, description = "The list is longer than a download holds", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::data_records) async fn export(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<ExportPayload>, Failure> {
    let dataset = readable(&access, &id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = snapshot_tx(&state, workspace, false)
        .await
        .map_err(AppError::from)?;
    let conn = &mut *tx;
    let context = settings(conn, workspace).await.map_err(AppError::from)?;
    let snapshot = read_snapshot(conn, dataset, &context).await?;
    let export_id = Uuid::new_v4().to_string();
    let row_count = i32::try_from(snapshot.rows.len()).unwrap_or(i32::MAX);
    sqlx::query(
        "insert into data_export (id, workspace_id, dataset, row_count, checksum, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, now() at time zone 'utc')",
    )
    .bind(&export_id)
    .bind(workspace)
    .bind(dataset.id())
    .bind(row_count)
    .bind(&snapshot.checksum)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await
    .map_err(AppError::from)?;
    let exported_on = workspace_now::today(conn, workspace)
        .await
        .map_err(AppError::from)?;
    tx.commit().await.map_err(AppError::from)?;
    Ok(Json(ExportPayload {
        dataset: dataset.id(),
        row_count: i64::from(row_count),
        columns: snapshot.columns,
        rows: snapshot.rows,
        checksum: snapshot.checksum,
        exported_on,
        export_id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::access::SessionUser;

    fn as_role(role: &str) -> Access {
        Access {
            user: SessionUser {
                id: "u".to_owned(),
                name: "Someone".to_owned(),
            },
            workspace_id: "w".to_owned(),
            member_id: "m".to_owned(),
            role: role.to_owned(),
        }
    }

    fn refusal(role: &str, list: &str) -> Option<(u16, String)> {
        readable(&as_role(role), list)
            .err()
            .map(|failure| match failure {
                Failure::App(error) => (error.0.status(), error.0.to_string()),
                Failure::Status { status, detail, .. } => (status, detail),
            })
    }

    #[test]
    fn a_list_asks_for_the_permission_of_its_own_module_besides_running_the_institution() {
        let refused = (403, "You do not have access to that list.".to_owned());
        // The accountant keeps the books and the fees but may not take the staff or the library.
        assert_eq!(refusal("accountant", "staff"), Some(refused.clone()));
        assert_eq!(refusal("accountant", "books"), Some(refused.clone()));
        assert_eq!(refusal("accountant", "classes"), Some(refused.clone()));
        assert_eq!(refusal("accountant", "fee-dues"), None);
        assert_eq!(refusal("accountant", "accounting-journal"), None);
        assert_eq!(refusal("accountant", "students"), None);
        assert_eq!(refusal("gate", "students"), Some(refused));
        for list in crate::data_records::IDS {
            assert_eq!(refusal("owner", list), None, "{list}");
        }
        assert_eq!(
            refusal("owner", "Students"),
            Some((400, "Choose a list to download.".to_owned()))
        );
    }
}
