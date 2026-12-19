//! The students in a club: who they are, joining, changing a role and leaving.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_institution::events::check_club_role;
use persistence::tenant::TenantTx;
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::super::{EventsEdit, EventsView, input::refuse, model::CLUB_GONE};
use super::{ClubMember, ClubMemberList};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Done, JsonBody, record_id},
    shared::{
        activity::{self, Entry, esc},
        workspace_now,
    },
    state::AppState,
};

const NOT_A_MEMBER: &str = "That student is not in this club.";

const COLUMNS: &str = "b.student_id, trim(s.first_name || ' ' || s.last_name) as name,
    coalesce(s.admission_number, '') as reference, coalesce(k.name, '') as class_name,
    b.role, b.joined_on::text as joined_on";
const FROM: &str = "club_member b join student s on s.id = b.student_id left join school_class k on k.id = s.class_id";

async fn members_of(
    conn: &mut PgConnection,
    workspace: &str,
    club: &str,
) -> Result<Vec<ClubMember>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from {FROM} where b.club_id = $1 and b.workspace_id = $2
          order by (b.role = 'member'), lower(s.first_name), lower(s.last_name), b.student_id"
    )))
    .bind(club)
    .bind(workspace)
    .fetch_all(conn)
    .await
}

/// Locks the club so the member count it is checked against holds until commit. Returns its name,
/// status and limit.
async fn lock_club(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<(String, String, Option<i32>), AppError> {
    sqlx::query_as(
        "select name, status, capacity from club where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found(CLUB_GONE).into())
}

async fn note(
    conn: &mut PgConnection,
    access: &Access,
    student: &str,
    kind: &str,
    summary: String,
    club: &str,
) -> Result<(), sqlx::Error> {
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "student",
            target_id: student,
            kind,
            summary,
            details: json!({"clubId": club}),
        },
    )
    .await
}

/// The students in a club.
#[utoipa::path(
    get,
    path = "/v1/clubs/{id}/members",
    tag = "events",
    params(("id" = String, Path, description = "The club")),
    responses(
        (status = 200, body = ClubMemberList),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<EventsView>,
    Path(id): Path<String>,
) -> Result<Json<ClubMemberList>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    super::get(conn, &access.workspace_id, &id).await?;
    let members = members_of(conn, &access.workspace_id, &id).await?;
    Ok(Json(ClubMemberList { members }))
}

/// Put a student in a club. A student already in it is answered with their entry, unchanged.
#[utoipa::path(
    post,
    path = "/v1/clubs/{id}/members",
    tag = "events",
    params(("id" = String, Path, description = "The club")),
    request_body(content = Value, description = "studentId; role? (member, captain or secretary)"),
    responses(
        (status = 201, body = ClubMemberList),
        (status = 200, description = "Already a member", body = ClubMemberList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such club or student in this institution", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The club is archived or full, or the student has left", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn add(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ClubMemberList>), AppError> {
    record_id(&id)?;
    let student = body
        .get("studentId")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| ApiError::invalid("Choose a student."))?;
    record_id(student)?;
    let role = check_club_role(body.get("role").and_then(Value::as_str).unwrap_or("member"))
        .map_err(|e| refuse(&e))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (name, status, capacity) = lock_club(conn, workspace, &id).await?;
    if status == "archived" {
        return Err(
            ApiError::conflict("club-archived", "An archived club takes no new members.").into(),
        );
    }
    let found: Option<(String, String)> = sqlx::query_as(
        "select trim(first_name || ' ' || last_name), status from student where id = $1 and workspace_id = $2",
    )
    .bind(student)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((who, state_of)) = found else {
        return Err(ApiError::not_found("That student was not found.").into());
    };
    let already: Option<String> =
        sqlx::query_scalar("select role from club_member where club_id = $1 and student_id = $2")
            .bind(&id)
            .bind(student)
            .fetch_optional(&mut *conn)
            .await?;
    if already.is_some() {
        let members = members_of(conn, workspace, &id).await?;
        return Ok((StatusCode::OK, Json(ClubMemberList { members })));
    }
    if state_of != "active" {
        return Err(ApiError::conflict(
            "not-active",
            "That student is no longer here, so they cannot join a club.",
        )
        .into());
    }
    let held: i64 = sqlx::query_scalar("select count(*) from club_member where club_id = $1")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    if capacity.is_some_and(|limit| held >= i64::from(limit)) {
        return Err(ApiError::conflict("club-full", "This club has no places left.").into());
    }
    let today = workspace_now::today(conn, workspace).await?;
    sqlx::query(
        "insert into club_member (club_id, student_id, workspace_id, role, joined_on) values ($1, $2, $3, $4, $5::date)",
    )
    .bind(&id)
    .bind(student)
    .bind(workspace)
    .bind(role)
    .bind(&today)
    .execute(&mut *conn)
    .await?;
    note(
        conn,
        &access,
        student,
        "club.joined",
        format!("Joined the club {} ({})", esc(&name), esc(&who)),
        &id,
    )
    .await?;
    let members = members_of(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ClubMemberList { members })))
}

/// Change a member's role.
#[utoipa::path(
    patch,
    path = "/v1/clubs/{id}/members/{studentId}",
    tag = "events",
    params(
        ("id" = String, Path, description = "The club"),
        ("studentId" = String, Path, description = "The student"),
    ),
    request_body(content = Value, description = "role: member, captain or secretary"),
    responses(
        (status = 200, body = ClubMemberList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The club is archived", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn change(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path((id, student)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<ClubMemberList>, AppError> {
    record_id(&id)?;
    record_id(&student)?;
    let role = check_club_role(body.get("role").and_then(Value::as_str).unwrap_or_default())
        .map_err(|e| refuse(&e))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (name, status, _) = lock_club(conn, workspace, &id).await?;
    if status == "archived" {
        return Err(
            ApiError::conflict("club-archived", "An archived club cannot be changed.").into(),
        );
    }
    let changed = sqlx::query("update club_member set role = $3 where club_id = $1 and student_id = $2 and workspace_id = $4")
        .bind(&id)
        .bind(&student)
        .bind(role)
        .bind(workspace)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if changed == 0 {
        return Err(ApiError::not_found(NOT_A_MEMBER).into());
    }
    note(
        conn,
        &access,
        &student,
        "club.role",
        format!("Became {role} of the club {}", esc(&name)),
        &id,
    )
    .await?;
    let members = members_of(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok(Json(ClubMemberList { members }))
}

/// Take a student out of a club.
#[utoipa::path(
    delete,
    path = "/v1/clubs/{id}/members/{studentId}",
    tag = "events",
    params(
        ("id" = String, Path, description = "The club"),
        ("studentId" = String, Path, description = "The student"),
    ),
    responses(
        (status = 200, body = Done),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The club is archived", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    access: Permitted<EventsEdit>,
    Path((id, student)): Path<(String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    record_id(&student)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (name, status, _) = lock_club(conn, workspace, &id).await?;
    if status == "archived" {
        return Err(
            ApiError::conflict("club-archived", "An archived club cannot be changed.").into(),
        );
    }
    let gone = sqlx::query(
        "delete from club_member where club_id = $1 and student_id = $2 and workspace_id = $3",
    )
    .bind(&id)
    .bind(&student)
    .bind(workspace)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if gone == 0 {
        return Err(ApiError::not_found(NOT_A_MEMBER).into());
    }
    note(
        conn,
        &access,
        &student,
        "club.left",
        format!("Left the club {}", esc(&name)),
        &id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
