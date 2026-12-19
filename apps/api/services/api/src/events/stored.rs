//! An event as the database holds it, and the lock that makes a change safe.

use api_contract::ApiError;
use domain_institution::events::{EventFields, EventPhase, phase_of};
use sqlx::PgConnection;

use super::GONE;
use crate::error::AppError;

/// What an event holds in the database, as the rules see it.
#[derive(sqlx::FromRow)]
pub(super) struct Stored {
    pub(super) title: String,
    pub(super) kind: String,
    pub(super) description: String,
    pub(super) venue: String,
    pub(super) audience: String,
    pub(super) starts_on: String,
    pub(super) ends_on: String,
    pub(super) start_time: Option<String>,
    pub(super) end_time: Option<String>,
    pub(super) capacity: Option<i32>,
    pub(super) closes_on: Option<String>,
    pub(super) status: String,
    pub(super) revision: i32,
}

impl Stored {
    pub(super) fn fields(&self) -> EventFields {
        EventFields {
            title: self.title.clone(),
            kind: self.kind.clone(),
            description: self.description.clone(),
            venue: self.venue.clone(),
            audience: self.audience.clone(),
            starts_on: self.starts_on.clone(),
            ends_on: self.ends_on.clone(),
            start_time: self.start_time.clone(),
            end_time: self.end_time.clone(),
            capacity: self.capacity,
            closes_on: self.closes_on.clone(),
        }
    }

    pub(super) fn phase(&self, today: &str) -> EventPhase {
        phase_of(&self.status, &self.starts_on, &self.ends_on, today)
    }
}

/// The event locked for this transaction, so the changes that follow are made on what it is now.
pub(super) async fn lock(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
) -> Result<Stored, AppError> {
    // The row is locked in a statement of its own and read afterwards: a locking select returns the
    // values it computed before it waited.
    let found: Option<String> =
        sqlx::query_scalar("select id from event where id = $1 and workspace_id = $2 for update")
            .bind(id)
            .bind(workspace)
            .fetch_optional(&mut *conn)
            .await?;
    if found.is_none() {
        return Err(ApiError::not_found(GONE).into());
    }
    let stored = sqlx::query_as(
        "select title, kind, description, venue, audience, starts_on::text as starts_on,
                ends_on::text as ends_on, start_time, end_time, capacity, closes_on::text as closes_on,
                status, revision
           from event where id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    Ok(stored)
}
