//! Writing clubs: starting one, changing one and archiving one.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::super::{
    EventsDelete, EventsEdit,
    input::{Change, ClubBody, ClubFields, refuse},
    model::CLUB_GONE,
};
use super::{ClubEnvelope, get};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Done, JsonBody, record_id},
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const ADVISOR_GONE: &str = "Choose a member of staff from the list.";
const NAME_TAKEN: &str = "A club with that name already exists.";

async fn advisor(
    conn: &mut PgConnection,
    workspace: &str,
    change: &Change<String>,
) -> Result<Option<Option<String>>, AppError> {
    match change {
        Change::Keep => Ok(None),
        Change::Clear => Ok(Some(None)),
        Change::Set(id) => {
            record_id(id).map_err(|_| ApiError::invalid(ADVISOR_GONE))?;
            let found: Option<String> = sqlx::query_scalar(
                "select id from staff_member where id = $1 and workspace_id = $2 and status = 'active'",
            )
            .bind(id)
            .bind(workspace)
            .fetch_optional(conn)
            .await?;
            found
                .map(|staff| Some(Some(staff)))
                .ok_or_else(|| ApiError::invalid(ADVISOR_GONE).into())
        }
    }
}

fn name_taken(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|e| e.constraint() == Some("club_name_key"))
}

async fn note(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    kind: &str,
    summary: String,
) -> Result<(), sqlx::Error> {
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "club",
            target_id: id,
            kind,
            summary,
            details: json!({"clubId": id}),
        },
    )
    .await
}

/// Start a club.
#[utoipa::path(
    post,
    path = "/v1/clubs",
    tag = "events",
    request_body(content = serde_json::Value, description = "name; description?, meets?, capacity?, advisorId?"),
    responses(
        (status = 201, body = ClubEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A live club already has that name", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ClubEnvelope>), AppError> {
    let kept = ClubBody::read(&body)?;
    let fields = kept
        .apply(ClubFields {
            name: String::new(),
            description: String::new(),
            meets: String::new(),
            capacity: None,
        })
        .map_err(|e| refuse(&e))?;
    let workspace = access.workspace_id.as_str();
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let staff = advisor(conn, workspace, &kept.advisor_id).await?.flatten();
    sqlx::query(
        "insert into club (id, workspace_id, name, description, meets, advisor_id, capacity, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(&id)
    .bind(workspace)
    .bind(&fields.name)
    .bind(&fields.description)
    .bind(&fields.meets)
    .bind(&staff)
    .bind(fields.capacity)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await
    .map_err(|e| if name_taken(&e) { ApiError::conflict("club-name-taken", NAME_TAKEN).into() } else { AppError::from(e) })?;
    note(
        conn,
        &access,
        &id,
        "club.created",
        format!("Started the club {}", esc(&fields.name)),
    )
    .await?;
    let club = get(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ClubEnvelope { club })))
}

/// Change a club. A field left out stays as it is; `null` clears an optional one.
#[utoipa::path(
    patch,
    path = "/v1/clubs/{id}",
    tag = "events",
    params(("id" = String, Path, description = "The club")),
    request_body(content = serde_json::Value, description = "Any of name, description, meets, capacity, advisorId"),
    responses(
        (status = 200, body = ClubEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another live club has that name, it is archived, or the capacity is under its members", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn update(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ClubEnvelope>, AppError> {
    record_id(&id)?;
    let kept = ClubBody::read(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let locked: Option<(String, String)> = sqlx::query_as(
        "select id, status from club where id = $1 and workspace_id = $2 for update",
    )
    .bind(&id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((_, status)) = locked else {
        return Err(ApiError::not_found(CLUB_GONE).into());
    };
    if status == "archived" {
        return Err(
            ApiError::conflict("club-archived", "An archived club cannot be changed.").into(),
        );
    }
    let was = get(conn, workspace, &id).await?;
    let fields = kept
        .apply(ClubFields {
            name: was.name.clone(),
            description: was.description.clone(),
            meets: was.meets.clone(),
            capacity: was.capacity,
        })
        .map_err(|e| refuse(&e))?;
    if fields.capacity.is_some_and(|c| i64::from(c) < was.members) {
        return Err(ApiError::conflict(
            "capacity-below-members",
            format!(
                "{} students already belong, so the limit cannot be lower than that.",
                was.members
            ),
        )
        .into());
    }
    let staff = advisor(conn, workspace, &kept.advisor_id).await?;
    sqlx::query(
        "update club set name = $2, description = $3, meets = $4, capacity = $5,
                advisor_id = case when $6 then $7 else advisor_id end,
                revision = revision + 1, updated_at = now()
          where id = $1",
    )
    .bind(&id)
    .bind(&fields.name)
    .bind(&fields.description)
    .bind(&fields.meets)
    .bind(fields.capacity)
    .bind(staff.is_some())
    .bind(staff.flatten())
    .execute(&mut *conn)
    .await
    .map_err(|e| {
        if name_taken(&e) {
            ApiError::conflict("club-name-taken", NAME_TAKEN).into()
        } else {
            AppError::from(e)
        }
    })?;
    note(
        conn,
        &access,
        &id,
        "club.updated",
        format!("Changed the club {}", esc(&fields.name)),
    )
    .await?;
    let club = get(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok(Json(ClubEnvelope { club }))
}

/// Archive a club. Its members and the events it ran stay on the record; it takes no new members and
/// its name can be used again.
#[utoipa::path(
    delete,
    path = "/v1/clubs/{id}",
    tag = "events",
    params(("id" = String, Path, description = "The club")),
    responses(
        (status = 200, body = Done),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already archived", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn archive(
    State(state): State<AppState>,
    access: Permitted<EventsDelete>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let locked: Option<(String, String)> = sqlx::query_as(
        "select name, status from club where id = $1 and workspace_id = $2 for update",
    )
    .bind(&id)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((name, status)) = locked else {
        return Err(ApiError::not_found(CLUB_GONE).into());
    };
    if status == "archived" {
        return Err(ApiError::conflict("club-archived", "This club is already archived.").into());
    }
    sqlx::query("update club set status = 'archived', revision = revision + 1, updated_at = now() where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    note(
        conn,
        &access,
        &id,
        "club.archived",
        format!("Archived the club {}", esc(&name)),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
