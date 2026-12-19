//! Who opened each notice and who confirmed it. A receipt is added to, never taken away, and it
//! says which words it was for, so a notice that changes after people confirmed it asks them again.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use sqlx::{FromRow, PgConnection};

use crate::notices::{
    input,
    model::{self, GONE, NoticeEnvelope},
    readers::audience::{TO_PARENT, TO_STAFF, classes_of},
};
use crate::{
    error::AppError,
    extract::kinds::{Parent, Staff},
    http::{JsonBody, record_id},
    state::AppState,
};

/// The most notices one request notes as opened.
const READ_MAX: usize = 50;

/// The reader a receipt is kept for.
struct Reader<'a> {
    user_id: &'a str,
    name: &'a str,
    kind: &'static str,
}

#[derive(FromRow)]
struct Addressed {
    id: String,
    revision: i32,
    require_acknowledgement: bool,
}

/// The notices among `ids` that are addressed to the institution's team.
async fn addressed_to_staff(
    conn: &mut PgConnection,
    workspace: &str,
    today: &str,
    ids: &[String],
) -> Result<Vec<Addressed>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select n.id, n.revision, n.require_acknowledgement from notice n
          where {TO_STAFF} and n.id = any($3)"
    )))
    .bind(workspace)
    .bind(today)
    .bind(ids)
    .fetch_all(conn)
    .await
}

/// The notices among `ids` that are addressed to this parent.
async fn addressed_to_parent(
    conn: &mut PgConnection,
    parent: &Parent,
    today: &str,
    ids: &[String],
) -> Result<Vec<Addressed>, sqlx::Error> {
    let Some(classes) = classes_of(parent) else {
        return Ok(Vec::new());
    };
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select n.id, n.revision, n.require_acknowledgement from notice n
          where {TO_PARENT} and n.id = any($4)"
    )))
    .bind(&parent.workspace_id)
    .bind(today)
    .bind(&classes)
    .bind(ids)
    .fetch_all(conn)
    .await
}

/// Notes that this person opened these notices, those addressed to them only. Opening again moves
/// nothing but the revision they saw.
async fn record(
    conn: &mut PgConnection,
    reader: &Reader<'_>,
    rows: &[Addressed],
) -> Result<(), sqlx::Error> {
    for row in rows {
        sqlx::query(
            "insert into notice_receipt (notice_id, user_id, user_name, kind, read_at, read_revision)
             values ($1, $2, $3, $4, now() at time zone 'utc', $5)
             on conflict (notice_id, user_id) do update set read_revision = excluded.read_revision",
        )
        .bind(&row.id)
        .bind(reader.user_id)
        .bind(reader.name)
        .bind(reader.kind)
        .bind(row.revision)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Confirms one notice, if it is addressed to this person and asks for it. Confirming again
/// changes nothing, not even the time of the first confirmation.
async fn confirm(
    conn: &mut PgConnection,
    reader: &Reader<'_>,
    row: Option<Addressed>,
) -> Result<(), AppError> {
    let row = row.ok_or_else(|| ApiError::not_found(GONE))?;
    if !row.require_acknowledgement {
        return Err(ApiError::conflict(
            "does-not-ask",
            "That {notice} does not ask to be confirmed.",
        )
        .into());
    }
    sqlx::query(
        "insert into notice_receipt (notice_id, user_id, user_name, kind, read_at, read_revision,
                acknowledged_at, acknowledged_revision)
         values ($1, $2, $3, $4, now() at time zone 'utc', $5, now() at time zone 'utc', $5)
         on conflict (notice_id, user_id) do update
            set read_revision = excluded.read_revision, acknowledged_at = excluded.acknowledged_at,
                acknowledged_revision = excluded.acknowledged_revision
          where coalesce(notice_receipt.acknowledged_revision, 0) < excluded.acknowledged_revision",
    )
    .bind(&row.id)
    .bind(reader.user_id)
    .bind(reader.name)
    .bind(reader.kind)
    .bind(row.revision)
    .execute(conn)
    .await?;
    Ok(())
}

/// Note that the caller opened a notice addressed to the team.
#[utoipa::path(
    post,
    path = "/v1/notices/{id}/read",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 204, description = "Noted, or ignored when the notice is not addressed to the team"),
        (status = 404, description = "Not a notice of this institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn staff_read(
    State(state): State<AppState>,
    staff: Staff,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    let exists: bool = sqlx::query_scalar(
        "select exists (select 1 from notice where id = $1 and workspace_id = $2)",
    )
    .bind(&id)
    .bind(&staff.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        return Err(ApiError::not_found(GONE).into());
    }
    let (_, today) = model::clock(conn, &staff.workspace_id).await?;
    let rows = addressed_to_staff(conn, &staff.workspace_id, &today, &[id]).await?;
    let reader = Reader {
        user_id: &staff.user.id,
        name: &staff.user.name,
        kind: "staff",
    };
    record(conn, &reader, &rows).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Confirm a notice addressed to the team that asks to be confirmed.
#[utoipa::path(
    post,
    path = "/v1/notices/{id}/acknowledge",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 200, body = NoticeEnvelope),
        (status = 404, description = "Not on show for the team", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It does not ask to be confirmed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn staff_acknowledge(
    State(state): State<AppState>,
    staff: Staff,
    Path(id): Path<String>,
) -> Result<Json<NoticeEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &staff.workspace_id).await?;
    let conn = tx.conn();
    let (_, today) = model::clock(conn, &staff.workspace_id).await?;
    let found = addressed_to_staff(conn, &staff.workspace_id, &today, std::slice::from_ref(&id))
        .await?
        .into_iter()
        .next();
    let reader = Reader {
        user_id: &staff.user.id,
        name: &staff.user.name,
        kind: "staff",
    };
    confirm(conn, &reader, found).await?;
    let notice = model::get(conn, &staff.0, &id).await?;
    tx.commit().await?;
    Ok(Json(NoticeEnvelope { notice }))
}

/// Note that the parent opened these notices; those not addressed to them are ignored.
#[utoipa::path(
    post,
    path = "/v1/portal/notices/read",
    tag = "portal",
    request_body(content = Value, description = "ids: up to 50 notices"),
    responses(
        (status = 204, description = "Noted"),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn family_read(
    State(state): State<AppState>,
    parent: Parent,
    JsonBody(body): JsonBody,
) -> Result<StatusCode, AppError> {
    let kept = input::ids_body(&body)?;
    let ids: Vec<String> = kept.list("ids").map_or_default(|list| {
        list.iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .take(READ_MAX)
            .collect()
    });
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let (_, today) = model::clock(conn, &parent.workspace_id).await?;
    let rows = addressed_to_parent(conn, &parent, &today, &ids).await?;
    let reader = Reader {
        user_id: &parent.user.id,
        name: &parent.user.name,
        kind: "family",
    };
    record(conn, &reader, &rows).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Confirm a notice that asks to be confirmed.
#[utoipa::path(
    post,
    path = "/v1/portal/notices/{id}/acknowledge",
    tag = "portal",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 204, description = "Confirmed, or already was"),
        (status = 404, description = "Not on show for this parent", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It does not ask to be confirmed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn family_acknowledge(
    State(state): State<AppState>,
    parent: Parent,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &parent.workspace_id).await?;
    let conn = tx.conn();
    let (_, today) = model::clock(conn, &parent.workspace_id).await?;
    let found = addressed_to_parent(conn, &parent, &today, &[id])
        .await?
        .into_iter()
        .next();
    let reader = Reader {
        user_id: &parent.user.id,
        name: &parent.user.name,
        kind: "family",
    };
    confirm(conn, &reader, found).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
