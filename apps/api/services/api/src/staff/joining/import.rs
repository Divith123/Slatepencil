//! Adding many staff at once from the rows of a spreadsheet, or checking them first.
//!
//! Every row is read; the ones that are fine are added and the others are reported with their line.
//! The write goes through the import log: the same file is not added twice by a retry unless the
//! person was told and says so, and the log entry is kept in the transaction that adds the staff.

use std::collections::{HashMap, HashSet};

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_campus::staff::{ImportedStaff, RowRead, STAFF_IMPORT_MAX_ROWS, parse_staff_row};
use domain_core::names::person_key;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::staff::{input, policy::StaffEdit};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::JsonBody,
    shared::activity::{self, Entry},
    state::AppState,
};

/// How many problems a report lists; the rest are counted.
const ERRORS_SHOWN: usize = 200;

/// One row that cannot be added.
#[derive(Debug, Serialize, ToSchema)]
pub struct RowProblem {
    /// Its line in the spreadsheet.
    pub line: usize,
    /// What is wrong with it.
    pub message: String,
}

/// When this exact file was imported before.
#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ImportedBefore {
    /// How many it added.
    pub created: i32,
    /// Who imported it.
    pub by_name: String,
    /// The day, at the institution.
    pub on: String,
    /// The time, `HH:MM`.
    pub time: String,
}

/// What an import found, or did.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StaffImportReport {
    /// Whether this was only a check.
    pub dry_run: bool,
    /// Rows in the file.
    pub total: usize,
    /// Rows that are fine and would be (or were) added.
    pub valid: usize,
    /// Staff the import adds, or added.
    pub to_add: usize,
    /// Staff added.
    pub created: usize,
    /// Rows for a person the institution already has: the same ID or email and name. Left as they are.
    pub already_there: usize,
    /// The first problems, in line order.
    pub errors: Vec<RowProblem>,
    /// Problems beyond those listed.
    pub more_errors: usize,
    /// On a check: when this exact file was imported before, or `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imported_before: Option<Option<ImportedBefore>>,
}

/// What the rows come to against the staff the institution already has.
pub(in crate::staff) struct Plan {
    pub(in crate::staff) usable: Vec<ImportedStaff>,
    already_there: usize,
    pub(in crate::staff) problems: Vec<RowProblem>,
}

/// Sorts parsed rows into the ones to add, the ones already there and the ones in the way.
fn classify(
    parsed: Vec<ImportedStaff>,
    mut taken_ids: HashMap<String, String>,
    mut taken_emails: HashMap<String, String>,
) -> Plan {
    let mut problems = Vec::new();
    let held: HashSet<String> = taken_ids.keys().cloned().collect();
    let held_emails: HashSet<String> = taken_emails.keys().cloned().collect();
    let mut usable = Vec::new();
    let mut already_there = 0;
    for row in parsed {
        let id_key = row.employee_id.as_deref().map(str::to_lowercase);
        let mail_key = Some(row.email.to_lowercase()).filter(|m| !m.is_empty());
        let name = person_key(&row.first_name, &row.last_name);
        // The same person, loaded again, is no problem: they are there already.
        let there = id_key
            .as_ref()
            .is_some_and(|k| held.contains(k) && taken_ids.get(k) == Some(&name))
            || mail_key
                .as_ref()
                .is_some_and(|k| held_emails.contains(k) && taken_emails.get(k) == Some(&name));
        if there {
            already_there += 1;
            continue;
        }
        if let Some(key) = id_key.as_ref().filter(|k| taken_ids.contains_key(*k)) {
            let id = row.employee_id.as_deref().unwrap_or_default();
            problems.push(RowProblem {
                line: row.line,
                message: if held.contains(key) {
                    format!("Employee ID {id} is already used by someone else.")
                } else {
                    format!("Employee ID {id} appears twice in the file.")
                },
            });
            continue;
        }
        if let Some(key) = mail_key.as_ref().filter(|k| taken_emails.contains_key(*k)) {
            problems.push(RowProblem {
                line: row.line,
                message: if held_emails.contains(key) {
                    format!("Email {} is already used by someone else.", row.email)
                } else {
                    format!("Email {} appears twice in the file.", row.email)
                },
            });
            continue;
        }
        if let Some(key) = id_key {
            taken_ids.insert(key, name.clone());
        }
        if let Some(key) = mail_key {
            taken_emails.insert(key, name);
        }
        usable.push(row);
    }
    Plan {
        usable,
        already_there,
        problems,
    }
}

pub(in crate::staff) async fn plan(
    conn: &mut PgConnection,
    workspace: &str,
    rows: &[Value],
    year: i64,
) -> Result<Plan, sqlx::Error> {
    let mut problems = Vec::new();
    let mut parsed = Vec::new();
    for (index, raw) in rows.iter().enumerate() {
        match parse_staff_row(raw, index, year) {
            RowRead::Staff(row) => parsed.push(*row),
            RowRead::Problem { line, message } => problems.push(RowProblem { line, message }),
        }
    }
    let existing: Vec<(Option<String>, String, String, String)> = sqlx::query_as(
        "select employee_id, email, first_name, last_name from staff_member where workspace_id = $1",
    )
    .bind(workspace)
    .fetch_all(conn)
    .await?;
    // Each employee ID and email in use, with the name of the person who has it.
    let mut taken_ids: HashMap<String, String> = HashMap::new();
    let mut taken_emails: HashMap<String, String> = HashMap::new();
    for (employee_id, email, first, last) in &existing {
        let name = person_key(first, last);
        if let Some(id) = employee_id.as_deref().filter(|i| !i.is_empty()) {
            taken_ids.insert(id.to_lowercase(), name.clone());
        }
        if !email.is_empty() {
            taken_emails.insert(email.to_lowercase(), name);
        }
    }
    let mut plan = classify(parsed, taken_ids, taken_emails);
    plan.problems.extend(problems);
    plan.problems.sort_by_key(|p| p.line);
    Ok(plan)
}

const CHECKSUM: &str = "encode(sha256(convert_to($1, 'UTF8')), 'hex')";

/// When this exact file was last imported here, if it was.
async fn imported_before(
    conn: &mut PgConnection,
    workspace: &str,
    checksum_of: &str,
) -> Result<Option<ImportedBefore>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.created, d.actor_name as by_name,
                to_char((d.created_at at time zone 'UTC') at time zone zone.name, 'YYYY-MM-DD') as \"on\",
                to_char((d.created_at at time zone 'UTC') at time zone zone.name, 'HH24:MI') as time
           from data_import d
           join workspace w on w.id = d.workspace_id
           cross join lateral (select case when exists (select 1 from pg_timezone_names z where z.name = w.timezone)
                                           then w.timezone else 'UTC' end as name) zone
          where d.workspace_id = $2 and d.kind = 'staff' and d.checksum = {CHECKSUM}
          order by d.created_at desc limit 1"
    )))
    .bind(checksum_of)
    .bind(workspace)
    .fetch_optional(conn)
    .await
}

/// Adds the staff in one statement and returns their ids.
async fn insert_staff(
    conn: &mut PgConnection,
    workspace: &str,
    usable: &[ImportedStaff],
) -> Result<Vec<String>, AppError> {
    let ids: Vec<String> = usable.iter().map(|_| Uuid::new_v4().to_string()).collect();
    let col =
        |get: fn(&ImportedStaff) -> String| -> Vec<String> { usable.iter().map(get).collect() };
    let opt = |get: fn(&ImportedStaff) -> Option<String>| -> Vec<Option<String>> {
        usable.iter().map(get).collect()
    };
    let inserted = sqlx::query(
        "insert into staff_member (id, workspace_id, first_name, last_name, employee_id, category, designation,
                department, gender, date_of_birth, joined_on, phone, email, address, qualification, status,
                created_at, updated_at)
         select u.id, $1, u.first_name, u.last_name, u.employee_id, u.category, u.designation, u.department,
                u.gender, u.dob::date, u.joined::date, u.phone, u.email, u.address, u.qualification, u.status,
                now() at time zone 'utc', now() at time zone 'utc'
           from unnest($2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[],
                       $9::text[], $10::text[], $11::text[], $12::text[], $13::text[], $14::text[],
                       $15::text[], $16::text[])
                as u(id, first_name, last_name, employee_id, category, designation, department, gender, dob,
                     joined, phone, email, address, qualification, status)",
    )
    .bind(workspace)
    .bind(&ids)
    .bind(col(|r| r.first_name.clone()))
    .bind(col(|r| r.last_name.clone()))
    .bind(opt(|r| r.employee_id.clone()))
    .bind(col(|r| r.category.to_owned()))
    .bind(col(|r| r.designation.clone()))
    .bind(col(|r| r.department.clone()))
    .bind(opt(|r| r.gender.map(str::to_owned)))
    .bind(opt(|r| r.date_of_birth.clone()))
    .bind(opt(|r| r.joined_on.clone()))
    .bind(col(|r| r.phone.clone()))
    .bind(col(|r| r.email.clone()))
    .bind(col(|r| r.address.clone()))
    .bind(col(|r| r.qualification.clone()))
    .bind(col(|r| r.status.to_owned()))
    .execute(&mut *conn)
    .await;
    match inserted {
        Ok(done) if usize::try_from(done.rows_affected()).ok() == Some(usable.len()) => {}
        Ok(_) => return Err(ApiError::Internal.into()),
        Err(error) if is_unique_violation(&error) => {
            return Err(ApiError::conflict(
                "import-raced",
                "Someone added a staff member with the same employee ID or email while this ran. Try again.",
            )
            .into());
        }
        Err(error) => return Err(error.into()),
    }
    Ok(ids)
}

/// Adds the planned staff and keeps the import in the log, in the caller's transaction.
async fn write(
    conn: &mut PgConnection,
    access: &Access,
    (checksum_of, rows): (&str, usize),
    plan: &Plan,
    repeat: bool,
) -> Result<Vec<String>, AppError> {
    let workspace = &access.workspace_id;
    // Imports of one kind in one institution run one at a time, so the same file sent twice at
    // once is caught: the second finds the first in the log.
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("import:{workspace}:staff"))
        .execute(&mut *conn)
        .await?;
    if !repeat && let Some(earlier) = imported_before(conn, workspace, checksum_of).await? {
        return Err(ApiError::conflict(
            "import-repeated",
            format!(
                "This file was already imported on {} at {} by {}, adding {}. Nothing was added again.",
                earlier.on, earlier.time, earlier.by_name, earlier.created
            ),
        )
        .into());
    }
    let ids = insert_staff(conn, workspace, &plan.usable).await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into data_import (id, workspace_id, kind, checksum, row_count, created, already_there, left_out,
                actor_id, actor_name, created_at)
         values ($2, $3, 'staff', {CHECKSUM}, $4, $5, $6, $7, $8, $9, now() at time zone 'utc')"
    )))
    .bind(checksum_of)
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(i32::try_from(rows).unwrap_or(i32::MAX))
    .bind(i32::try_from(plan.usable.len()).unwrap_or(i32::MAX))
    .bind(i32::try_from(plan.already_there).unwrap_or(i32::MAX))
    .bind(i32::try_from(plan.problems.len()).unwrap_or(i32::MAX))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(ids)
}

/// Add staff from spreadsheet rows, or check them first with `dryRun`.
#[utoipa::path(
    post,
    path = "/v1/staff/import",
    tag = "staff",
    request_body(content = Value, description = "rows: one object of cells per person (at most 2000); dryRun?; repeat?"),
    responses(
        (status = 200, body = StaffImportReport),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The same file was imported before, or someone added the same ID or email meanwhile", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::staff) async fn import_rows(
    State(state): State<AppState>,
    access: Permitted<StaffEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<StaffImportReport>, AppError> {
    let run = input::import_body(&body)?;
    let rows = run.rows.as_array().map_or(&[][..], Vec::as_slice);
    if rows.len() > STAFF_IMPORT_MAX_ROWS {
        return Err(ApiError::invalid(format!(
            "Import at most {STAFF_IMPORT_MAX_ROWS} staff at a time."
        ))
        .into());
    }
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let year: i64 =
        sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
            .fetch_one(&mut *conn)
            .await?;
    let planned = plan(conn, workspace, rows, year).await?;
    let mut report = StaffImportReport {
        dry_run: run.dry_run,
        total: rows.len(),
        valid: planned.usable.len(),
        to_add: planned.usable.len(),
        created: 0,
        already_there: planned.already_there,
        more_errors: planned.problems.len().saturating_sub(ERRORS_SHOWN),
        errors: Vec::new(),
        imported_before: None,
    };
    let checksum_of = serde_json::to_string(&run.rows).unwrap_or_default();
    if run.dry_run {
        report.imported_before = Some(imported_before(conn, workspace, &checksum_of).await?);
    } else if !planned.usable.is_empty() {
        let ids = write(
            conn,
            &access,
            (&checksum_of, rows.len()),
            &planned,
            run.repeat,
        )
        .await?;
        for id in &ids {
            activity::log(
                conn,
                &access,
                &Entry {
                    target_type: "staff",
                    target_id: id,
                    kind: "staff.created",
                    summary: "added the staff member from a spreadsheet".to_owned(),
                    details: serde_json::json!({}),
                },
            )
            .await?;
        }
        report.created = ids.len();
        tx.commit().await?;
    }
    report.errors = planned.problems.into_iter().take(ERRORS_SHOWN).collect();
    Ok(Json(report))
}
