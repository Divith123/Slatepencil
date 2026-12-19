//! The schemes an institution offers. A scheme can be reworded and re-funded at any time, but what it
//! gives, which charges it touches and the days it covers are fixed once an award is in force,
//! since those awards were worked out under them.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_finance::scholarships::Kind;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::scholarships::{
    awarding::application::awarded_by_scheme,
    input,
    model::{Scheme, find_scheme, scheme_columns},
    offer::scheme_input::{scheme_input, terms_changed},
    policy::{ScholarshipsDelete, ScholarshipsEdit, ScholarshipsView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{JsonBody, Params, query_object, record_id},
    state::AppState,
};

const NAME_TAKEN: &str = "There is already a scholarship with that name.";

/// A scheme wrapped as the legacy API wrapped it.
#[derive(Debug, Serialize, ToSchema)]
pub struct SchemeEnvelope {
    /// The scheme.
    pub scheme: Scheme,
}

/// The schemes on offer.
#[derive(Debug, Serialize, ToSchema)]
pub struct SchemeList {
    /// By name.
    pub schemes: Vec<Scheme>,
}

async fn read_scheme(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<Scheme, AppError> {
    let row: Option<Scheme> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from scholarship_scheme s where s.id = $1 and s.workspace_id = $2",
        scheme_columns()
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    row.map(Scheme::with_budget_left)
        .ok_or_else(|| ApiError::not_found("That scholarship was not found.").into())
}

/// The scholarships on offer, with what each has awarded.
#[utoipa::path(
    get,
    path = "/v1/scholarships/schemes",
    tag = "scholarships",
    params(("status" = Option<String>, Query, description = "open or closed")),
    responses(
        (status = 200, body = SchemeList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn list(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsView>,
    params: Params,
) -> Result<Json<SchemeList>, AppError> {
    let query = input::schemes_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let rows: Vec<Scheme> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from scholarship_scheme s
          where s.workspace_id = $1 and ($2::text is null or s.status = $2)
          order by lower(s.name), s.id",
        scheme_columns()
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(SchemeList {
        schemes: rows.into_iter().map(Scheme::with_budget_left).collect(),
    }))
}

/// One scholarship.
#[utoipa::path(
    get,
    path = "/v1/scholarships/schemes/{id}",
    tag = "scholarships",
    params(("id" = String, Path, description = "The scheme")),
    responses(
        (status = 200, body = SchemeEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn one(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsView>,
    Path(id): Path<String>,
) -> Result<Json<SchemeEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let scheme = read_scheme(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(SchemeEnvelope { scheme }))
}

/// Offer a scholarship.
#[utoipa::path(
    post,
    path = "/v1/scholarships/schemes",
    tag = "scholarships",
    request_body(content = Value, description = "name, description, funder, eligibility, kind (percent|fixed), value, chargeNames, validFrom, validTo, budget?, seats?"),
    responses(
        (status = 201, body = SchemeEnvelope),
        (status = 400, description = "What is wrong with the scheme, in words", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A scholarship with that name exists", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn create(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<SchemeEnvelope>), AppError> {
    let scheme_input = scheme_input(&input::scheme_body(&body)?)?;
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let written = sqlx::query(
        "insert into scholarship_scheme (id, workspace_id, name, description, funder, eligibility, kind, value,
                charge_names, valid_from, valid_to, budget, seats, created_by_id, created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::date, $11::date, $12, $13, $14, $15,
                 now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&scheme_input.name)
    .bind(&scheme_input.description)
    .bind(&scheme_input.funder)
    .bind(&scheme_input.eligibility)
    .bind(if scheme_input.kind == Kind::Fixed { "fixed" } else { "percent" })
    .bind(scheme_input.value)
    .bind(&scheme_input.charge_names)
    .bind(&scheme_input.valid_from)
    .bind(&scheme_input.valid_to)
    .bind(scheme_input.budget)
    .bind(scheme_input.seats.and_then(|s| i32::try_from(s).ok()))
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = written {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict("name-taken", NAME_TAKEN).into()
        } else {
            error.into()
        });
    }
    let scheme = read_scheme(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(SchemeEnvelope { scheme })))
}

/// Change a scholarship. What it gives, which charges it touches and the days it covers cannot
/// change once an award is in force.
#[utoipa::path(
    put,
    path = "/v1/scholarships/schemes/{id}",
    tag = "scholarships",
    params(("id" = String, Path, description = "The scheme")),
    request_body(content = Value, description = "The whole scheme, as when it is offered"),
    responses(
        (status = 200, body = SchemeEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Awards are in force under the old terms, the budget or seats would be below what is used, or the name is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn update(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<SchemeEnvelope>, AppError> {
    record_id(&id)?;
    let next = scheme_input(&input::scheme_body(&body)?)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = find_scheme(conn, &access.workspace_id, &id, true).await?;
    let approved: i64 = sqlx::query_scalar(
        "select count(*) from scholarship_award where scheme_id = $1 and status = 'approved'",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    let awarded = awarded_by_scheme(conn, &id).await?;
    if approved > 0 && terms_changed(&current, &next) {
        return Err(ApiError::conflict(
            "terms-fixed",
            "Awards are in force under this scheme, so what it gives, which charges it touches and the days it covers cannot change. Close it and start another.",
        )
        .into());
    }
    if next.budget.is_some_and(|budget| budget < awarded) {
        return Err(ApiError::conflict(
            "budget-below-awarded",
            "The budget cannot be less than what its awards already take off.",
        )
        .into());
    }
    if next.seats.is_some_and(|seats| seats < approved) {
        return Err(ApiError::conflict(
            "seats-below-awarded",
            "There are more awards in force than that.",
        )
        .into());
    }
    let written = sqlx::query(
        "update scholarship_scheme set name = $2, description = $3, funder = $4, eligibility = $5, kind = $6,
                value = $7, charge_names = $8, valid_from = $9::date, valid_to = $10::date, budget = $11, seats = $12,
                updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .bind(&next.name)
    .bind(&next.description)
    .bind(&next.funder)
    .bind(&next.eligibility)
    .bind(if next.kind == Kind::Fixed { "fixed" } else { "percent" })
    .bind(next.value)
    .bind(&next.charge_names)
    .bind(&next.valid_from)
    .bind(&next.valid_to)
    .bind(next.budget)
    .bind(next.seats.and_then(|s| i32::try_from(s).ok()))
    .execute(&mut *conn)
    .await;
    if let Err(error) = written {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict("name-taken", NAME_TAKEN).into()
        } else {
            error.into()
        });
    }
    let scheme = read_scheme(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(SchemeEnvelope { scheme }))
}

async fn set_status(
    state: &AppState,
    access: &crate::extract::access::Access,
    id: &str,
    status: &str,
) -> Result<Json<SchemeEnvelope>, AppError> {
    record_id(id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    find_scheme(conn, &access.workspace_id, id, false).await?;
    sqlx::query(
        "update scholarship_scheme set status = $3, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(status)
    .execute(&mut *conn)
    .await?;
    let scheme = read_scheme(conn, &access.workspace_id, id).await?;
    tx.commit().await?;
    Ok(Json(SchemeEnvelope { scheme }))
}

/// Stop taking applications; the awards made carry on.
#[utoipa::path(
    post,
    path = "/v1/scholarships/schemes/{id}/close",
    tag = "scholarships",
    params(("id" = String, Path, description = "The scheme")),
    responses(
        (status = 200, body = SchemeEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn close(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsDelete>,
    Path(id): Path<String>,
) -> Result<Json<SchemeEnvelope>, AppError> {
    set_status(&state, &access, &id, "closed").await
}

/// Take applications again.
#[utoipa::path(
    post,
    path = "/v1/scholarships/schemes/{id}/reopen",
    tag = "scholarships",
    params(("id" = String, Path, description = "The scheme")),
    responses(
        (status = 200, body = SchemeEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn reopen(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsDelete>,
    Path(id): Path<String>,
) -> Result<Json<SchemeEnvelope>, AppError> {
    set_status(&state, &access, &id, "open").await
}

/// Remove a scholarship nobody applied to. Once there is an application it is kept: close it.
#[utoipa::path(
    delete,
    path = "/v1/scholarships/schemes/{id}",
    tag = "scholarships",
    params(("id" = String, Path, description = "The scheme")),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Applications were made to it", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn remove(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsDelete>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    find_scheme(conn, &access.workspace_id, &id, true).await?;
    let any: bool =
        sqlx::query_scalar("select exists (select 1 from scholarship_award where scheme_id = $1)")
            .bind(&id)
            .fetch_one(&mut *conn)
            .await?;
    if any {
        return Err(ApiError::conflict(
            "scheme-in-use",
            "Applications were made to this scheme, so it is kept. Close it instead.",
        )
        .into());
    }
    sqlx::query("delete from scholarship_scheme where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
