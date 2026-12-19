//! Reimbursement claims: filed, decided and taken back.

use api_contract::ApiError;
use authz::roles::can;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::clean_text;
use domain_finance::payroll::{parse_amount, parse_label};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::payroll::{
    model::{Claims, Reimbursement},
    policy::{PayrollEdit, PayrollView},
    request::input::{self, Body},
    shared::{Person, currency, fit, real_day},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Page, PageBounds, Params, query_object, record_id},
    state::AppState,
};

const PAGE: PageBounds = PageBounds {
    size: 200,
    max: 200,
};
const LABEL_MAX: usize = 120;

#[derive(FromRow)]
struct ClaimRow {
    id: String,
    staff_id: String,
    first_name: String,
    last_name: String,
    date: String,
    label: String,
    amount: i32,
    status: String,
    requested_by_name: String,
    decided_by_name: String,
    decided_at: Option<String>,
    decision_note: String,
}

fn claim_select() -> String {
    format!(
        "select c.id, c.staff_id, m.first_name, m.last_name, c.date::text as date, c.label, c.amount, c.status,
                c.requested_by_name, c.decided_by_name, to_char(c.decided_at, {}) as decided_at, c.decision_note
           from reimbursement c join staff_member m on m.id = c.staff_id",
        crate::payroll::model::ISO
    )
}

impl ClaimRow {
    fn view(self) -> Reimbursement {
        Reimbursement {
            staff_name: domain_finance::payroll::staff_name(&self.first_name, &self.last_name),
            id: self.id,
            staff_id: self.staff_id,
            date: self.date,
            label: self.label,
            amount: self.amount,
            status: self.status,
            requested_by_name: self.requested_by_name,
            decided_by_name: self.decided_by_name,
            decided_at: self.decided_at,
            decision_note: self.decision_note,
        }
    }
}

/// The claims a filter names, newest first. `status` and `staff` narrow the list when given.
pub(in crate::payroll) async fn read(
    conn: &mut PgConnection,
    workspace: &str,
    (status, staff): (Option<&str>, Option<&str>),
    page: Page,
) -> Result<Claims, AppError> {
    let filter = "c.workspace_id = $1 and ($2::text is null or c.status = $2) and ($3::text is null or c.staff_id = $3)";
    let rows: Vec<ClaimRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where {filter} order by c.created_at desc, c.id limit $4 offset $5",
        claim_select()
    )))
    .bind(workspace)
    .bind(status)
    .bind(staff)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from reimbursement c where {filter}"
    )))
    .bind(workspace)
    .bind(status)
    .bind(staff)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Claims {
        currency: currency(conn, workspace).await?,
        total,
        claims: rows.into_iter().map(ClaimRow::view).collect(),
    })
}

/// One claim of this institution.
pub(in crate::payroll) async fn one(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Reimbursement, AppError> {
    let row: Option<ClaimRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where c.workspace_id = $1 and c.id = $2",
        claim_select()
    )))
    .bind(workspace)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(ClaimRow::view)
        .ok_or_else(|| ApiError::not_found("That claim is not on file.").into())
}

/// A page of reimbursement claims, newest first.
#[utoipa::path(
    get,
    path = "/v1/payroll/claims",
    tag = "payroll",
    params(
        ("status" = Option<String>, Query, description = "pending, approved, rejected, paid or all"),
        ("staffId" = Option<String>, Query, description = "One person"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 200"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = Claims),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn list(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
    params: Params,
) -> Result<Json<Claims>, AppError> {
    let query = input::list_query(&query_object(&params))?;
    let page = Page::read(params.get("limit"), params.get("offset"), PAGE);
    let status = query.opt_text("status").filter(|s| *s != "all");
    let staff = query.opt_text("staffId").filter(|s| !s.is_empty());
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(
        read(tx.conn(), &access.workspace_id, (status, staff), page).await?,
    ))
}

/// Files a pending claim for `staff` and answers with the pending ones.
pub(in crate::payroll) async fn file(
    conn: &mut PgConnection,
    access: &Access,
    staff: &str,
    body: &Body,
) -> Result<String, AppError> {
    let workspace = &access.workspace_id;
    let person: Person = crate::payroll::shared::staff_row(conn, workspace, staff).await?;
    real_day(body.text("date"))?;
    let label =
        parse_label(body.text("label"), LABEL_MAX).map_err(|e| ApiError::invalid(e.to_string()))?;
    #[allow(clippy::cast_precision_loss)] // the amount is far below 2^53
    let amount = parse_amount(body.whole("amount").unwrap_or_default() as f64, "the claim")
        .map_err(|e| ApiError::invalid(e.to_string()))?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into reimbursement (id, workspace_id, staff_id, date, label, amount, status, requested_by_id, requested_by_name)
         values ($1, $2, $3, $4::date, $5, $6, 'pending', $7, $8)",
    )
    .bind(&id)
    .bind(workspace)
    .bind(&person.id)
    .bind(body.text("date"))
    .bind(label)
    .bind(fit(amount)?)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(id)
}

/// File a claim on a member of staff's behalf.
#[utoipa::path(
    post,
    path = "/v1/payroll/claims",
    tag = "payroll",
    request_body(content = Value, description = "staffId, date, label, amount (minor units)"),
    responses(
        (status = 201, description = "The pending claims", body = Claims),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such person", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn create(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Claims>), AppError> {
    let body = input::claim_body(&body)?;
    let staff = body.opt_text("staffId").unwrap_or_default();
    if staff.is_empty() {
        return Err(ApiError::invalid("Say who the claim is for.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    file(conn, &access, staff, &body).await?;
    let pending = read(
        conn,
        &access.workspace_id,
        (Some("pending"), None),
        Page::read(None, None, PAGE),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(pending)))
}

#[derive(FromRow)]
struct Held {
    status: String,
    requested_by_id: Option<String>,
}

/// The claim, held for this request, still pending.
async fn held(conn: &mut PgConnection, workspace: &str, id: &str) -> Result<Held, AppError> {
    sqlx::query("select 1 from reimbursement where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found("That claim is not on file."))?;
    let row: Held =
        sqlx::query_as("select status, requested_by_id from reimbursement where id = $1")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    if row.status != "pending" {
        return Err(
            ApiError::conflict("already-decided", "That claim has already been decided.").into(),
        );
    }
    Ok(row)
}

/// Approve or reject a claim; never one's own.
#[utoipa::path(
    post,
    path = "/v1/payroll/claims/{id}/decision",
    tag = "payroll",
    params(("id" = String, Path, description = "The claim")),
    request_body(content = Value, description = "decision: approved or rejected; note?"),
    responses(
        (status = 200, description = "The pending claims", body = Claims),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The person who asked decides it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has been decided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn decide(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<Claims>, AppError> {
    record_id(&id)?;
    let body = input::claim_decision_body(&body)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let row = held(conn, workspace, &id).await?;
    if row.requested_by_id.as_deref() == Some(access.member_id.as_str()) {
        return Err(ApiError::Forbidden(
            "Nobody decides their own claim. Ask someone else to review it.".to_owned(),
        )
        .into());
    }
    sqlx::query(
        "update reimbursement set status = $2, decided_by_id = $3, decided_by_name = $4,
                decided_at = now() at time zone 'utc', decision_note = $5, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(body.text("decision"))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .bind(clean_text(body.text("note"), 300))
    .execute(&mut *conn)
    .await?;
    let pending = read(
        conn,
        workspace,
        (Some("pending"), None),
        Page::read(None, None, PAGE),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(pending))
}

/// Takes a pending claim back by deleting it: the person who asked, or payroll.
pub(in crate::payroll) async fn take_back(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<(), AppError> {
    let workspace = &access.workspace_id;
    let row = held(conn, workspace, id).await?;
    let own = row.requested_by_id.as_deref() == Some(access.member_id.as_str());
    if !own && !can(&access.role, "payroll.edit") {
        return Err(ApiError::Forbidden(
            "Only the person who asked, or payroll, can take a claim back.".to_owned(),
        )
        .into());
    }
    sqlx::query("delete from reimbursement where id = $1 and workspace_id = $2")
        .bind(id)
        .bind(workspace)
        .execute(conn)
        .await?;
    Ok(())
}

/// Take a pending claim back.
#[utoipa::path(
    post,
    path = "/v1/payroll/claims/{id}/cancel",
    tag = "payroll",
    params(("id" = String, Path, description = "The claim")),
    responses(
        (status = 200, description = "The claims", body = Claims),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has been decided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path(id): Path<String>,
) -> Result<Json<Claims>, AppError> {
    record_id(&id)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    take_back(conn, &access, &id).await?;
    let all = read(conn, workspace, (None, None), Page::read(None, None, PAGE)).await?;
    tx.commit().await?;
    Ok(Json(all))
}
