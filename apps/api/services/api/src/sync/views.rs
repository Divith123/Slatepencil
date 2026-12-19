//! `GET /v1/sync/bootstrap` and `GET /v1/sync/changes`: what a device may hold and what changed.
//!
//! Three views exist. Each says who may hold it, and the authority fingerprint that a cursor is
//! bound to, so that when the holder's authority changes (a role, or the children a guardian is
//! linked to) every cursor of that view stops working and the device starts again, purging.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Query, State},
};
use persistence::tenant::TenantTx;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{
    cursor::{Cursor, LIFETIME_SECONDS, Refused},
    snapshots::{children, notices, roster},
};
use crate::{
    error::AppError,
    extract::{
        access::Access,
        kinds::{Member, Parent},
    },
    state::AppState,
};

/// The most items one page of a bootstrap or of changes holds.
pub(super) const PAGE: i64 = 100;

const ATTENDANCE_ROSTER: &str = "attendance.roster";
const NOTICES: &str = "notices";
const GUARDIAN_CHILDREN: &str = "guardian.children";

/// One thing a device holds.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SyncItem {
    /// What kind of record this is.
    pub resource_type: String,
    /// Its id.
    pub resource_id: String,
    /// The version the server holds; a device quotes it as `baseVersion` in an operation.
    pub revision: i64,
    /// The record.
    pub payload: Value,
}

/// A page of a view.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    /// The view.
    pub view: String,
    /// What the device holds from now on.
    pub items: Vec<SyncItem>,
    /// Whether another page follows.
    pub has_more: bool,
    /// Ask for the next page with this.
    pub next_page_token: Option<String>,
    /// On the last page: where to read changes from. Opaque; never parse it.
    pub cursor: Option<String>,
}

/// One change since a cursor.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SyncChange {
    /// The position in the log.
    pub seq: i64,
    /// What kind of record.
    pub resource_type: String,
    /// Its id.
    pub resource_id: String,
    /// Its version.
    pub revision: i64,
    /// `upsert`, or `tombstone`: purge the record and everything derived from it.
    pub change: String,
    /// The record, for an upsert.
    pub payload: Option<Value>,
}

/// Changes since a cursor.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    /// The view.
    pub view: String,
    /// In order.
    pub changes: Vec<SyncChange>,
    /// Whether more follow now.
    pub has_more: bool,
    /// Where to read from next.
    pub cursor: String,
}

/// Query of the bootstrap.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BootstrapQuery {
    /// `attendance.roster`, `notices` or `guardian.children`.
    view: String,
    /// From the previous page.
    page_token: Option<String>,
}

/// Query of the changes.
#[derive(Debug, Deserialize)]
pub(super) struct ChangesQuery {
    /// The view.
    view: String,
    /// The cursor of the last bootstrap or changes answer.
    cursor: String,
}

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

fn cursor_invalid(why: &Refused) -> AppError {
    let detail = match why {
        Refused::Unreadable | Refused::NotForYou => "That cursor is not one of yours. Start again.",
        Refused::Expired => "That cursor is too old. Start again.",
        Refused::AuthorityChanged => "What you may see has changed. Start again.",
    };
    AppError(ApiError::conflict("cursor_invalid", detail))
}

/// Who may hold the view, and what their authority over it is right now.
async fn authority(
    state: &AppState,
    access: &Access,
    view: &str,
) -> Result<(String, Option<Parent>), AppError> {
    let portal = authz::roles::is_portal_role(&access.role);
    let (allowed, extra, parent) = match view {
        ATTENDANCE_ROSTER => (
            !portal && authz::roles::can(&access.role, "attendance.edit"),
            String::new(),
            None,
        ),
        NOTICES => (!portal, String::new(), None),
        GUARDIAN_CHILDREN => {
            let parent = Parent::of(state, access.clone()).await?;
            let mut ids: Vec<&str> = parent.children.iter().map(|c| c.id.as_str()).collect();
            ids.sort_unstable();
            (true, ids.join(","), Some(parent))
        }
        _ => return Err(ApiError::invalid("That is not a view of the sync API.").into()),
    };
    if !allowed {
        return Err(
            ApiError::Forbidden("Your role may not hold that view offline.".to_owned()).into(),
        );
    }
    let digest = Sha256::digest(format!("{}|{view}|{extra}", access.role));
    Ok((hex::encode(digest.get(..12).unwrap_or_default()), parent))
}

fn seal(
    state: &AppState,
    access: &Access,
    view: &str,
    authority: &str,
    (q, o): (i64, i64),
) -> Result<String, AppError> {
    Cursor {
        w: access.workspace_id.clone(),
        s: access.user.id.clone(),
        v: view.to_owned(),
        e: authority.to_owned(),
        q,
        o,
        x: now() + LIFETIME_SECONDS,
    }
    .seal(&state.auth_secret)
    .ok_or(AppError(ApiError::Internal))
}

fn open(
    state: &AppState,
    access: &Access,
    view: &str,
    authority: &str,
    text: &str,
) -> Result<Cursor, AppError> {
    Cursor::open(
        text,
        &state.auth_secret,
        now(),
        (&access.workspace_id, &access.user.id, view),
        authority,
    )
    .map_err(|why| cursor_invalid(&why))
}

/// The records a device may hold for a view, a page at a time, and the cursor to read changes from.
#[utoipa::path(
    get,
    path = "/v1/sync/bootstrap",
    tag = "sync",
    params(
        ("view" = String, Query, description = "`attendance.roster`, `notices` or `guardian.children`"),
        ("pageToken" = Option<String>, Query, description = "From the previous page"),
    ),
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 200, body = Bootstrap),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "`cursor_invalid`: start again", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn bootstrap(
    State(state): State<AppState>,
    Member(access): Member,
    Query(query): Query<BootstrapQuery>,
) -> Result<Json<Bootstrap>, AppError> {
    let (authority, parent) = authority(&state, &access, &query.view).await?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let (snapshot, offset) = if let Some(text) = query.page_token.as_deref() {
        let page = open(&state, &access, &query.view, &authority, text)?;
        (page.q, page.o)
    } else {
        let seq: i64 = sqlx::query_scalar(
            "select coalesce(max(seq), 0) from sync_change where workspace_id = $1 and view = $2",
        )
        .bind(&access.workspace_id)
        .bind(&query.view)
        .fetch_one(&mut *conn)
        .await?;
        (seq, 0)
    };
    let mut items = match (query.view.as_str(), &parent) {
        (ATTENDANCE_ROSTER, _) => roster(conn, &access.workspace_id, offset).await?,
        (NOTICES, _) => notices(conn, &access.workspace_id, offset).await?,
        (_, Some(parent)) => children(parent, offset),
        _ => Vec::new(),
    };
    tx.commit().await?;
    let has_more = i64::try_from(items.len()).unwrap_or(i64::MAX) > PAGE;
    items.truncate(usize::try_from(PAGE).unwrap_or(0));
    let taken = i64::try_from(items.len()).unwrap_or(0);
    let (next_page_token, cursor) = if has_more {
        (
            Some(seal(
                &state,
                &access,
                &query.view,
                &authority,
                (snapshot, offset + taken),
            )?),
            None,
        )
    } else {
        (
            None,
            Some(seal(
                &state,
                &access,
                &query.view,
                &authority,
                (snapshot, 0),
            )?),
        )
    };
    Ok(Json(Bootstrap {
        view: query.view,
        items,
        has_more,
        next_page_token,
        cursor,
    }))
}

#[derive(FromRow)]
struct ChangeRow {
    seq: i64,
    resource_type: String,
    resource_id: String,
    revision: i64,
    change: String,
    payload: Option<Value>,
}

/// What changed in a view since a cursor, tombstones included. A cursor issued to someone else, for
/// another view, expired, or from before the caller's authority changed answers `cursor_invalid`.
#[utoipa::path(
    get,
    path = "/v1/sync/changes",
    tag = "sync",
    params(
        ("view" = String, Query, description = "The view"),
        ("cursor" = String, Query, description = "The cursor of the last bootstrap or changes answer"),
    ),
    responses(
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 200, body = Changes),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "`cursor_invalid`: start again", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn changes(
    State(state): State<AppState>,
    Member(access): Member,
    Query(query): Query<ChangesQuery>,
) -> Result<Json<Changes>, AppError> {
    let (authority, _) = authority(&state, &access, &query.view).await?;
    let from = open(&state, &access, &query.view, &authority, &query.cursor)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let rows: Vec<ChangeRow> = sqlx::query_as(
        "select seq, resource_type, resource_id, revision, change, payload from sync_change
          where workspace_id = $1 and view = $2 and seq > $3 order by seq limit $4",
    )
    .bind(&access.workspace_id)
    .bind(&query.view)
    .bind(from.q)
    .bind(PAGE + 1)
    .fetch_all(tx.conn())
    .await?;
    tx.commit().await?;
    let has_more = i64::try_from(rows.len()).unwrap_or(i64::MAX) > PAGE;
    let page: Vec<ChangeRow> = rows
        .into_iter()
        .take(usize::try_from(PAGE).unwrap_or(0))
        .collect();
    let position = page.last().map_or(from.q, |row| row.seq);
    Ok(Json(Changes {
        view: query.view.clone(),
        changes: page
            .into_iter()
            .map(|r| SyncChange {
                seq: r.seq,
                resource_type: r.resource_type,
                resource_id: r.resource_id,
                revision: r.revision,
                change: r.change,
                payload: r.payload,
            })
            .collect(),
        has_more,
        cursor: seal(&state, &access, &query.view, &authority, (position, 0))?,
    }))
}
