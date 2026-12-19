//! Joining the institution an invitation names.
//!
//! The route is public: the link's token is the authority, it is unguessable, only its SHA-256 is
//! stored, and it opens exactly one institution. A person who has no account chooses a name and a
//! password, which makes the account already verified (opening the link proves the address).
//! Someone who already has one must be signed in as the invited address.

use api_contract::ApiError;
use authz::roles::role_label;
use axum::{
    Json,
    extract::{FromRequestParts, Path, State},
    http::request::Parts,
};
use domain_core::{
    security::{PASSWORD_MAX_LENGTH, PASSWORD_MIN_LENGTH},
    text::is_js_space,
};
use domain_institution::password::hash_password;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::workspace::{
    input,
    invitations::invitation::{Found, allow, hash_of, hold, read},
    model::name_of,
};
use crate::{
    error::AppError,
    extract::access::{SessionUser, session_user},
    http::{JsonBody, pipe::Kept},
    integrations::security::secrets::random_bytes,
    security::{Event, record},
    state::AppState,
    storage::Failure,
};

/// The answer to joining.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InvitationJoined {
    /// Always `joined`.
    pub status: &'static str,
    /// Whether an account was made for the address.
    pub account_created: bool,
}

/// Whoever may be signed in; a request without a live session is not refused.
pub(in crate::workspace) struct Visitor(Option<SessionUser>);

impl FromRequestParts<AppState> for Visitor {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        match session_user(state, parts).await {
            Ok(user) => Ok(Self(Some(user))),
            Err(AppError(ApiError::Unauthenticated(_))) => Ok(Self(None)),
            Err(other) => Err(other),
        }
    }
}

/// Who is joining.
enum Who {
    /// An account that exists and is signed in on this request.
    Existing(String),
    /// A person with no account yet: the one to make, with the hash of the password they chose.
    Newcomer {
        id: String,
        name: String,
        password_hash: String,
    },
}

fn not_valid() -> ApiError {
    ApiError::not_found("This invitation is not valid.")
}

fn expired() -> Failure {
    Failure::gone("This invitation has expired. Ask for a new one.")
}

/// A new person's name and password, read from the body.
fn newcomer(kept: &Kept) -> Result<(String, String), ApiError> {
    let name = kept
        .text("name")
        .unwrap_or_default()
        .trim_matches(is_js_space)
        .to_owned();
    if !(2..=80).contains(&name.encode_utf16().count()) {
        return Err(ApiError::invalid("Enter your name."));
    }
    let password = kept.text("password").unwrap_or_default().to_owned();
    if !(PASSWORD_MIN_LENGTH..=PASSWORD_MAX_LENGTH).contains(&password.encode_utf16().count()) {
        return Err(ApiError::invalid(format!(
            "Use a password between {PASSWORD_MIN_LENGTH} and {PASSWORD_MAX_LENGTH} characters."
        )));
    }
    Ok((name, password))
}

/// The credential hash of a new account. It takes a while and some memory, so it is computed off
/// the request's thread and before any transaction is open.
async fn hashed(password: String) -> Result<String, Failure> {
    let mut salt = [0_u8; 16];
    salt.copy_from_slice(&random_bytes(16));
    tokio::task::spawn_blocking(move || hash_password(&password, &salt))
        .await
        .map_err(|_| Failure::from(ApiError::Internal))?
        .map_err(|_| Failure::from(ApiError::Internal))
}

/// Decides who is joining, and refuses what the legacy refused: an address that has an account
/// is joined only by that account, signed in.
async fn identify(
    state: &AppState,
    Visitor(signed_in): Visitor,
    invitation: &Found,
    kept: &Kept,
) -> Result<Who, Failure> {
    let existing: Option<String> =
        sqlx::query_scalar(r#"select id from "user" where lower(email) = $1"#)
            .bind(&invitation.email)
            .fetch_optional(&state.pool)
            .await?;
    if let Some(found) = existing {
        let signed_in = signed_in.ok_or_else(|| {
            ApiError::Unauthenticated("Sign in to accept this invitation.".to_owned())
        })?;
        if signed_in.id != found {
            return Err(ApiError::Forbidden(format!(
                "Sign in as {} to accept this invitation.",
                invitation.email
            ))
            .into());
        }
        return Ok(Who::Existing(found));
    }
    let (name, password) = newcomer(kept)?;
    Ok(Who::Newcomer {
        id: Uuid::new_v4().simple().to_string(),
        name,
        password_hash: hashed(password).await?,
    })
}

/// A verified account with a password, as the sign-in library makes one.
async fn create_account(
    conn: &mut PgConnection,
    id: &str,
    email: &str,
    name: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "user" (id, name, email, email_verified, created_at, updated_at)
           values ($1, $2, $3, true, now() at time zone 'utc', now() at time zone 'utc')"#,
    )
    .bind(id)
    .bind(name)
    .bind(email)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "insert into account (id, account_id, provider_id, user_id, password, created_at, updated_at)
         values ($1, $2, 'credential', $2, $3, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().simple().to_string())
    .bind(id)
    .bind(password_hash)
    .execute(conn)
    .await?;
    Ok(())
}

/// Someone who already belongs keeps the role they have; anyone else joins, whatever other
/// institutions they are in, and the next thing they open is this one. The invitation is used up
/// either way, and the log hears of it only when someone joined.
async fn join(conn: &mut PgConnection, invitation: &Found, user_id: &str) -> Result<(), AppError> {
    let joined: Option<String> = sqlx::query_scalar(
        "insert into workspace_member (id, workspace_id, user_id, role, last_active_at, created_at, updated_at)
         values ($1, $2, $3, $4, now() at time zone 'utc', now() at time zone 'utc', now() at time zone 'utc')
         on conflict (workspace_id, user_id) do nothing returning id",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&invitation.workspace_id)
    .bind(user_id)
    .bind(&invitation.role)
    .fetch_optional(&mut *conn)
    .await?;
    sqlx::query("delete from workspace_invitation where id = $1 and workspace_id = $2")
        .bind(&invitation.id)
        .bind(&invitation.workspace_id)
        .execute(&mut *conn)
        .await?;
    if let Some(member_id) = joined {
        let name = name_of(conn, user_id).await?;
        record(
            conn,
            &invitation.workspace_id,
            &Event {
                kind: "member.joined",
                summary: format!("joined as {} by invitation", role_label(&invitation.role)),
                details: json!({"memberId": member_id, "role": invitation.role, "invitedBy": invitation.invited_by}),
                actor_id: Some(user_id),
                actor_name: &name,
            },
        )
        .await?;
    }
    Ok(())
}

/// Whether the person already belongs to the institution an invitation was for.
async fn belongs(
    conn: &mut PgConnection,
    workspace_id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "select exists (select 1 from workspace_member where workspace_id = $1 and user_id = $2)",
    )
    .bind(workspace_id)
    .bind(user_id)
    .fetch_one(conn)
    .await
}

/// Uses the invitation up and adds the person, in one transaction.
///
/// The invitation is held first and read again once held, so a link that was taken back, sent
/// again (the old link then names nothing) or used by someone else while the password was being
/// hashed is not honoured. The one exception is the same account using it twice: it already
/// belongs, so the second answer is the same as the first.
async fn complete(
    state: &AppState,
    hash: &str,
    invitation: &Found,
    who: Who,
) -> Result<(), Failure> {
    let mut tx = state.pool.begin().await?;
    allow(&mut tx, hash).await?;
    let Some(held) = hold(&mut tx, &invitation.id, hash).await? else {
        let again = match &who {
            Who::Existing(user_id) => belongs(&mut tx, &invitation.workspace_id, user_id).await?,
            Who::Newcomer { .. } => false,
        };
        return if again {
            Ok(())
        } else {
            Err(not_valid().into())
        };
    };
    if held.expired {
        return Err(expired());
    }
    sqlx::query("select set_config('app.workspace_id', $1, true)")
        .bind(&held.workspace_id)
        .execute(&mut *tx)
        .await?;
    let user_id = match who {
        Who::Existing(user_id) => user_id,
        Who::Newcomer {
            id,
            name,
            password_hash,
        } => {
            create_account(&mut tx, &id, &held.email, &name, &password_hash).await?;
            id
        }
    };
    join(&mut tx, &held, &user_id).await?;
    tx.commit().await?;
    Ok(())
}

/// Join the institution an invitation is for.
///
/// Public on purpose: the token authorises joining its own institution only (see the module
/// notes). The password is hashed the way the sign-in library hashes it, so the new account signs
/// in there.
#[utoipa::path(
    post,
    path = "/v1/invitations/{token}/accept",
    tag = "workspace",
    params(("token" = String, Path, description = "The token in the link")),
    request_body(content = Value, description = "name and password, for a person who has no account yet"),
    responses(
        (status = 200, body = InvitationJoined),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, description = "Sign in to accept: the address already has an account", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Signed in as someone else", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such invitation", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 410, description = "The invitation has expired", body = api_contract::Problem, content_type = "application/problem+json"),
    )
)]
pub(in crate::workspace) async fn accept(
    State(state): State<AppState>,
    visitor: Visitor,
    Path(token): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<InvitationJoined>, Failure> {
    let kept = input::accept_body(&body)?;
    let hash = hash_of(&token).ok_or_else(not_valid)?;
    let invitation = {
        let mut tx = state.pool.begin().await?;
        allow(&mut tx, &hash).await?;
        read(&mut tx, &hash).await?
    }
    .ok_or_else(not_valid)?;
    if invitation.expired {
        return Err(expired());
    }
    let who = identify(&state, visitor, &invitation, &kept).await?;
    let account_created = matches!(who, Who::Newcomer { .. });
    complete(&state, &hash, &invitation, who).await?;
    Ok(Json(InvitationJoined {
        status: "joined",
        account_created,
    }))
}
