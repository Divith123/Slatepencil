//! The team: who is in it, their roles, and taking someone out.

use api_contract::ApiError;
use authz::roles::{OWNER_ROLE, is_assignable_role, role_label};
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::workspace::{
    input,
    model::{TeamMember, member, member_missing, name_of, team},
    policy::SettingsMembers,
};
use crate::{
    error::AppError,
    extract::{access::Permitted, kinds::Staff},
    http::{Done, JsonBody, record_id},
    security::{Event, record},
    state::AppState,
};

/// Everyone on the team.
#[derive(Debug, Serialize, ToSchema)]
pub struct TeamList {
    /// In the order they joined; parents are not listed.
    pub members: Vec<TeamMember>,
}

/// One member.
#[derive(Debug, Serialize, ToSchema)]
pub struct TeamMemberEnvelope {
    /// The member.
    pub member: TeamMember,
}

#[derive(FromRow)]
struct Target {
    id: String,
    user_id: String,
    role: String,
}

/// Everyone in the workspace.
#[utoipa::path(
    get,
    path = "/v1/workspace/members",
    tag = "workspace",
    responses(
        (status = 200, body = TeamList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn list(
    State(state): State<AppState>,
    access: Staff,
) -> Result<Json<TeamList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let members = team(tx.conn(), &access.workspace_id, &access.user.id).await?;
    Ok(Json(TeamList { members }))
}

/// One member of the workspace.
#[utoipa::path(
    get,
    path = "/v1/workspace/members/{id}",
    tag = "workspace",
    params(("id" = String, Path, description = "The membership")),
    responses(
        (status = 200, body = TeamMemberEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn one(
    State(state): State<AppState>,
    access: Staff,
    Path(id): Path<String>,
) -> Result<Json<TeamMemberEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let found = member(tx.conn(), &access.workspace_id, &id, &access.user.id).await?;
    Ok(Json(TeamMemberEnvelope { member: found }))
}

/// Locks the membership row and reads what the guards decide on.
async fn lock_target(
    conn: &mut sqlx::PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Target, AppError> {
    sqlx::query("select 1 from workspace_member where id = $1 and workspace_id = $2 for update")
        .bind(id)
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(member_missing)?;
    sqlx::query_as(
        "select id, user_id, role from workspace_member where id = $1 and workspace_id = $2",
    )
    .bind(id)
    .bind(workspace)
    .fetch_optional(conn)
    .await?
    .ok_or_else(member_missing)
}

/// Change a member's role. The owner's role and your own cannot be changed.
#[utoipa::path(
    patch,
    path = "/v1/workspace/members/{id}",
    tag = "workspace",
    params(("id" = String, Path, description = "The membership")),
    request_body(content = Value, description = "role: the id of an assignable role"),
    responses(
        (status = 200, body = TeamMemberEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The owner and yourself cannot be changed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn change_role(
    State(state): State<AppState>,
    access: Permitted<SettingsMembers>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TeamMemberEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::role_body(&body)?;
    let role = kept.text("role").unwrap_or_default();
    if !is_assignable_role(role) {
        return Err(ApiError::invalid("Choose a role from the list.").into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let target = lock_target(conn, &access.workspace_id, &id).await?;
    if target.role == OWNER_ROLE {
        return Err(ApiError::Forbidden("The owner's role cannot be changed.".to_owned()).into());
    }
    if target.user_id == access.user.id {
        return Err(ApiError::Forbidden("You cannot change your own role.".to_owned()).into());
    }
    let name = name_of(conn, &target.user_id).await?;
    sqlx::query(
        "update workspace_member set role = $2, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $3",
    )
    .bind(&target.id)
    .bind(role)
    .bind(&access.workspace_id)
    .execute(&mut *conn)
    .await?;
    record(
        conn,
        &access.workspace_id,
        &Event {
            kind: "member.role-changed",
            summary: format!(
                "changed {name}'s role from {} to {}",
                role_label(&target.role),
                role_label(role)
            ),
            details: json!({"memberId": target.id, "userId": target.user_id, "from": target.role, "to": role}),
            actor_id: Some(&access.user.id),
            actor_name: &access.user.name,
        },
    )
    .await?;
    let changed = member(conn, &access.workspace_id, &target.id, &access.user.id).await?;
    tx.commit().await?;
    Ok(Json(TeamMemberEnvelope { member: changed }))
}

/// Remove a member from the workspace. The owner and yourself cannot be removed.
#[utoipa::path(
    delete,
    path = "/v1/workspace/members/{id}",
    tag = "workspace",
    params(("id" = String, Path, description = "The membership")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The owner and yourself cannot be removed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn remove(
    State(state): State<AppState>,
    access: Permitted<SettingsMembers>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let target = lock_target(conn, &access.workspace_id, &id).await?;
    if target.role == OWNER_ROLE {
        return Err(ApiError::Forbidden(
            "The owner cannot be removed from the workspace.".to_owned(),
        )
        .into());
    }
    if target.user_id == access.user.id {
        return Err(ApiError::Forbidden(
            "You cannot remove yourself from the workspace.".to_owned(),
        )
        .into());
    }
    let name = name_of(conn, &target.user_id).await?;
    sqlx::query("delete from workspace_member where id = $1 and workspace_id = $2")
        .bind(&target.id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    record(
        conn,
        &access.workspace_id,
        &Event {
            kind: "member.removed",
            summary: format!(
                "removed {name} ({}) from the workspace",
                role_label(&target.role)
            ),
            details: json!({"memberId": target.id, "userId": target.user_id, "role": target.role}),
            actor_id: Some(&access.user.id),
            actor_name: &access.user.name,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
