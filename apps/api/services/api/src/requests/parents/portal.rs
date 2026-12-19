//! Requests from the parent portal. A parent sees only the requests they raised, and on them only
//! what is meant for them: no staff notes and no names of who handles it inside the school.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_operations::requests::is_open;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::requests::{
    handling::create::{Raiser, raise},
    input,
    parents::portal_model::{
        OWN, PortalRequestEnvelope, PortalRequestList, Row, columns, find, one, present,
    },
};
use crate::{
    error::AppError,
    extract::kinds::Parent,
    http::{JsonBody, record_id},
    state::AppState,
};

/// The requests this parent raised.
#[utoipa::path(
    get,
    path = "/v1/portal/requests",
    tag = "portal",
    responses(
        (status = 200, body = PortalRequestList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn list(
    State(state): State<AppState>,
    parent: Parent,
) -> Result<Json<PortalRequestList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let columns = columns();
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {columns} from service_request where {OWN}
          order by service_request.created_at desc limit 100"
    )))
    .bind(&parent.workspace_id)
    .bind(&parent.access.user.id)
    .fetch_all(&mut *conn)
    .await?;
    let requests = present(conn, &parent, rows).await?;
    Ok(Json(PortalRequestList { requests }))
}

/// Ask the school for leave, a certificate or anything else.
#[utoipa::path(
    post,
    path = "/v1/portal/requests",
    tag = "portal",
    request_body(content = Value, description = "type, subject; details?, studentId?, fromDate?, toDate?"),
    responses(
        (status = 201, body = PortalRequestEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn create(
    State(state): State<AppState>,
    parent: Parent,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PortalRequestEnvelope>), AppError> {
    let mut patch = input::request_body(&body)?;
    // A family request is about one of their children, when they have only one, even for a type
    // that does not need it: the office then sees whose family it is.
    if patch.student_id.is_none() && parent.children.len() == 1 {
        patch.student_id = parent.children.first().map(|c| c.id.clone());
    }
    patch.priority = Some("normal".to_owned());
    let name = if parent.access.user.name.is_empty() {
        parent.email.clone()
    } else {
        parent.access.user.name.clone()
    };
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let id = raise(
        conn,
        &parent.workspace_id,
        &Raiser {
            kind: "guardian",
            member_id: None,
            user_id: &parent.access.user.id,
            name: &name,
            channel: "portal",
            own_students: Some(parent.children.iter().map(|c| c.id.clone()).collect()),
        },
        &patch,
    )
    .await?;
    let request = one(conn, &parent, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(PortalRequestEnvelope { request })))
}

/// While it is open: the update re-checks the status itself, so staff closing the request a moment
/// earlier (an approved leave has already marked attendance) wins over a withdrawal or reply sent
/// after it.
async fn touch_open(
    conn: &mut PgConnection,
    id: &str,
    status: Option<&str>,
) -> Result<(), AppError> {
    let touched = sqlx::query(
        "update service_request set status = coalesce($2, status), updated_at = now() at time zone 'utc'
          where id = $1 and status in ('open', 'in-progress')",
    )
    .bind(id)
    .bind(status)
    .execute(conn)
    .await?;
    if touched.rows_affected() == 0 {
        return Err(closed());
    }
    Ok(())
}

fn closed() -> AppError {
    ApiError::Forbidden("This request is already closed.".to_owned()).into()
}

async fn guardian_line(
    conn: &mut PgConnection,
    parent: &Parent,
    row: &Row,
    kind: &str,
    body: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into service_request_update (id, workspace_id, request_id, kind, body, author_name, author_kind, created_at)
         values ($1, $2, $3, $4, $5, $6, 'guardian', now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&parent.workspace_id)
    .bind(&row.id)
    .bind(kind)
    .bind(body)
    .bind(&row.raised_by_name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Reply on a request. A closed request takes no more replies.
#[utoipa::path(
    post,
    path = "/v1/portal/requests/{id}/comments",
    tag = "portal",
    params(("id" = String, Path, description = "The request")),
    request_body(content = Value, description = "body"),
    responses(
        (status = 201, body = PortalRequestEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The request is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn comment(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PortalRequestEnvelope>), AppError> {
    record_id(&id)?;
    let text = input::reply_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &parent, &id).await?;
    if !is_open(&row.status) {
        return Err(closed());
    }
    if text.is_empty() {
        return Err(ApiError::invalid("Write the reply first.").into());
    }
    touch_open(conn, &row.id, None).await?;
    guardian_line(conn, &parent, &row, "comment", &text).await?;
    let request = one(conn, &parent, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(PortalRequestEnvelope { request })))
}

/// Withdraw a request while it is still open.
#[utoipa::path(
    post,
    path = "/v1/portal/requests/{id}/withdraw",
    tag = "portal",
    params(("id" = String, Path, description = "The request")),
    responses(
        (status = 200, body = PortalRequestEnvelope),
        (status = 403, description = "The request is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn withdraw(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<Json<PortalRequestEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &parent, &id).await?;
    if !is_open(&row.status) {
        return Err(closed());
    }
    touch_open(conn, &row.id, Some("withdrawn")).await?;
    guardian_line(conn, &parent, &row, "status", "Withdrawn").await?;
    let request = one(conn, &parent, &id).await?;
    tx.commit().await?;
    Ok(Json(PortalRequestEnvelope { request }))
}
