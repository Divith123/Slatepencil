//! Rehearsing bringing a list back from a download, writing nothing but the result, and reading
//! the latest result of each list.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::{
    exports::import_row_of,
    vocabulary::{Terms, say},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection, types::Json as Jsonb};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::data_records::{
    context::settings,
    dataset::Dataset,
    transfer::exports::{readable, snapshot_tx},
    transfer::snapshot::read_snapshot,
};
use crate::{
    bulk,
    error::AppError,
    extract::access::Permitted,
    security::{LOCAL_DATE, LOCAL_TIME, ZONE, local},
    shared::policies::SettingsWorkspace,
    staff,
    state::AppState,
    storage::Failure,
    workspace::terms_of,
};

/// How many problems a check keeps to show. Every row is still checked.
const FINDINGS_KEPT: usize = 20;

/// A download starts with its headings, so the first record is on line 2 of the file.
const FIRST_RECORD_LINE: usize = 2;

/// A problem a check found, by the line it would have in the downloaded file.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Finding {
    /// The line.
    pub line: i64,
    /// What is wrong, in the institution's words.
    pub message: String,
}

/// One rehearsal of bringing a list back: the list as it is now, run through its own import as a
/// trial. The check passes when every row would be recognised as a record the institution already
/// has, which means a file downloaded now could be brought back without losing or doubling anything.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RestoreCheck {
    /// The check.
    pub id: String,
    /// The list.
    pub dataset: String,
    /// Rows in the list.
    pub row_count: i32,
    /// Rows the import would add as new records: each is a record a restore could duplicate.
    pub would_add: i32,
    /// Rows the import would refuse: each is a record a restore would lose.
    pub would_refuse: i32,
    /// Whether nothing would be doubled or lost.
    pub passed: bool,
    /// The first problems, by the line they would have in the downloaded file.
    pub findings: Vec<Finding>,
    /// SHA-256 of the list as it was checked, the same fingerprint a download of it would carry.
    pub checksum: String,
    /// Who ran it.
    pub by_name: String,
    /// The date, in the institution's time zone.
    pub on: String,
    /// The time of day there, `HH:MM`.
    pub time: String,
}

/// The latest check of each list.
#[derive(Debug, Serialize, ToSchema)]
pub struct RestoreChecks {
    /// One per list that has been checked.
    pub checks: Vec<RestoreCheck>,
}

#[derive(FromRow)]
struct CheckRow {
    id: String,
    dataset: String,
    row_count: i32,
    would_add: i32,
    would_refuse: i32,
    passed: bool,
    findings: Jsonb<Value>,
    checksum: String,
    by_name: String,
    local_date: String,
    local_time: String,
}

impl CheckRow {
    /// The check as the screen reads it, each problem said in the institution's words.
    fn said(self, terms: &Terms) -> RestoreCheck {
        let findings = self.findings.0.as_array().map_or_default(|list| {
            list.iter()
                .map(|item| Finding {
                    line: item["line"].as_i64().unwrap_or_default(),
                    message: say(item["message"].as_str().unwrap_or_default(), terms),
                })
                .collect()
        });
        RestoreCheck {
            id: self.id,
            dataset: self.dataset,
            row_count: self.row_count,
            would_add: self.would_add,
            would_refuse: self.would_refuse,
            passed: self.passed,
            findings,
            checksum: self.checksum,
            by_name: self.by_name,
            on: self.local_date,
            time: self.local_time,
        }
    }
}

fn select_checks() -> String {
    format!(
        "with {ZONE}
         select r.id, r.dataset, r.row_count, r.would_add, r.would_refuse, r.passed, r.findings, r.checksum,
                r.actor_name as by_name, {} as local_date, {} as local_time
           from data_restore_check r, zone",
        local("r.created_at", LOCAL_DATE),
        local("r.created_at", LOCAL_TIME),
    )
}

/// The latest check of each list in one institution.
async fn latest(conn: &mut PgConnection, workspace: &str) -> Result<Vec<CheckRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct on (c.dataset) c.* from ({} where r.workspace_id = $1) c
          order by c.dataset asc, c.created_at desc, c.id desc",
        select_checks().replace("r.id,", "r.created_at, r.id,")
    )))
    .bind(workspace)
    .fetch_all(conn)
    .await
}

/// The latest restore check of each list.
#[utoipa::path(
    get,
    path = "/v1/data-records/restore-checks",
    tag = "data-records",
    responses(
        (status = 200, body = RestoreChecks),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::data_records) async fn latest_checks(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<RestoreChecks>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let terms = terms_of(conn, &access.workspace_id).await?;
    let rows = latest(conn, &access.workspace_id).await?;
    Ok(Json(RestoreChecks {
        checks: rows.into_iter().map(|row| row.said(&terms)).collect(),
    }))
}

/// What the import of a list says about the rows of its download.
async fn rehearse(
    state: &AppState,
    access: &crate::extract::access::Access,
    dataset: Dataset,
    rows: &[Value],
) -> Result<bulk::Trial, AppError> {
    match dataset {
        // The journal is derived from the fee ledger: bringing a download back adds nothing and
        // loses nothing, because every entry is read back out of the receipts it came from.
        Dataset::AccountingJournal => Ok(bulk::Trial::default()),
        Dataset::Staff => staff::rehearse(state, access, rows).await,
        other => Ok(bulk::rehearse(state, access, other.id(), rows)
            .await?
            .unwrap_or_default()),
    }
}

/// Rehearse bringing one list back from a download, writing nothing, and log the result.
///
/// The list is read as a download would read it, and each row is run through the list's own
/// import as a check, in the pieces a person importing the file would send. A row the import would
/// add is one a restore would duplicate; a row it would refuse is one a restore would lose.
#[utoipa::path(
    post,
    path = "/v1/data-records/restore-checks/{dataset}",
    tag = "data-records",
    params(("dataset" = String, Path, description = "students, guardians, staff, classes, fee-structure, fee-dues, accounting-journal or books")),
    responses(
        (status = 200, body = RestoreCheck),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 422, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::data_records) async fn check(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
) -> Result<Json<RestoreCheck>, Failure> {
    let dataset = readable(&access, &id)?;
    let workspace = access.workspace_id.as_str();
    let (snapshot, terms) = {
        let mut tx = snapshot_tx(&state, workspace, true)
            .await
            .map_err(AppError::from)?;
        let context = settings(&mut tx, workspace).await.map_err(AppError::from)?;
        let snapshot = read_snapshot(&mut tx, dataset, &context).await?;
        (snapshot, context.terms)
    };
    let keys = dataset.import_keys();
    let rows: Vec<Value> = snapshot
        .rows
        .iter()
        .enumerate()
        .map(|(at, cells)| import_row_of(keys, cells, at + FIRST_RECORD_LINE))
        .collect();
    let trial = rehearse(&state, &access, dataset, &rows).await?;
    let findings: Vec<Value> = trial
        .findings
        .iter()
        .take(FINDINGS_KEPT)
        .map(|(line, message)| json!({"line": line, "message": message}))
        .collect();
    let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let saved_id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, workspace)
        .await
        .map_err(AppError::from)?;
    let conn = tx.conn();
    sqlx::query(
        "insert into data_restore_check (id, workspace_id, dataset, row_count, would_add, would_refuse, passed,
                findings, checksum, actor_id, actor_name, created_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, now() at time zone 'utc')",
    )
    .bind(&saved_id)
    .bind(workspace)
    .bind(dataset.id())
    .bind(count(rows.len()))
    .bind(count(trial.would_add))
    .bind(count(trial.would_refuse))
    .bind(trial.would_add == 0 && trial.would_refuse == 0)
    .bind(Jsonb(Value::Array(findings)))
    .bind(&snapshot.checksum)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await
    .map_err(AppError::from)?;
    let row: CheckRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where r.workspace_id = $1 and r.id = $2",
        select_checks()
    )))
    .bind(workspace)
    .bind(&saved_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)?;
    tx.commit().await.map_err(AppError::from)?;
    Ok(Json(row.said(&terms)))
}
