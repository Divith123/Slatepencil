//! What a member of staff sees of their own pay and leave: the leave asks and what is left of each
//! kind, the payslips of posted runs and their claims. Every route finds the person from the
//! signed-in account's own address, so nobody reads another's pay.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_finance::payroll::staff_name;
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};

use crate::payroll::{
    leave::leave_read,
    leave::leave_requests::{self, NewRequest},
    model::{MyPayroll, Myself, Payslip, PayslipLine, Reimbursement},
    pay::claims,
    request::input,
    shared::{currency, own_staff},
};
use crate::{
    error::AppError,
    extract::{access::Access, kinds::Staff},
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// How many of each list the summary carries.
const LIST_MAX: i64 = 20;

/// The payslips of posted runs only: a draft is nobody's reading yet.
async fn payslips(
    conn: &mut PgConnection,
    workspace: &str,
    staff: &str,
) -> Result<Vec<Payslip>, sqlx::Error> {
    #[derive(FromRow)]
    struct Row {
        id: String,
        run_id: String,
        gross: i32,
        deductions: i32,
        net: i32,
        year: i32,
        month: i32,
    }
    #[derive(FromRow)]
    struct Line {
        slip_id: String,
        #[sqlx(flatten)]
        line: PayslipLine,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "select s.id, s.run_id, s.gross, s.deductions, s.net, r.year, r.month
           from payslip s join pay_run r on r.id = s.run_id
          where s.workspace_id = $1 and s.staff_id = $2 and r.status = 'posted'
          order by r.year desc, r.month desc, s.id limit 12",
    )
    .bind(workspace)
    .bind(staff)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let lines: Vec<Line> = sqlx::query_as(
        "select slip_id, id, kind, label, amount, added_by_name from payslip_line
          where slip_id = any($1) order by kind, label, id",
    )
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Payslip {
            lines: lines
                .iter()
                .filter(|l| l.slip_id == row.id)
                .map(|l| l.line.clone())
                .collect(),
            id: row.id,
            run_id: row.run_id,
            staff_id: staff.to_owned(),
            staff_name: String::new(),
            year: row.year,
            month: row.month,
            status: "posted".to_owned(),
            gross: row.gross,
            deductions: row.deductions,
            net: row.net,
        })
        .collect())
}

/// The whole self-service page in one read.
async fn summary(conn: &mut PgConnection, access: &Access) -> Result<MyPayroll, AppError> {
    let workspace = &access.workspace_id;
    let today = workspace_now::today(conn, workspace).await?;
    let year: i64 = today
        .get(..4)
        .and_then(|y| y.parse().ok())
        .unwrap_or_default();
    let currency = currency(conn, workspace).await?;
    let Some(person) = own_staff(conn, access).await? else {
        return Ok(MyPayroll {
            currency,
            today,
            staff: None,
            year,
            balances: Vec::new(),
            requests: Vec::new(),
            payslips: Vec::new(),
            claims: Vec::new(),
        });
    };
    let balances = leave_read::balances(conn, workspace, &person.id, year).await?;
    let requests = leave_read::requests(
        conn,
        "r.workspace_id = $1 and r.staff_id = $2",
        &[workspace, &person.id],
        LIST_MAX,
        0,
    )
    .await?;
    let payslips = payslips(conn, workspace, &person.id).await?;
    let mut mine = claims::read(
        conn,
        workspace,
        (None, Some(&person.id)),
        crate::http::Page {
            limit: LIST_MAX,
            offset: 0,
        },
    )
    .await?
    .claims;
    for claim in &mut mine {
        claim.staff_name.clear();
    }
    Ok(MyPayroll {
        currency,
        today,
        staff: Some(Myself {
            name: staff_name(&person.name(), ""),
            id: person.id,
        }),
        year,
        balances,
        requests,
        payslips,
        claims: mine,
    })
}

async fn own(
    conn: &mut PgConnection,
    access: &Access,
) -> Result<crate::payroll::shared::Person, AppError> {
    own_staff(conn, access)
        .await?
        .ok_or_else(|| ApiError::not_found("You are not on the staff list yet.").into())
}

/// Your leave, your payslips and your claims, and nobody else's.
#[utoipa::path(
    get,
    path = "/v1/payroll/my/summary",
    tag = "payroll",
    responses(
        (status = 200, body = MyPayroll),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn view(
    State(state): State<AppState>,
    access: Staff,
) -> Result<Json<MyPayroll>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(summary(tx.conn(), &access).await?))
}

/// Ask for time away for yourself.
#[utoipa::path(
    post,
    path = "/v1/payroll/my/leave",
    tag = "payroll",
    request_body(content = Value, description = "typeId, from, to; reason?"),
    responses(
        (status = 201, body = MyPayroll),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "You are not on the staff list, or no such kind of leave", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "An approved leave already covers a day of it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn leave(
    State(state): State<AppState>,
    access: Staff,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<MyPayroll>), AppError> {
    let body = input::my_leave_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let person = own(conn, &access).await?;
    leave_requests::file(conn, &access, &NewRequest::of(&body, &person.id)).await?;
    let page = summary(conn, &access).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(page)))
}

/// Take one of your own pending asks back.
#[utoipa::path(
    post,
    path = "/v1/payroll/my/leave/{id}/cancel",
    tag = "payroll",
    params(("id" = String, Path, description = "The ask")),
    responses(
        (status = 200, body = MyPayroll),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "It is not yours", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has been decided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn cancel_leave(
    State(state): State<AppState>,
    access: Staff,
    Path(id): Path<String>,
) -> Result<Json<MyPayroll>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let person = own(conn, &access).await?;
    let request = leave_read::request(conn, &access.workspace_id, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("That leave request is not on file."))?;
    if request.staff_id != person.id {
        return Err(ApiError::Forbidden("That leave request is not yours.".to_owned()).into());
    }
    leave_requests::take_back(conn, &access, &id).await?;
    let page = summary(conn, &access).await?;
    tx.commit().await?;
    Ok(Json(page))
}

/// File a claim of your own.
#[utoipa::path(
    post,
    path = "/v1/payroll/my/claims",
    tag = "payroll",
    request_body(content = Value, description = "date, label, amount (minor units)"),
    responses(
        (status = 201, body = MyPayroll),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "You are not on the staff list", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn claim(
    State(state): State<AppState>,
    access: Staff,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<MyPayroll>), AppError> {
    let body = input::claim_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let person = own(conn, &access).await?;
    claims::file(conn, &access, &person.id, &body).await?;
    let page = summary(conn, &access).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(page)))
}

/// Take one of your own pending claims back.
#[utoipa::path(
    post,
    path = "/v1/payroll/my/claims/{id}/cancel",
    tag = "payroll",
    params(("id" = String, Path, description = "The claim")),
    responses(
        (status = 200, body = MyPayroll),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "It is not yours", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It has been decided", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn cancel_claim(
    State(state): State<AppState>,
    access: Staff,
    Path(id): Path<String>,
) -> Result<Json<MyPayroll>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let person = own(conn, &access).await?;
    let claim: Reimbursement = claims::one(conn, &access.workspace_id, &id).await?;
    if claim.staff_id != person.id {
        return Err(ApiError::Forbidden("That claim is not yours.".to_owned()).into());
    }
    claims::take_back(conn, &access, &id).await?;
    let page = summary(conn, &access).await?;
    tx.commit().await?;
    Ok(Json(page))
}
