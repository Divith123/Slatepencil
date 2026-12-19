//! The devices signed in as a person, and signing them out.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_institution::profile::{DeviceDto, SessionLike, to_devices};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::current::Current;
use crate::{error::AppError, state::AppState};

/// `YYYY-MM-DD"T"HH24:MI:SS.MS"Z"`, how the legacy printed a timestamp (`toISOString`).
const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A device as the list shows it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignedInDevice {
    /// The session, to sign it out by.
    pub id: String,
    /// `Chrome on macOS`.
    pub label: String,
    /// The address it last came from; empty when the server did not see one.
    pub ip_address: String,
    /// When it signed in.
    pub signed_in_at: String,
    /// When it was last seen.
    pub last_seen_at: String,
    /// Whether it is the device making this request.
    pub current: bool,
}

impl From<DeviceDto> for SignedInDevice {
    fn from(d: DeviceDto) -> Self {
        Self {
            id: d.id,
            label: d.label,
            ip_address: d.ip_address,
            signed_in_at: d.signed_in_at,
            last_seen_at: d.last_seen_at,
            current: d.current,
        }
    }
}

/// The live devices.
#[derive(Debug, Serialize, ToSchema)]
pub struct DeviceList {
    /// The one in use first, then the most recent.
    pub devices: Vec<SignedInDevice>,
}

/// One device signed out.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignedOut {
    /// Always true.
    pub signed_out: bool,
}

/// Every other device signed out.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignedOutOthers {
    /// How many.
    pub signed_out: i64,
}

#[derive(FromRow)]
struct SessionRow {
    id: String,
    token: String,
    user_agent: Option<String>,
    ip_address: Option<String>,
    created_at: String,
    updated_at: String,
    expires_at_ms: i64,
}

/// Sessions that have run out, wherever they belong; the sign-in library never clears them.
async fn purge_expired(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query("delete from session where expires_at <= (now() at time zone 'utc')")
        .execute(conn)
        .await?;
    Ok(())
}

/// The devices signed in as this person, the one in use marked.
#[utoipa::path(
    get,
    path = "/v1/profile/devices",
    tag = "profile",
    responses(
        (status = 200, body = DeviceList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    who: Current,
) -> Result<Json<DeviceList>, AppError> {
    let mut conn = state.pool.acquire().await?;
    purge_expired(&mut conn).await?;
    let rows: Vec<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, token, user_agent, ip_address,
                to_char(created_at, {ISO}) as created_at, to_char(updated_at, {ISO}) as updated_at,
                floor(extract(epoch from expires_at) * 1000)::bigint as expires_at_ms
           from session where user_id = $1"
    )))
    .bind(&who.user.id)
    .fetch_all(&mut *conn)
    .await?;
    let current = rows
        .iter()
        .find(|row| Some(&row.token) == who.token.as_ref())
        .map_or_default(|row| row.id.clone());
    let now_ms: i64 = sqlx::query_scalar(
        "select floor(extract(epoch from (now() at time zone 'utc')) * 1000)::bigint",
    )
    .fetch_one(&mut *conn)
    .await?;
    let sessions: Vec<SessionLike> = rows
        .into_iter()
        .map(|row| SessionLike {
            id: row.id,
            user_agent: row.user_agent,
            ip_address: row.ip_address,
            created_at: row.created_at,
            updated_at: row.updated_at,
            expires_at_ms: row.expires_at_ms,
        })
        .collect();
    let devices = to_devices(&sessions, &current, now_ms)
        .into_iter()
        .map(SignedInDevice::from)
        .collect();
    Ok(Json(DeviceList { devices }))
}

/// Sign out one device, by the id the devices list shows.
#[utoipa::path(
    delete,
    path = "/v1/profile/devices/{id}",
    tag = "profile",
    params(("id" = String, Path, description = "The device (its session)")),
    responses(
        (status = 200, body = SignedOut),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "That device is already signed out", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn sign_out(
    State(state): State<AppState>,
    who: Current,
    Path(id): Path<String>,
) -> Result<Json<SignedOut>, AppError> {
    let removed = sqlx::query("delete from session where id = $1 and user_id = $2")
        .bind(&id)
        .bind(&who.user.id)
        .execute(&state.pool)
        .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::not_found("That device is already signed out.").into());
    }
    Ok(Json(SignedOut { signed_out: true }))
}

/// Sign out every device except the one in use.
#[utoipa::path(
    post,
    path = "/v1/profile/devices/sign-out-others",
    tag = "profile",
    responses(
        (status = 200, body = SignedOutOthers),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn sign_out_others(
    State(state): State<AppState>,
    who: Current,
) -> Result<Json<SignedOutOthers>, AppError> {
    let mut tx = state.pool.begin().await?;
    purge_expired(&mut tx).await?;
    let removed = sqlx::query(
        "delete from session
          where user_id = $1 and token is distinct from $2 and expires_at > (now() at time zone 'utc')",
    )
    .bind(&who.user.id)
    .bind(who.token.as_deref())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(SignedOutOthers {
        signed_out: i64::try_from(removed.rows_affected()).unwrap_or(i64::MAX),
    }))
}
