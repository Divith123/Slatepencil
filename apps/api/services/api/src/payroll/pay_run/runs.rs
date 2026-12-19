//! Pay runs: listed, read, prepared as a draft and deleted while a draft.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use domain_finance::payroll::{PayPeriod, parse_period};
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::payroll::{
    model::{PayRunDetail, PayRuns},
    pay_run::replay,
    pay_run::run_draft,
    pay_run::run_read,
    policy::{PayrollDelete, PayrollEdit, PayrollView},
    request::input,
    shared::currency,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, Page, PageBounds, Params, query_object, record_id},
    shared::activity::{self, Entry},
    state::AppState,
};

const PAGE: PageBounds = PageBounds { size: 60, max: 60 };

async fn runs_page(
    conn: &mut PgConnection,
    workspace: &str,
    page: Page,
) -> Result<PayRuns, AppError> {
    let (runs, total) = run_read::page(conn, workspace, page.limit, page.offset).await?;
    let currency = currency(conn, workspace).await?;
    Ok(PayRuns {
        currency,
        total,
        runs,
    })
}

/// A page of pay runs, newest period first.
#[utoipa::path(
    get,
    path = "/v1/payroll/runs",
    tag = "payroll",
    params(
        ("limit" = Option<i64>, Query, description = "1 to 200, at most 60 are returned; default 60"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = PayRuns),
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
) -> Result<Json<PayRuns>, AppError> {
    input::list_query(&query_object(&params))?;
    let page = Page::read(params.get("limit"), params.get("offset"), PAGE);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(
        runs_page(tx.conn(), &access.workspace_id, page).await?,
    ))
}

/// One run in full, with every payslip.
#[utoipa::path(
    get,
    path = "/v1/payroll/runs/{id}",
    tag = "payroll",
    params(("id" = String, Path, description = "The run")),
    responses(
        (status = 200, body = PayRunDetail),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn one(
    State(state): State<AppState>,
    access: Permitted<PayrollView>,
    Path(id): Path<String>,
) -> Result<Json<PayRunDetail>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    Ok(Json(
        run_read::detail(tx.conn(), &access.workspace_id, &id).await?,
    ))
}

/// The period a body names.
fn period_of(body: &input::Body) -> Result<PayPeriod, ApiError> {
    #[allow(clippy::cast_precision_loss)] // a year and a month are small
    let number = |name: &str| body.whole(name).map(|n| n as f64);
    parse_period(number("year"), number("month")).map_err(|e| ApiError::invalid(e.to_string()))
}

/// Prepare a month's pay as a draft.
///
/// Send an `Idempotency-Key` header so a retry after a timeout returns the run it already
/// prepared (200 with `Idempotent-Replay: true`) instead of answering that the month exists.
#[utoipa::path(
    post,
    path = "/v1/payroll/runs",
    tag = "payroll",
    params(("Idempotency-Key" = Option<String>, Header, description = "8 to 64 of A-Z a-z 0-9 . _ : -")),
    request_body(content = Value, description = "year (2000 to 2100), month (1 to 12)"),
    responses(
        (status = 201, body = PayRunDetail),
        (status = 200, description = "A retry of a send that had been answered", body = PayRunDetail),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The month has a run already, or the key was used for another request", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn prepare(
    State(state): State<AppState>,
    access: Permitted<PayrollEdit>,
    headers: HeaderMap,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let body = input::run_body(&body)?;
    let period = period_of(&body)?;
    let attempt = replay::attempt(
        &headers,
        "payroll.run.prepare",
        &json!({"year": period.year(), "month": period.month()}),
    )?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    if let Some(attempt) = &attempt
        && let Some(run) = replay::earlier(conn, workspace, attempt).await?
    {
        return Ok(replay::replayed(
            run_read::detail(conn, workspace, &run).await?,
        ));
    }
    let id = Uuid::new_v4().to_string();
    let inserted = sqlx::query(
        "insert into pay_run (id, workspace_id, year, month, status, prepared_by_id, prepared_by_name)
         values ($1, $2, $3, $4, 'draft', $5, $6)",
    )
    .bind(&id)
    .bind(workspace)
    .bind(i32::try_from(period.year()).unwrap_or_default())
    .bind(i32::try_from(period.month()).unwrap_or_default())
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "run-exists",
                format!("The pay run for {} already exists.", period.label()),
            )
            .into()
        } else {
            error.into()
        });
    }
    run_draft::write(conn, workspace, &id, &period).await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "pay_run",
            target_id: &id,
            kind: "payroll.run.prepared",
            summary: format!("prepared the pay run for {}", period.label()),
            details: json!({"year": period.year(), "month": period.month(), "to": "draft"}),
        },
    )
    .await?;
    if let Some(attempt) = &attempt {
        replay::remember(conn, workspace, attempt, &id).await?;
    }
    let detail = run_read::detail(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(detail)).into_response())
}

/// Delete a draft run.
#[utoipa::path(
    delete,
    path = "/v1/payroll/runs/{id}",
    tag = "payroll",
    params(("id" = String, Path, description = "The run")),
    responses(
        (status = 200, body = PayRuns),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Only a draft run can be deleted", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::payroll) async fn remove(
    State(state): State<AppState>,
    access: Permitted<PayrollDelete>,
    Path(id): Path<String>,
) -> Result<Json<PayRuns>, AppError> {
    record_id(&id)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let status: String = sqlx::query_scalar(
        "select status from pay_run where id = $1 and workspace_id = $2 for update",
    )
    .bind(&id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found("That pay run is not on file."))?;
    if status != "draft" {
        return Err(ApiError::conflict("run-not-draft", "Only a draft run can be deleted.").into());
    }
    sqlx::query("delete from pay_run where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(workspace)
        .execute(&mut *conn)
        .await?;
    let runs = runs_page(conn, workspace, Page::read(None, None, PAGE)).await?;
    tx.commit().await?;
    Ok(Json(runs))
}
