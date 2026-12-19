//! Letting a request through when it carries a key that exists, has not been revoked, has not
//! passed its last day (counted in the institution's own time zone) and holds a scope the route
//! needs. A key replaced by a rotation keeps working until its grace ends. The key is looked up by
//! its hash, so the database never holds anything a leak of it could be used from.

use api_contract::ApiError;
use axum::http::HeaderMap;
use domain_operations::integrations::api_keys::{bearer_of, hash_key};
use sqlx::{FromRow, types::Json};

use super::error::RosterError;
use crate::state::AppState;

/// The system a request came from.
#[derive(Debug, Clone)]
pub(super) struct ApiClient {
    /// The institution the key belongs to: the only one this request may read.
    pub workspace_id: String,
    /// What the key may read.
    pub scopes: Vec<String>,
}

#[derive(FromRow)]
struct Found {
    id: String,
    workspace_id: String,
    scopes: Json<Vec<String>>,
    revoked: bool,
    expired: bool,
    recently_used: bool,
}

fn refuse(message: &str) -> RosterError {
    RosterError(ApiError::Unauthenticated(message.to_owned()).into())
}

/// Identifies the caller by its key and checks it may read what the route serves (any one of
/// `needed`).
pub(super) async fn authenticate(
    state: &AppState,
    headers: &HeaderMap,
    needed: &[&str],
) -> Result<ApiClient, RosterError> {
    let header = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    let key =
        bearer_of(header).ok_or_else(|| refuse("Send the key as Authorization: Bearer <key>."))?;
    let hash = hash_key(&key);
    let mut tx = state.pool.begin().await?;
    // The key is the credential: it names the institution, so the lookup is allowed to see the one
    // row that holds its hash (see `rls/parts/platform/integrations.sql`).
    sqlx::query("select set_config('app.key_hash', $1, true)")
        .bind(&hash)
        .execute(&mut *tx)
        .await?;
    let found: Option<Found> = sqlx::query_as(
        "select c.id, c.workspace_id, c.scopes, c.revoked_at is not null as revoked,
                coalesce(c.expires_on < (now() at time zone case when exists (select 1 from pg_timezone_names where name = w.timezone)
                                                                   then w.timezone else 'UTC' end)::date, false) as expired,
                coalesce(c.last_used_at > (now() at time zone 'utc') - interval '1 minute', false) as recently_used
           from integration_client c join workspace w on w.id = c.workspace_id
          where c.key_hash = $1
             or (c.previous_key_hash = $1 and c.previous_key_until > (now() at time zone 'utc'))
          limit 1",
    )
    .bind(&hash)
    .fetch_optional(&mut *tx)
    .await?;
    let found = found.ok_or_else(|| refuse("That key is not valid."))?;
    if found.revoked {
        return Err(refuse("That key was revoked."));
    }
    if found.expired {
        return Err(refuse("That key has expired."));
    }
    if !needed
        .iter()
        .any(|scope| found.scopes.0.iter().any(|s| s == scope))
    {
        return Err(RosterError(
            ApiError::Forbidden("That key was not given access to this.".to_owned()).into(),
        ));
    }
    // Marking the key as touched is for the owner's page: a failure here changes nothing.
    if !found.recently_used {
        let touched = async {
            sqlx::query("select set_config('app.workspace_id', $1, true)")
                .bind(&found.workspace_id)
                .execute(&mut *tx)
                .await?;
            sqlx::query(
                "update integration_client set last_used_at = now() at time zone 'utc'
                  where id = $1 and (last_used_at is null or last_used_at < (now() at time zone 'utc') - interval '1 minute')",
            )
            .bind(&found.id)
            .execute(&mut *tx)
            .await
        };
        if let Err(error) = touched.await {
            tracing::warn!(%error, "could not mark an API key as used");
        }
    }
    tx.commit().await?;
    Ok(ApiClient {
        workspace_id: found.workspace_id,
        scopes: found.scopes.0,
    })
}
