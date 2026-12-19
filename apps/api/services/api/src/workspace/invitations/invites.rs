//! Inviting people to the team, sending an invitation again, and taking it back.
//!
//! The invitation row, its entry in the security log and the announcement of the mail are written
//! in one transaction; the mail itself is sent by a worker from the outbox, never from here.

use api_contract::ApiError;
use authz::roles::{DEFAULT_ROLE, PORTAL_ROLE, is_assignable_role, role_label};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_institution::workspace::parse_emails;
use domain_operations::integrations::{api_keys::hash_key, tokens::link_token};
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::workspace::{input, model::ISO, policy::SettingsMembers};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Done, JsonBody, record_id},
    integrations::security::secrets::{random_bytes, seal},
    security::{Event, record},
    state::AppState,
};

/// The days an invitation can be accepted.
const INVITATION_DAYS: i32 = 7;
/// Addresses one request may invite.
const MAX_INVITATIONS_PER_REQUEST: usize = 20;
/// What the outbox announces when an invitation is made or sent again.
pub(in crate::workspace) const INVITATION_TOPIC: &str = "invitation.sent";

/// An invitation that has not been accepted.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Invitation {
    /// The invitation.
    pub id: String,
    /// Who it is for.
    pub email: String,
    /// The role they would join in.
    pub role: String,
    /// When the link stops working.
    pub expires_at: String,
    /// Whether it already has.
    pub expired: bool,
    /// When it was last sent.
    pub sent_at: String,
}

/// The open invitations.
#[derive(Debug, Serialize, ToSchema)]
pub struct InvitationList {
    /// In the order they were made.
    pub invitations: Vec<Invitation>,
}

/// An address that was not invited, and why.
#[derive(Debug, Serialize, ToSchema)]
pub struct InvitationSkipped {
    /// The address.
    pub email: String,
    /// Why.
    pub reason: String,
}

/// Who was invited and who was skipped.
#[derive(Debug, Serialize, ToSchema)]
pub struct Invited {
    /// Addresses an invitation was made for.
    pub sent: Vec<String>,
    /// Addresses that already belong to the team.
    pub skipped: Vec<InvitationSkipped>,
}

/// Creates or refreshes the single open invitation for an address, writes the entry in the
/// security log and announces the mail, in the caller's transaction.
pub(in crate::workspace) async fn issue(
    conn: &mut PgConnection,
    access: &Access,
    secret: &str,
    email: &str,
    role: &str,
) -> Result<(), AppError> {
    let token = link_token(&random_bytes(32));
    let (id, inserted): (String, bool) = sqlx::query_as(
        "insert into workspace_invitation (id, workspace_id, email, role, token_hash, invited_by, expires_at, last_sent_at)
         values ($1, $2, $3, $4, $5, $6, (now() at time zone 'utc') + make_interval(days => $7), now() at time zone 'utc')
         on conflict (workspace_id, email) do update
            set role = excluded.role, token_hash = excluded.token_hash, invited_by = excluded.invited_by,
                expires_at = excluded.expires_at, last_sent_at = excluded.last_sent_at
         returning id, (xmax = 0)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(email)
    .bind(role)
    .bind(hash_key(&token))
    .bind(&access.user.id)
    .bind(INVITATION_DAYS)
    .fetch_one(&mut *conn)
    .await?;
    record(
        conn,
        &access.workspace_id,
        &Event {
            kind: if inserted {
                "invitation.sent"
            } else {
                "invitation.resent"
            },
            summary: format!(
                "{} {email} as {}",
                if inserted {
                    "invited"
                } else {
                    "sent the invitation again to"
                },
                role_label(role)
            ),
            details: json!({"email": email, "role": role}),
            actor_id: Some(&access.user.id),
            actor_name: &access.user.name,
        },
    )
    .await?;
    let sealed = seal(&token, secret).map_err(|_| AppError(ApiError::Internal))?;
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: &access.workspace_id,
            topic: INVITATION_TOPIC,
            aggregate_type: "workspace_invitation",
            aggregate_id: &id,
            payload: &json!({
                "email": email,
                "role": role,
                "inviterName": access.user.name,
                "expiresInDays": INVITATION_DAYS,
                "sealedToken": sealed,
            }),
        },
    )
    .await?;
    Ok(())
}

/// Invitations that have not been accepted yet.
#[utoipa::path(
    get,
    path = "/v1/workspace/invitations",
    tag = "workspace",
    responses(
        (status = 200, body = InvitationList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsMembers>,
) -> Result<Json<InvitationList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let invitations = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select i.id, i.email, i.role, to_char(i.expires_at, {ISO}) as expires_at,
                i.expires_at <= (now() at time zone 'utc') as expired,
                to_char(i.last_sent_at, {ISO}) as sent_at
           from workspace_invitation i
          where i.workspace_id = $1 and i.role <> $2
          order by i.created_at asc"
    )))
    .bind(&access.workspace_id)
    .bind(PORTAL_ROLE)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(InvitationList { invitations }))
}

/// The role an invitation is for: the one sent, else the default, and it must be assignable.
fn invited_role(kept: &crate::http::pipe::Kept) -> Result<String, ApiError> {
    use crate::http::Field;
    let role = match kept.field("role") {
        Field::Missing => DEFAULT_ROLE,
        Field::Set(value) => match value.as_str() {
            Some("") => DEFAULT_ROLE,
            Some(text) => text,
            None => return Err(ApiError::invalid("Choose a role from the list.")),
        },
        Field::Null => return Err(ApiError::invalid("Choose a role from the list.")),
    };
    if is_assignable_role(role) {
        Ok(role.to_owned())
    } else {
        Err(ApiError::invalid("Choose a role from the list."))
    }
}

/// Invite people by email.
#[utoipa::path(
    post,
    path = "/v1/workspace/invitations",
    tag = "workspace",
    request_body(content = Value, description = "emails: one to twenty addresses; role?: an assignable role (default staff)"),
    responses(
        (status = 201, description = "Who was invited and who was skipped", body = Invited),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn invite(
    State(state): State<AppState>,
    access: Permitted<SettingsMembers>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Invited>), AppError> {
    let kept = input::invite_body(&body)?;
    let role = invited_role(&kept)?;
    let emails = kept
        .list("emails")
        .cloned()
        .map_or(Value::Null, Value::Array);
    let sorted = parse_emails(&emails);
    if !sorted.invalid.is_empty() {
        return Err(ApiError::invalid(format!(
            "{}: {}",
            if sorted.invalid.len() == 1 {
                "Invalid email"
            } else {
                "Invalid emails"
            },
            sorted.invalid.join(", ")
        ))
        .into());
    }
    if sorted.valid.is_empty() {
        return Err(ApiError::invalid("Enter at least one email address.").into());
    }
    if sorted.valid.len() > MAX_INVITATIONS_PER_REQUEST {
        return Err(ApiError::invalid(format!(
            "Invite at most {MAX_INVITATIONS_PER_REQUEST} people at a time."
        ))
        .into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let members: Vec<String> = sqlx::query_scalar(
        "select lower(u.email) from workspace_member m join \"user\" u on u.id = m.user_id
          where m.workspace_id = $1 and lower(u.email) = any($2)",
    )
    .bind(&access.workspace_id)
    .bind(&sorted.valid)
    .fetch_all(&mut *conn)
    .await?;
    let (already, sent): (Vec<String>, Vec<String>) = sorted
        .valid
        .into_iter()
        .partition(|email| members.contains(email));
    for email in &sent {
        issue(conn, &access, &state.auth_secret, email, &role).await?;
    }
    tx.commit().await?;
    let skipped = already
        .into_iter()
        .map(|email| InvitationSkipped {
            email,
            reason: "Already a member.".to_owned(),
        })
        .collect();
    Ok((StatusCode::CREATED, Json(Invited { sent, skipped })))
}

/// Send an invitation again with a fresh link.
#[utoipa::path(
    post,
    path = "/v1/workspace/invitations/{id}/resend",
    tag = "workspace",
    params(("id" = String, Path, description = "The invitation")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn resend(
    State(state): State<AppState>,
    access: Permitted<SettingsMembers>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let found: Option<(String, String)> = sqlx::query_as(
        "select email, role from workspace_invitation
          where id = $1 and workspace_id = $2 and role <> $3 for update",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(PORTAL_ROLE)
    .fetch_optional(&mut *conn)
    .await?;
    let (email, role) =
        found.ok_or_else(|| ApiError::not_found("That invitation was not found."))?;
    issue(conn, &access, &state.auth_secret, &email, &role).await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}

/// Cancel an invitation.
#[utoipa::path(
    delete,
    path = "/v1/workspace/invitations/{id}",
    tag = "workspace",
    params(("id" = String, Path, description = "The invitation")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::workspace) async fn revoke(
    State(state): State<AppState>,
    access: Permitted<SettingsMembers>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let removed: Option<(String, String)> = sqlx::query_as(
        "delete from workspace_invitation
          where id = $1 and workspace_id = $2 and role <> $3 returning email, role",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(PORTAL_ROLE)
    .fetch_optional(&mut *conn)
    .await?;
    let (email, role) =
        removed.ok_or_else(|| ApiError::not_found("That invitation was not found."))?;
    record(
        conn,
        &access.workspace_id,
        &Event {
            kind: "invitation.withdrawn",
            summary: format!("withdrew the invitation to {email} ({})", role_label(&role)),
            details: json!({"email": email, "role": role}),
            actor_id: Some(&access.user.id),
            actor_name: &access.user.name,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
