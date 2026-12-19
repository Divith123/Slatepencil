//! `GET /v1/security/events`: the latest changes to who can get into this institution.

use axum::{Json, extract::State};
use domain_core::security::SECURITY_LOG_LIMIT;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{LOCAL_DATE, LOCAL_TIME, ZONE, policy::SettingsSecurity, zone::local};
use crate::{error::AppError, extract::access::Permitted, state::AppState};

/// One change, as the log shows it. The summary reads after the name: "changed Asha's role…".
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SecurityEntry {
    /// The entry.
    pub id: String,
    /// `member.joined`, `member.role-changed`, `member.removed`, `invitation.sent`,
    /// `invitation.resent`, `invitation.withdrawn` or `portal.access-removed`.
    pub kind: String,
    /// What was done, without the doer.
    pub summary: String,
    /// Who did it.
    pub by_name: String,
    /// The date it happened on in the institution's time zone, `YYYY-MM-DD`.
    #[sqlx(rename = "local_date")]
    pub on: String,
    /// The time of day there, `HH:MM`.
    #[sqlx(rename = "local_time")]
    pub time: String,
}

/// The latest entries, newest first.
#[derive(Debug, Serialize, ToSchema)]
pub struct SecurityEvents {
    /// At most 50.
    pub events: Vec<SecurityEntry>,
}

/// The latest changes to who can get into this institution, and only its own.
#[utoipa::path(
    get,
    path = "/v1/security/events",
    tag = "security",
    responses(
        (status = 200, body = SecurityEvents),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<SettingsSecurity>,
) -> Result<Json<SecurityEvents>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let events = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with {ZONE}
         select e.id, e.kind, e.summary, e.actor_name as by_name,
                {} as local_date, {} as local_time
           from security_event e, zone
          where e.workspace_id = $1
          order by e.created_at desc, e.id desc
          limit $2",
        local("e.created_at", LOCAL_DATE),
        local("e.created_at", LOCAL_TIME),
    )))
    .bind(&access.workspace_id)
    .bind(i64::try_from(SECURITY_LOG_LIMIT).unwrap_or(50))
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(SecurityEvents { events }))
}
