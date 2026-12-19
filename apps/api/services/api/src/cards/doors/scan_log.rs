//! Reading the scans: the doors, today's count and the record of a day.

use axum::{Json, extract::State};
use domain_campus::cards::{GRANTED_MESSAGE, card_label, denial_message};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::cards::{
    input,
    model::{CardZone, ISO, ZONE_COLUMNS},
    policy::ScansView,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params},
    shared::workspace_now,
    state::AppState,
};

/// How many cards opened a door today, and how many were turned away.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardScansToday {
    /// The day at the institution.
    pub day: String,
    /// Scans that opened a door.
    pub granted: i64,
    /// Scans that were turned away.
    pub denied: i64,
    /// Turned away because the card had been withdrawn: the ones worth a second look.
    pub withdrawn: i64,
}

/// A scan on the record.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardScan {
    /// The scan.
    pub id: String,
    /// When.
    pub at: String,
    /// Whether the door opened.
    pub granted: bool,
    /// Why not.
    pub reason: Option<String>,
    /// What the person at the door was told.
    pub message: String,
    /// The door.
    pub zone_name: String,
    /// The card, if the code named one.
    pub card_label: Option<String>,
    /// Whose card.
    pub holder_name: String,
    /// Who scanned.
    pub actor_name: String,
}

/// The scans of a day.
#[derive(Debug, Serialize, ToSchema)]
pub struct CardScanList {
    /// The day listed.
    pub day: String,
    /// Scans, newest first.
    pub scans: Vec<CardScan>,
    /// How many there are in all.
    pub total: i64,
}

/// The doors a scanner can be set to.
#[derive(Debug, Serialize, ToSchema)]
pub struct ScanZoneList {
    /// By name.
    pub zones: Vec<CardZone>,
}

/// The doors a scanner can be set to.
#[utoipa::path(
    get,
    path = "/v1/scans/zones",
    tag = "cards",
    responses(
        (status = 200, body = ScanZoneList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn zones(
    State(state): State<AppState>,
    access: Permitted<ScansView>,
) -> Result<Json<ScanZoneList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let zones = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {ZONE_COLUMNS} from card_zone
          where workspace_id = $1 and retired_at is null order by name, id"
    )))
    .bind(&access.workspace_id)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(ScanZoneList { zones }))
}

/// How many cards opened a door today, and how many were turned away.
#[utoipa::path(
    get,
    path = "/v1/scans/today",
    tag = "cards",
    responses(
        (status = 200, body = CardScansToday),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn today(
    State(state): State<AppState>,
    access: Permitted<ScansView>,
) -> Result<Json<CardScansToday>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = workspace_now::today(conn, &access.workspace_id).await?;
    let (granted, denied, withdrawn): (i64, i64, i64) = sqlx::query_as(
        "select count(*) filter (where granted), count(*) filter (where not granted),
                count(*) filter (where reason = 'revoked')
           from card_scan where workspace_id = $1 and day = $2::date",
    )
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_one(conn)
    .await?;
    Ok(Json(CardScansToday {
        day,
        granted,
        denied,
        withdrawn,
    }))
}

#[derive(FromRow)]
struct ScanRow {
    id: String,
    at: String,
    granted: bool,
    reason: Option<String>,
    zone_name: String,
    card_number: Option<i32>,
    holder_name: String,
    actor_name: String,
}

/// The scans of a day, newest first.
#[utoipa::path(
    get,
    path = "/v1/scans",
    tag = "cards",
    params(
        ("day" = Option<String>, Query, description = "YYYY-MM-DD; today by default"),
        ("granted" = Option<String>, Query, description = "true or false"),
        ("zoneId" = Option<String>, Query, description = "One door"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = CardScanList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn list(
    State(state): State<AppState>,
    access: Permitted<ScansView>,
    params: Params,
) -> Result<Json<CardScanList>, AppError> {
    let query = input::query(&params, input::scans_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let granted = query.text("granted").map(|g| g == "true");
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = match input::real_day(&query)? {
        Some(day) => day.to_owned(),
        None => workspace_now::today(conn, &access.workspace_id).await?,
    };
    let filter = "workspace_id = $1 and day = $2::date and ($3::boolean is null or granted = $3)
        and ($4::text is null or zone_id = $4)";
    let rows: Vec<ScanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, to_char(at, {ISO}) as at, granted, reason, zone_name, card_number, holder_name, actor_name
           from card_scan where {filter} order by seq desc limit $5 offset $6"
    )))
    .bind(&access.workspace_id)
    .bind(&day)
    .bind(granted)
    .bind(query.text("zoneId"))
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from card_scan where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(&day)
    .bind(granted)
    .bind(query.text("zoneId"))
    .fetch_one(conn)
    .await?;
    let scans = rows
        .into_iter()
        .map(|row| CardScan {
            message: if row.granted {
                GRANTED_MESSAGE.to_owned()
            } else {
                denial_message(row.reason.as_deref().unwrap_or("unknown"), None).to_owned()
            },
            card_label: row.card_number.map(|n| card_label(i64::from(n))),
            id: row.id,
            at: row.at,
            granted: row.granted,
            reason: row.reason,
            zone_name: row.zone_name,
            holder_name: row.holder_name,
            actor_name: row.actor_name,
        })
        .collect();
    Ok(Json(CardScanList { day, scans, total }))
}
