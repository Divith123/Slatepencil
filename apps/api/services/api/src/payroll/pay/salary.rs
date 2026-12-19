//! Salary versions: what each person is paid now, every version of one person's pay, and a new
//! version from a day on. A version a payslip named is never rewritten.

use std::collections::HashMap;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::{clean_text, escape_braces};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::payroll::{
    model::{CurrentSalary, Salaries, SalaryComponent, SalaryStructure, SalaryVersions},
    policy::{PayrollEdit, PayrollView},
    request::input,
    shared::{Person, currency, fit, real_day, staff_row},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// One version as it lies in the database.
#[derive(FromRow)]
pub(in crate::payroll) struct VersionRow {
    pub(in crate::payroll) id: String,
    pub(in crate::payroll) staff_id: String,
    pub(in crate::payroll) effective_from: String,
    pub(in crate::payroll) basic_amount: i32,
    pub(in crate::payroll) bank_name: String,
    pub(in crate::payroll) bank_account: String,
    pub(in crate::payroll) actor_name: String,
}

const VERSION_COLUMNS: &str = "id, staff_id, effective_from::text as effective_from, basic_amount, bank_name, bank_account, actor_name";

/// The lines of the versions named, by version.
pub(in crate::payroll) async fn components_of(
    conn: &mut PgConnection,
    ids: &[String],
) -> Result<HashMap<String, Vec<SalaryComponent>>, sqlx::Error> {
    let rows: Vec<(String, String, String, i32)> = sqlx::query_as(
        "select structure_id, kind, label, amount from salary_component
          where structure_id = any($1) order by label, kind, id",
    )
    .bind(ids)
    .fetch_all(conn)
    .await?;
    let mut by_version: HashMap<String, Vec<SalaryComponent>> = HashMap::new();
    for (version, kind, label, amount) in rows {
        by_version
            .entry(version)
            .or_default()
            .push(SalaryComponent {
                kind,
                label,
                amount,
            });
    }
    Ok(by_version)
}

fn structure(row: VersionRow, name: &str, components: Vec<SalaryComponent>) -> SalaryStructure {
    SalaryStructure {
        components,
        id: row.id,
        staff_id: row.staff_id,
        staff_name: name.to_owned(),
        effective_from: row.effective_from,
        basic_amount: row.basic_amount,
        bank_name: row.bank_name,
        bank_account: row.bank_account,
        defined_by_name: row.actor_name,
    }
}

/// The salary version that pays on a day, per member of staff: the latest one that starts on or
/// before it. A person with no version yet is left out, so a pay run never invents a pay.
pub(in crate::payroll) async fn active_at(
    conn: &mut PgConnection,
    workspace: &str,
    on: &str,
) -> Result<HashMap<String, (VersionRow, Vec<SalaryComponent>)>, sqlx::Error> {
    let rows: Vec<VersionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {VERSION_COLUMNS} from salary_structure
          where workspace_id = $1 and effective_from <= $2::date order by effective_from, id"
    )))
    .bind(workspace)
    .bind(on)
    .fetch_all(&mut *conn)
    .await?;
    let mut latest: HashMap<String, VersionRow> = HashMap::new();
    for row in rows {
        latest.insert(row.staff_id.clone(), row);
    }
    let ids: Vec<String> = latest.values().map(|r| r.id.clone()).collect();
    let mut components = components_of(conn, &ids).await?;
    Ok(latest
        .into_iter()
        .map(|(staff, row)| {
            let lines = components.remove(&row.id).unwrap_or_default();
            (staff, (row, lines))
        })
        .collect())
}

/// What each member of staff is paid now, with how many versions came before.
async fn current(conn: &mut PgConnection, workspace: &str) -> Result<Salaries, AppError> {
    let today = workspace_now::today(conn, workspace).await?;
    let people: Vec<Person> = sqlx::query_as(
        "select id, first_name, last_name from staff_member
          where workspace_id = $1 and status <> 'left' order by first_name, last_name, id",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?;
    let mut active = active_at(conn, workspace, &today).await?;
    let counts: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "select staff_id, count(distinct id) from salary_structure where workspace_id = $1 group by staff_id",
    )
    .bind(workspace)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let currency = currency(conn, workspace).await?;
    let staff = people
        .iter()
        .map(|person| {
            let name = person.name();
            let version = active
                .remove(&person.id)
                .map(|(row, lines)| structure(row, &name, lines));
            CurrentSalary {
                staff_id: person.id.clone(),
                versions: counts.get(&person.id).copied().unwrap_or(0),
                structure: version,
                staff_name: name,
            }
        })
        .collect();
    Ok(Salaries { currency, staff })
}

/// What each member of staff is paid now.
#[utoipa::path(
    get,
    path = "/v1/payroll/structures",
    tag = "payroll",
    responses(
        (status = 200, body = Salaries),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn list(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
) -> Result<Json<Salaries>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(current(tx.conn(), &access.workspace_id).await?))
}

/// Every version of one person's pay, oldest first.
#[utoipa::path(
    get,
    path = "/v1/payroll/structures/{staffId}",
    tag = "payroll",
    params(("staffId" = String, Path, description = "The person")),
    responses(
        (status = 200, body = SalaryVersions),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn versions(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
    Path(staff_id): Path<String>,
) -> Result<Json<SalaryVersions>, AppError> {
    record_id(&staff_id)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let person = staff_row(conn, workspace, &staff_id).await?;
    let rows: Vec<VersionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {VERSION_COLUMNS} from salary_structure
          where workspace_id = $1 and staff_id = $2 order by effective_from, id"
    )))
    .bind(workspace)
    .bind(&person.id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut components = components_of(conn, &ids).await?;
    let name = person.name();
    let versions = rows
        .into_iter()
        .map(|row| {
            let lines = components.remove(&row.id).unwrap_or_default();
            structure(row, &name, lines)
        })
        .collect();
    let currency = currency(conn, workspace).await?;
    Ok(Json(SalaryVersions { currency, versions }))
}

/// Start a new version of one person's pay from a day on.
#[utoipa::path(
    post,
    path = "/v1/payroll/structures",
    tag = "payroll",
    request_body(content = Value, description = "staffId, effectiveFrom, basicAmount; bankName?, bankAccount?, components?: [{ kind: allowance or deduction, label, amount }]"),
    responses(
        (status = 201, body = Salaries),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A version already starts that day", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn create(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Salaries>), AppError> {
    let body = input::structure_body(&body)?;
    let components = body.entries("components")?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let person = staff_row(conn, workspace, body.text("staffId")).await?;
    let day = body.text("effectiveFrom");
    real_day(day)?;
    let basic = fit(body.whole("basicAmount").unwrap_or_default())?;
    let version = Uuid::new_v4().to_string();
    let inserted = sqlx::query(
        "insert into salary_structure (id, workspace_id, staff_id, effective_from, basic_amount, bank_name, bank_account, actor_id, actor_name)
         values ($1, $2, $3, $4::date, $5, $6, $7, $8, $9)",
    )
    .bind(&version)
    .bind(workspace)
    .bind(&person.id)
    .bind(day)
    .bind(basic)
    .bind(clean_text(body.text("bankName"), 80))
    .bind(clean_text(body.text("bankAccount"), 40))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "version-exists",
                format!(
                    "A version of this pay already starts on {}.",
                    escape_braces(day)
                ),
            )
            .into()
        } else {
            error.into()
        });
    }
    for line in &components {
        sqlx::query(
            "insert into salary_component (id, workspace_id, structure_id, kind, label, amount) values ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace)
        .bind(&version)
        .bind(line.text("kind"))
        .bind(clean_text(line.text("label"), 60))
        .bind(fit(line.whole("amount").unwrap_or_default())?)
        .execute(&mut *conn)
        .await?;
    }
    let salaries = current(conn, workspace).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(salaries)))
}
