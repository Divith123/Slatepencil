//! What staff do with a request: hand it over, decide or resolve it, open it again, escalate it,
//! comment on it, withdraw their own, or remove it. Every change writes its line on the timeline in
//! the same transaction, so the history is never missing a step.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::requests::{
    access::routing::abilities_of,
    handling::leave::unmark_leave,
    input,
    list::team,
    model::{self, RequestEnvelope, RequestRow},
    policy::{RequestsDelete, RequestsEdit},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// A request this person can see, held for this transaction.
pub(in crate::requests) async fn seen(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<RequestRow, AppError> {
    model::lock(conn, &access.workspace_id, id).await?;
    model::find(conn, access, id).await
}

/// A request this person can see and may handle.
pub(in crate::requests) async fn handled(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<RequestRow, AppError> {
    let row = seen(conn, access, id).await?;
    let can = abilities_of(
        access,
        &row.r#type,
        &row.status,
        row.assignee_id.as_deref(),
        row.raised_by_member_id.as_deref(),
    );
    if !can.handle {
        return Err(ApiError::Forbidden(
            "This request is decided by someone else. Escalate it if it is stuck.".to_owned(),
        )
        .into());
    }
    Ok(row)
}

/// One line on the timeline of a request.
pub(in crate::requests) async fn note(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    kind: &str,
    body: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into service_request_update (id, workspace_id, request_id, kind, body, author_name, created_at)
         values ($1, $2, $3, $4, $5, $6, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(id)
    .bind(kind)
    .bind(body)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::requests) async fn finish(
    access: &Access,
    mut tx: TenantTx,
    id: &str,
) -> Result<Json<RequestEnvelope>, AppError> {
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let request = model::detail(conn, access, id, &today).await?;
    tx.commit().await?;
    Ok(Json(RequestEnvelope { request }))
}

/// Hand a request to someone on the team, or back to the queue.
#[utoipa::path(
    patch,
    path = "/v1/requests/{id}/assignee",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "memberId: a member of the team, or null for the queue"),
    responses(
        (status = 200, body = RequestEnvelope),
        (status = 400, description = "They do not handle requests", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Decided by someone else", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn assign(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<RequestEnvelope>, AppError> {
    record_id(&id)?;
    let member = input::assign_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = handled(conn, &access, &id).await?;
    let chosen = match &member {
        None => None,
        Some(member) => {
            let (found_id, name, role) = team(conn, &access.workspace_id, Some(member))
                .await?
                .into_iter()
                .next()
                .ok_or_else(|| ApiError::not_found("That person is not on your team."))?;
            if !authz::roles::can(&role, "requests.edit") {
                return Err(ApiError::invalid(format!(
                    "{} does not handle requests.",
                    escape_braces(&name)
                ))
                .into());
            }
            Some((found_id, name))
        }
    };
    let status = if chosen.is_some() && row.status == "open" {
        "in-progress"
    } else {
        row.status.as_str()
    };
    sqlx::query(
        "update service_request set assignee_id = $2, assignee_name = $3, status = $4,
            updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .bind(chosen.as_ref().map(|c| c.0.as_str()))
    .bind(chosen.as_ref().map_or("", |c| c.1.as_str()))
    .bind(status)
    .execute(&mut *conn)
    .await?;
    note(
        conn,
        &access,
        &id,
        "assigned",
        &chosen.as_ref().map_or_else(
            || "Back in the queue".to_owned(),
            |c| format!("Handed to {}", c.1),
        ),
    )
    .await?;
    finish(&access, tx, &id).await
}

/// Raise a stuck request to those who oversee requests.
#[utoipa::path(
    post,
    path = "/v1/requests/{id}/escalate",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "reason?"),
    responses(
        (status = 200, body = RequestEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Neither handling it nor its raiser", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already escalated", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn escalate(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<RequestEnvelope>, AppError> {
    record_id(&id)?;
    let reason = input::escalate_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = seen(conn, &access, &id).await?;
    let can = abilities_of(
        &access,
        &row.r#type,
        &row.status,
        row.assignee_id.as_deref(),
        row.raised_by_member_id.as_deref(),
    );
    if !can.escalate {
        return Err(ApiError::Forbidden(
            "Only someone handling it, or who raised it, can escalate it.".to_owned(),
        )
        .into());
    }
    if row.escalated {
        return Err(ApiError::conflict(
            "already-escalated",
            "This request has already been escalated.",
        )
        .into());
    }
    sqlx::query(
        "update service_request set escalated_at = now() at time zone 'utc',
            updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    note(
        conn,
        &access,
        &id,
        "escalated",
        if reason.is_empty() {
            "Escalated"
        } else {
            &reason
        },
    )
    .await?;
    finish(&access, tx, &id).await
}

/// Withdraw a request you raised.
#[utoipa::path(
    post,
    path = "/v1/requests/{id}/withdraw",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    responses(
        (status = 200, body = RequestEnvelope),
        (status = 403, description = "Not the raiser, or no longer open", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn withdraw(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    Path(id): Path<String>,
) -> Result<Json<RequestEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = seen(conn, &access, &id).await?;
    let can = abilities_of(
        &access,
        &row.r#type,
        &row.status,
        row.assignee_id.as_deref(),
        row.raised_by_member_id.as_deref(),
    );
    if !can.withdraw {
        return Err(ApiError::Forbidden(
            "Only the person who raised it can withdraw it while it is open.".to_owned(),
        )
        .into());
    }
    sqlx::query(
        "update service_request set status = 'withdrawn', updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    note(conn, &access, &id, "status", "Withdrawn").await?;
    finish(&access, tx, &id).await
}

/// Comment on a request, or leave a note only staff read.
#[utoipa::path(
    post,
    path = "/v1/requests/{id}/comments",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "body; internal?"),
    responses(
        (status = 201, body = RequestEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn comment(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<RequestEnvelope>), AppError> {
    record_id(&id)?;
    let said = input::comment_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    seen(conn, &access, &id).await?;
    if said.body.is_empty() {
        return Err(ApiError::invalid("Write the comment first.").into());
    }
    sqlx::query(
        "insert into service_request_update (id, workspace_id, request_id, kind, body, internal, author_name, created_at)
         values ($1, $2, $3, 'comment', $4, $5, $6, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(&said.body)
    .bind(said.internal)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    sqlx::query("update service_request set updated_at = now() at time zone 'utc' where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    let reply = finish(&access, tx, &id).await?;
    Ok((StatusCode::CREATED, reply))
}

/// Remove a request and its timeline; an approved leave takes its marks with it.
#[utoipa::path(
    delete,
    path = "/v1/requests/{id}",
    tag = "requests",
    params(("id" = String, Path, description = "The request")),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn remove(
    State(state): State<AppState>,
    access: Permitted<RequestsDelete>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = seen(conn, &access, &id).await?;
    if row.status == "approved" {
        unmark_leave(conn, &access.workspace_id, &row).await?;
    }
    sqlx::query("delete from service_request where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
