//! What an invitation link is for.

use authz::roles::role_label;
use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::workspace::invitations::invitation::{allow, hash_of, read};
use crate::{error::AppError, state::AppState};

/// What an invitation link is for.
#[derive(Debug, Serialize, ToSchema)]
#[serde(
    tag = "status",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum InvitationLookup {
    /// The link works.
    Valid {
        /// The address it is for.
        email: String,
        /// The institution it opens.
        workspace_name: String,
        /// The role they would join in.
        role_label: String,
        /// Who invited them, if that person still exists.
        inviter_name: Option<String>,
        /// Whether the address already has an account.
        has_account: bool,
    },
    /// It has run out.
    Expired,
    /// There is no such link.
    Invalid,
}

/// What an invitation link is for (public).
///
/// Public on purpose: the link is unguessable (256 random bits, only their SHA-256 is stored) and
/// shows only what the person who holds it needs to decide: which institution, in which role, for
/// which address. Text that cannot be a link is answered without asking the database; row-level
/// security shows a request only the one invitation its token names.
#[utoipa::path(
    get,
    path = "/v1/invitations/{token}",
    tag = "workspace",
    params(("token" = String, Path, description = "The token in the link")),
    responses(
        (status = 200, body = InvitationLookup),
        (status = 401, description = "Never returned: the route is public", body = api_contract::Problem, content_type = "application/problem+json"),
    )
)]
pub(in crate::workspace) async fn lookup(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<InvitationLookup>, AppError> {
    let Some(hash) = hash_of(&token) else {
        return Ok(Json(InvitationLookup::Invalid));
    };
    let mut tx = state.pool.begin().await?;
    let conn = &mut *tx;
    allow(conn, &hash).await?;
    let Some(invitation) = read(conn, &hash).await? else {
        return Ok(Json(InvitationLookup::Invalid));
    };
    if invitation.expired {
        return Ok(Json(InvitationLookup::Expired));
    }
    let institution: Option<String> =
        sqlx::query_scalar("select name from workspace where id = $1")
            .bind(&invitation.workspace_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(workspace_name) = institution else {
        return Ok(Json(InvitationLookup::Invalid));
    };
    let inviter_name = match &invitation.invited_by {
        Some(id) => {
            sqlx::query_scalar(r#"select name from "user" where id = $1"#)
                .bind(id)
                .fetch_optional(&mut *conn)
                .await?
        }
        None => None,
    };
    let has_account: bool =
        sqlx::query_scalar(r#"select exists (select 1 from "user" where lower(email) = $1)"#)
            .bind(&invitation.email)
            .fetch_one(&mut *conn)
            .await?;
    Ok(Json(InvitationLookup::Valid {
        role_label: role_label(&invitation.role),
        email: invitation.email,
        workspace_name,
        inviter_name,
        has_account,
    }))
}
