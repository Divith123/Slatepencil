//! Inviting guardians to the parent portal by the email on their record. One address is mailed once
//! however many records carry it; the mail itself is announced through the outbox by the staff
//! module's `issue`, so nothing is sent here.

use std::collections::HashMap;

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_institution::portal::{InviteContext, invite_block};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::portal::account::access::{PORTAL_ROLE, Pending, email_key, invitations, memberships};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::JsonBody,
    shared::activity::{self, Entry, esc},
    shared::policies::StudentsEdit,
    staff::issue_invitation,
    state::AppState,
};

const MAX_INVITES: usize = 50;

/// A guardian who was not invited, and why.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InviteSkipped {
    /// The guardian record.
    pub guardian_id: String,
    /// Their name, or empty when the record was not found.
    pub name: String,
    /// Why not.
    pub reason: String,
}

/// What an invitation round did.
#[derive(Debug, Serialize, ToSchema)]
pub struct InviteResult {
    /// How many addresses were mailed.
    pub sent: usize,
    /// Those who were not invited.
    pub skipped: Vec<InviteSkipped>,
}

#[derive(FromRow)]
struct GuardianRow {
    id: String,
    name: String,
    email: String,
    student_id: String,
}

/// Invites each guardian whose address may be invited, once per address; the others are skipped
/// with their reason. Returns the addresses invited.
async fn invite_each(
    conn: &mut PgConnection,
    (access, secret): (&Access, &str),
    (ids, found): (&[String], &[GuardianRow]),
    (accounts, pending): (&HashMap<String, String>, &Pending),
    skipped: &mut Vec<InviteSkipped>,
) -> Result<Vec<String>, AppError> {
    let mut mailed: Vec<String> = Vec::new();
    for id in ids {
        let Some(row) = found.iter().find(|row| &row.id == id) else {
            continue;
        };
        let key = email_key(&row.email);
        let is_portal = |role: &String| role == PORTAL_ROLE;
        let reason = invite_block(&InviteContext {
            has_email: !key.is_empty(),
            membership_is_portal: accounts.get(&key).map(is_portal),
            invitation_is_portal: pending.get(&key).map(|(role, _)| is_portal(role)),
        });
        if let Some(reason) = reason {
            skipped.push(InviteSkipped {
                guardian_id: row.id.clone(),
                name: row.name.clone(),
                reason: reason.to_owned(),
            });
            continue;
        }
        if mailed.contains(&key) {
            continue;
        }
        issue_invitation(conn, access, secret, &key, PORTAL_ROLE).await?;
        mailed.push(key);
        activity::log(
            conn,
            access,
            &Entry {
                target_type: "student",
                target_id: &row.student_id,
                kind: "portal.invited",
                summary: format!("invited {} to the parent portal", esc(&row.name)),
                details: json!({}),
            },
        )
        .await?;
    }
    Ok(mailed)
}

/// Invite guardians to the parent portal by the email on their record. One address is mailed once
/// however many records carry it.
#[utoipa::path(
    post,
    path = "/v1/portal-access/invitations",
    tag = "portal",
    request_body(content = Value, description = "guardianIds: up to 50 guardian records"),
    responses(
        (status = 201, body = InviteResult),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::portal) async fn invite(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<InviteResult>), AppError> {
    let kept = crate::portal::input::invite_body(&body)?;
    let mut ids: Vec<String> = Vec::new();
    for id in kept
        .list("guardianIds")
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
    {
        if !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_owned());
        }
    }
    if ids.is_empty() {
        return Err(ApiError::invalid("Choose who to invite.").into());
    }
    if ids.len() > MAX_INVITES {
        return Err(
            ApiError::invalid(format!("Invite at most {MAX_INVITES} people at a time.")).into(),
        );
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let found: Vec<GuardianRow> = sqlx::query_as(
        "select g.id, g.name, g.email, g.student_id from guardian g join student s on s.id = g.student_id
          where g.id = any($1) and s.workspace_id = $2",
    )
    .bind(&ids)
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut skipped: Vec<InviteSkipped> = ids
        .iter()
        .filter(|id| !found.iter().any(|row| &row.id == *id))
        .map(|id| InviteSkipped {
            guardian_id: id.clone(),
            name: String::new(),
            reason: "That {guardian} was not found.".to_owned(),
        })
        .collect();
    let mut keys: Vec<String> = Vec::new();
    for key in found.iter().map(|row| email_key(&row.email)) {
        if !key.is_empty() && !keys.contains(&key) {
            keys.push(key);
        }
    }
    let accounts = memberships(conn, &access.workspace_id, &keys).await?;
    let pending = invitations(conn, &access.workspace_id, &keys).await?;
    let mailed = invite_each(
        conn,
        (&access, &state.auth_secret),
        (&ids, &found),
        (&accounts, &pending),
        &mut skipped,
    )
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(InviteResult {
            sent: mailed.len(),
            skipped,
        }),
    ))
}
