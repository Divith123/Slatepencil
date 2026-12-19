//! A staff member who leaves, or whose record is deleted, can no longer sign in: their staff
//! membership and any open staff invitation to their address end in the same transaction that
//! marks them gone, each with an entry in the security log.

use api_contract::ApiError;
use authz::roles::{OWNER_ROLE, PORTAL_ROLE, role_label};
use axum::{Json, extract::State};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::staff::{
    model::email_key,
    policy::StaffDelete,
    record::security::{record, require_members_permission},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, ids_of},
    state::AppState,
    students::forget_records,
};

/// Why a sign-in is being ended, as the security log words it.
#[derive(Clone, Copy)]
pub(in crate::staff) enum Ending {
    /// The staff member was marked as left.
    Left,
    /// The staff record was deleted.
    Deleted,
}

impl Ending {
    const fn reason(self) -> &'static str {
        match self {
            Self::Left => "when they left",
            Self::Deleted => "when their staff record was deleted",
        }
    }
}

/// Ends the sign-in of someone who no longer works here: their staff membership and any open
/// staff invitation to their address. A parent membership on the same address stays, since a
/// former employee may still have a child here. Returns the accounts that lost access.
///
/// # Errors
///
/// 403 when the caller may not end sign-ins, when the address is the owner's or the caller's own.
pub(in crate::staff) async fn end_access(
    conn: &mut PgConnection,
    access: &Access,
    (staff_id, email): (&str, &str),
    ending: Ending,
) -> Result<Vec<String>, AppError> {
    let key = email_key(email);
    if key.is_empty() {
        return Ok(Vec::new());
    }
    let members: Vec<(String, String, String, String)> = sqlx::query_as(
        r#"select m.id, m.user_id, m.role, u.name from workspace_member m join "user" u on u.id = m.user_id
            where m.workspace_id = $1 and m.role <> $2 and lower(u.email) = $3 order by m.id"#,
    )
    .bind(&access.workspace_id)
    .bind(PORTAL_ROLE)
    .bind(&key)
    .fetch_all(&mut *conn)
    .await?;
    let invitations: Vec<(String, String)> = sqlx::query_as(
        "select id, role from workspace_invitation
          where workspace_id = $1 and role <> $2 and lower(email) = $3 order by id",
    )
    .bind(&access.workspace_id)
    .bind(PORTAL_ROLE)
    .bind(&key)
    .fetch_all(&mut *conn)
    .await?;
    if members.is_empty() && invitations.is_empty() {
        return Ok(Vec::new());
    }
    require_members_permission(access, "end someone's sign-in")?;
    if members.iter().any(|m| m.2 == OWNER_ROLE) {
        return Err(ApiError::Forbidden(
            "This is the owner's address, and the owner's sign-in cannot be ended.".to_owned(),
        )
        .into());
    }
    if members.iter().any(|m| m.1 == access.user.id) {
        return Err(ApiError::Forbidden("You cannot end your own sign-in.".to_owned()).into());
    }
    let reason = ending.reason();
    let ids: Vec<&String> = members.iter().map(|m| &m.0).collect();
    sqlx::query("delete from workspace_member where id = any($1)")
        .bind(&ids)
        .execute(&mut *conn)
        .await?;
    for (member, user, role, name) in &members {
        let summary = format!(
            "removed {name} ({}) from the workspace {reason}",
            role_label(role)
        );
        let details =
            json!({"memberId": member, "userId": user, "role": role, "staffId": staff_id});
        record(conn, access, "member.removed", &summary, &details).await?;
    }
    let open: Vec<&String> = invitations.iter().map(|i| &i.0).collect();
    sqlx::query("delete from workspace_invitation where id = any($1)")
        .bind(&open)
        .execute(&mut *conn)
        .await?;
    for (_, role) in &invitations {
        let summary = format!(
            "withdrew the invitation to {email} ({}) {reason}",
            role_label(role)
        );
        let details: Value = json!({"email": email, "role": role, "staffId": staff_id});
        record(conn, access, "invitation.withdrawn", &summary, &details).await?;
    }
    Ok(members.into_iter().map(|m| m.1).collect())
}

/// How many staff records were deleted.
#[derive(Debug, Serialize, ToSchema)]
pub struct StaffRemoved {
    /// The number deleted.
    pub removed: usize,
}

/// Delete several staff members at once, ending their sign-in.
#[utoipa::path(
    post,
    path = "/v1/staff/delete",
    tag = "staff",
    request_body(content = Value, description = "ids: the staff to remove (1 to 500)"),
    responses(
        (status = 200, body = StaffRemoved),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "One of them is the owner or the caller, or the caller may not end sign-ins", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::staff) async fn remove_many(
    State(state): State<AppState>,
    access: Permitted<StaffDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<StaffRemoved>, AppError> {
    let ids = ids_of(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select id, email from staff_member where workspace_id = $1 and id = any($2) order by id for update",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    for (id, email) in &rows {
        end_access(conn, &access, (id, email), Ending::Deleted).await?;
    }
    let removed: Vec<String> = sqlx::query_scalar(
        "delete from staff_member where workspace_id = $1 and id = any($2) returning id",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    forget_records(conn, &access.workspace_id, "staff", &removed).await?;
    tx.commit().await?;
    Ok(Json(StaffRemoved {
        removed: removed.len(),
    }))
}
