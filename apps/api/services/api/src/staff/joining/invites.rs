//! Inviting a staff member to sign in, and taking the invitation back.
//!
//! The invitation row and its entry in the security log are written in one transaction; the mail
//! itself is announced through the outbox and sent by a worker, never inside the transaction.

use api_contract::ApiError;
use authz::roles::{find_role, is_assignable_role, role_label};
use axum::{
    Json,
    extract::{Path, State},
};
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::staff::{
    input,
    model::{StaffAccess, StaffEnvelope, access_by_email, access_for, find_row, get},
    policy::StaffEdit,
    record::security::{record, require_members_permission},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    integrations::security::secrets::seal,
    shared::activity::{self, Entry, esc},
    state::AppState,
};

/// How long an invitation link works.
const INVITATION_DAYS: i32 = 7;

/// The role to invite with, checked before anything is saved; `None` when no invitation was asked
/// for. `asked` is what the body said: nothing, or an invitation that may name a role.
///
/// # Errors
///
/// 403 for a role that may not invite; 400 for a missing address or a role not on the list.
#[allow(clippy::option_option)] // no invitation, one without a role, one with
pub(in crate::staff) fn read_invite(
    access: &Access,
    asked: Option<Option<&str>>,
    email: Option<&str>,
) -> Result<Option<String>, ApiError> {
    let Some(role) = asked else {
        return Ok(None);
    };
    require_members_permission(access, "invite people to sign in")?;
    if email.is_none_or(str::is_empty) {
        return Err(ApiError::invalid(
            "Add an email address to send an invitation.",
        ));
    }
    read_role(role).map(Some)
}

fn read_role(role: Option<&str>) -> Result<String, ApiError> {
    match role {
        Some(role) if is_assignable_role(role) => Ok(role.to_owned()),
        _ => Err(ApiError::invalid("Choose a role from the list.")),
    }
}

/// Creates or refreshes the single open invitation for an address and announces the mail.
pub(crate) async fn issue(
    conn: &mut PgConnection,
    access: &Access,
    secret: &str,
    email: &str,
    role: &str,
) -> Result<(), AppError> {
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let open: bool = sqlx::query_scalar(
        "select exists (select 1 from workspace_invitation where workspace_id = $1 and email = $2)",
    )
    .bind(&access.workspace_id)
    .bind(email)
    .fetch_one(&mut *conn)
    .await?;
    let id: String = sqlx::query_scalar(
        "insert into workspace_invitation (id, workspace_id, email, role, token_hash, invited_by, expires_at, last_sent_at)
         values ($1, $2, $3, $4, encode(sha256(convert_to($5, 'UTF8')), 'hex'), $6,
                 (now() at time zone 'utc') + make_interval(days => $7), now() at time zone 'utc')
         on conflict (workspace_id, email) do update
            set role = excluded.role, token_hash = excluded.token_hash, invited_by = excluded.invited_by,
                expires_at = excluded.expires_at, last_sent_at = excluded.last_sent_at
         returning id",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(email)
    .bind(role)
    .bind(&token)
    .bind(&access.user.id)
    .bind(INVITATION_DAYS)
    .fetch_one(&mut *conn)
    .await?;
    let said = format!(
        "{} {email} as {}",
        if open {
            "sent the invitation again to"
        } else {
            "invited"
        },
        role_label(role)
    );
    let kind = if open {
        "invitation.resent"
    } else {
        "invitation.sent"
    };
    record(
        conn,
        access,
        kind,
        &said,
        &json!({"email": email, "role": role}),
    )
    .await?;
    // The token is a password for as long as the invitation lasts: the outbox row holds it sealed.
    let sealed = seal(&token, secret).map_err(|_| AppError(ApiError::Internal))?;
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: &access.workspace_id,
            topic: "invitation.issued",
            aggregate_type: "invitation",
            aggregate_id: &id,
            payload: &json!({
                "email": email,
                "role": role,
                "roleLabel": role_label(role),
                "inviterName": access.user.name,
                "sealedToken": sealed,
                "expiresInDays": INVITATION_DAYS,
            }),
        },
    )
    .await?;
    Ok(())
}

/// Sends the person an invitation to sign in with the role chosen, or sends it again, in the
/// caller's transaction.
///
/// # Errors
///
/// 403, 404, 400 and 409 as the route documents.
pub(in crate::staff) async fn invite_in(
    conn: &mut PgConnection,
    access: &Access,
    secret: &str,
    id: &str,
    role: Option<&str>,
) -> Result<(), AppError> {
    require_members_permission(access, "invite people to sign in")?;
    let row = find_row(conn, &access.workspace_id, id).await?;
    let role = read_role(role)?;
    if row.email.is_empty() {
        return Err(ApiError::invalid(
            "Add an email address first, so there is somewhere to send it.",
        )
        .into());
    }
    let reach =
        access_by_email(conn, &access.workspace_id, std::slice::from_ref(&row.email)).await?;
    let current = access_for(&reach, &row.email);
    if let StaffAccess::Member { role_label, .. } = &current {
        return Err(ApiError::conflict(
            "already-member",
            format!(
                "{} can already sign in ({role_label}).",
                esc(&row.first_name)
            ),
        )
        .into());
    }
    issue(conn, access, secret, &row.email, &role).await?;
    let lead = if matches!(current, StaffAccess::Invited { .. }) {
        "sent the invitation again"
    } else {
        "invited them to sign in"
    };
    let label = find_role(&role).map_or(role.as_str(), |r| r.label);
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "staff",
            target_id: id,
            kind: "staff.invited",
            summary: format!("{lead} as {} ({})", esc(label), esc(&row.email)),
            details: json!({}),
        },
    )
    .await?;
    Ok(())
}

/// Invite a staff member to sign in, or send the invitation again.
#[utoipa::path(
    post,
    path = "/v1/staff/{id}/invitation",
    tag = "staff",
    params(("id" = String, Path, description = "The staff member")),
    request_body(content = Value, description = "role: the role to sign in as"),
    responses(
        (status = 200, body = StaffEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The caller's role may not invite people", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They can already sign in", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::staff) async fn invite(
    State(state): State<AppState>,
    access: Permitted<StaffEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<StaffEnvelope>, AppError> {
    record_id(&id)?;
    let body = input::role_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    invite_in(conn, &access, &state.auth_secret, &id, body.text("role")).await?;
    let staff = get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(StaffEnvelope { staff }))
}

/// Cancel an invitation that has not been accepted.
#[utoipa::path(
    delete,
    path = "/v1/staff/{id}/invitation",
    tag = "staff",
    params(("id" = String, Path, description = "The staff member")),
    responses(
        (status = 200, body = StaffEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The caller's role may not change who is invited", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such staff member, or no open invitation", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::staff) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<StaffEdit>,
    Path(id): Path<String>,
) -> Result<Json<StaffEnvelope>, AppError> {
    record_id(&id)?;
    require_members_permission(&access, "invite people to sign in")?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find_row(conn, &access.workspace_id, &id).await?;
    let removed: Vec<String> = if row.email.is_empty() {
        Vec::new()
    } else {
        sqlx::query_scalar(
            "delete from workspace_invitation where workspace_id = $1 and lower(email) = $2 returning role",
        )
        .bind(&access.workspace_id)
        .bind(row.email.to_lowercase())
        .fetch_all(&mut *conn)
        .await?
    };
    let Some(role) = removed.first() else {
        return Err(ApiError::not_found("There is no open invitation to cancel.").into());
    };
    let said = format!(
        "withdrew the invitation to {} ({})",
        row.email,
        role_label(role)
    );
    let details = json!({"email": row.email, "role": role, "staffId": id});
    record(conn, &access, "invitation.withdrawn", &said, &details).await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "staff",
            target_id: &id,
            kind: "staff.invitation-cancelled",
            summary: "cancelled their sign-in invitation".to_owned(),
            details: json!({}),
        },
    )
    .await?;
    let staff = get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(StaffEnvelope { staff }))
}
