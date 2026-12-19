//! The caller's own role, and the roles of the institution with who holds them.

use authz::roles::{ROLES, find_role, is_portal_role, permissions_of};
use axum::{Json, extract::State};
use domain_institution::vocabulary::say;
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use crate::workspace::{
    model::{TeamMember, team},
    policy::MembersOrRoles,
};
use crate::{
    error::AppError,
    extract::{access::Permitted, kinds::Member as MemberOf},
    state::AppState,
};

/// How many people a role shows by name.
const ROLE_PREVIEW_MEMBERS: usize = 6;

/// What the caller's role is and allows.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CallerAccess {
    /// The caller's membership.
    pub member_id: String,
    /// The role id.
    pub role: String,
    /// What the role is called.
    pub role_label: String,
    /// What it allows.
    pub permissions: Vec<&'static str>,
}

/// Someone who holds a role.
#[derive(Debug, Serialize, ToSchema)]
pub struct RoleHolder {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their picture.
    pub image: Option<String>,
}

/// One role, with who holds it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoleEntry {
    /// The id stored with a member.
    pub id: &'static str,
    /// What people call it.
    pub label: &'static str,
    /// A sentence about it, said in the institution's words.
    pub description: String,
    /// The icon the screens draw.
    pub icon: &'static str,
    /// Whether people can be given it.
    pub assignable: bool,
    /// Everything it may do.
    pub permissions: Vec<&'static str>,
    /// How many people hold it.
    pub member_count: usize,
    /// The first six of them.
    pub members: Vec<RoleHolder>,
}

/// Every role.
#[derive(Debug, Serialize, ToSchema)]
pub struct RoleList {
    /// In the order the institution lists them.
    pub roles: Vec<RoleEntry>,
}

/// The caller's role and what it allows.
#[utoipa::path(
    get,
    path = "/v1/workspace/access",
    tag = "workspace",
    responses(
        (status = 200, body = CallerAccess),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn access(caller: MemberOf) -> Json<CallerAccess> {
    let role = find_role(&caller.role);
    Json(CallerAccess {
        member_id: caller.member_id.clone(),
        role: caller.role.clone(),
        role_label: if is_portal_role(&caller.role) {
            "Parent".to_owned()
        } else {
            role.map_or_else(|| caller.role.clone(), |r| r.label.to_owned())
        },
        permissions: permissions_of(&caller.role),
    })
}

fn holders(members: &[TeamMember], role: &str) -> (usize, Vec<RoleHolder>) {
    let holding: Vec<&TeamMember> = members.iter().filter(|m| m.role == role).collect();
    let shown = holding
        .iter()
        .take(ROLE_PREVIEW_MEMBERS)
        .map(|m| RoleHolder {
            id: m.id.clone(),
            name: m.name.clone(),
            image: m.image.clone(),
        })
        .collect();
    (holding.len(), shown)
}

/// The roles, their permissions and who holds them.
#[utoipa::path(
    get,
    path = "/v1/workspace/roles",
    tag = "workspace",
    responses(
        (status = 200, body = RoleList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn roles(
    State(state): State<AppState>,
    caller: Permitted<MembersOrRoles>,
) -> Result<Json<RoleList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &caller.workspace_id).await?;
    let conn = tx.conn();
    let members = team(conn, &caller.workspace_id, &caller.user.id).await?;
    let terms = crate::workspace::terms_of(conn, &caller.workspace_id).await?;
    let roles = ROLES
        .iter()
        .map(|role| {
            let (member_count, members) = holders(&members, role.id);
            RoleEntry {
                id: role.id,
                label: role.label,
                description: say(role.description, &terms),
                icon: role.icon,
                assignable: role.assignable,
                permissions: permissions_of(role.id),
                member_count,
                members,
            }
        })
        .collect();
    Ok(Json(RoleList { roles }))
}
