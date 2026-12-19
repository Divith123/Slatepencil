//! Lines added to a payslip by hand, while the run is still a draft.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_finance::payroll::{LineKind, parse_label, totals};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::payroll::{
    model::PayRunDetail, pay_run::run_read, policy::PayrollEdit, request::input, shared::fit,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    state::AppState,
};

const LINE_MAX: usize = 60;

/// The run, held for this request, and still a draft.
///
/// # Errors
///
/// 404 for a run that is not here; 409 once it is past the draft.
pub(in crate::payroll) async fn hold_draft(
    conn: &mut PgConnection,
    workspace: &str,
    run: &str,
) -> Result<(), AppError> {
    let status: String = sqlx::query_scalar(
        "select status from pay_run where id = $1 and workspace_id = $2 for update",
    )
    .bind(run)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That pay run is not on file."))?;
    if status != "draft" {
        return Err(
            ApiError::conflict("run-not-draft", "Only a draft run can still be changed.").into(),
        );
    }
    Ok(())
}

/// Adds up the rows of a payslip again after one was added or taken away.
async fn retotal(conn: &mut PgConnection, slip: &str) -> Result<(), AppError> {
    let rows: Vec<(String, i32)> =
        sqlx::query_as("select kind, amount from payslip_line where slip_id = $1")
            .bind(slip)
            .fetch_all(&mut *conn)
            .await?;
    let sum = totals(rows.iter().map(|(kind, amount)| {
        (
            if kind == "earning" {
                LineKind::Earning
            } else {
                LineKind::Deduction
            },
            i64::from(*amount),
        )
    }));
    sqlx::query(
        "update payslip set gross = $2, deductions = $3, net = $4, updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(slip)
    .bind(fit(sum.gross)?)
    .bind(fit(sum.deductions)?)
    .bind(fit(sum.net)?)
    .execute(conn)
    .await?;
    Ok(())
}

/// Add a line to one payslip by hand, while the run is a draft.
#[utoipa::path(
    post,
    path = "/v1/payroll/runs/{id}/lines",
    tag = "payroll",
    params(("id" = String, Path, description = "The run")),
    request_body(content = Value, description = "slipId, kind: earning or deduction, label, amount (minor units)"),
    responses(
        (status = 200, body = PayRunDetail),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such run, or the payslip is not in it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The run is past the draft", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn add(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<PayRunDetail>, AppError> {
    record_id(&id)?;
    let body = input::line_body(&body)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    hold_draft(conn, workspace, &id).await?;
    let slip: String = sqlx::query_scalar("select id from payslip where id = $1 and run_id = $2")
        .bind(body.text("slipId"))
        .bind(&id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found("That payslip is not part of this run."))?;
    let label =
        parse_label(body.text("label"), LINE_MAX).map_err(|e| ApiError::invalid(e.to_string()))?;
    sqlx::query(
        "insert into payslip_line (id, workspace_id, slip_id, kind, label, amount, added_by_id, added_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(&slip)
    .bind(body.text("kind"))
    .bind(label)
    .bind(fit(body.whole("amount").unwrap_or_default())?)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    retotal(conn, &slip).await?;
    let detail = run_read::detail(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok(Json(detail))
}

/// Take a hand-added line back, while the run is a draft.
#[utoipa::path(
    delete,
    path = "/v1/payroll/runs/{id}/lines/{lineId}",
    tag = "payroll",
    params(
        ("id" = String, Path, description = "The run"),
        ("lineId" = String, Path, description = "The line"),
    ),
    responses(
        (status = 200, body = PayRunDetail),
        (status = 400, description = "The line was not added by hand", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such run, line or payslip", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The run is past the draft", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn remove(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    Path((id, line_id)): Path<(String, String)>,
) -> Result<Json<PayRunDetail>, AppError> {
    record_id(&id)?;
    record_id(&line_id)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    hold_draft(conn, workspace, &id).await?;
    let line: (String, Option<String>) = sqlx::query_as(
        "select slip_id, added_by_id from payslip_line where id = $1 and workspace_id = $2",
    )
    .bind(&line_id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That line is not on the payslip."))?;
    if line.1.is_none() {
        return Err(ApiError::invalid("Only a line added by hand can be taken back.").into());
    }
    let slip: String = sqlx::query_scalar("select id from payslip where id = $1 and run_id = $2")
        .bind(&line.0)
        .bind(&id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found("That payslip is not part of this run."))?;
    sqlx::query("delete from payslip_line where id = $1")
        .bind(&line_id)
        .execute(&mut *conn)
        .await?;
    retotal(conn, &slip).await?;
    let detail = run_read::detail(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok(Json(detail))
}
