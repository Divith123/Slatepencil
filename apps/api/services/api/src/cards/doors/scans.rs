//! The doors: deciding, on every scan, whether a card opens one, and keeping the record of it.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_campus::cards::{
    CardFacts, GRANTED_MESSAGE, card_label, decide_access, denial_message, is_signed, read_payload,
};
use domain_core::calendar::{Moment, TimeWindow};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::cards::{input, policy::ScansEdit};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::JsonBody,
    state::AppState,
};

/// Who a scanned card belongs to, so the person at the door can see it is theirs.
#[derive(Debug, Serialize, ToSchema)]
pub struct ScannedHolder {
    /// `student` or `staff`.
    pub kind: String,
    /// Their name.
    pub name: String,
    /// Their admission number or employee ID.
    pub number: String,
    /// Their class or designation.
    pub group: String,
}

/// Whether a card opened a door.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CardScanResult {
    /// Whether the door opens.
    pub granted: bool,
    /// Why not: `unknown`, `revoked`, `holder_gone`, `not_yet_valid`, `expired`, `zone_closed`,
    /// `no_access` or `outside_hours`.
    pub reason: Option<&'static str>,
    /// What to tell the person at the door.
    pub message: String,
    /// The door.
    pub zone_name: String,
    /// Who the card belongs to; none when the code names no card.
    pub holder: Option<ScannedHolder>,
    /// The number printed on the card.
    pub card_label: Option<String>,
}

/// The day and the time of day at the institution, from one read of the clock so the two can
/// never disagree across midnight.
async fn moment(conn: &mut PgConnection, workspace: &str) -> Result<Moment, sqlx::Error> {
    let (day, time): (String, String) = sqlx::query_as(
        "select to_char(t, 'YYYY-MM-DD'), to_char(t, 'HH24:MI')
           from (select now() at time zone case when exists (select 1 from pg_timezone_names where name = timezone)
                                                then timezone else 'UTC' end as t
                   from workspace where id = $1) x",
    )
    .bind(workspace)
    .fetch_one(conn)
    .await?;
    Ok(Moment { day, time })
}

#[derive(FromRow)]
struct Scanned {
    id: String,
    number: i32,
    status: String,
    revoked_reason: Option<String>,
    valid_from: String,
    valid_until: String,
    student_id: Option<String>,
    staff_id: Option<String>,
    holder_kind: String,
    holder_name: String,
    holder_number: String,
    holder_group: String,
}

/// Whether the person a card belongs to is still at the institution.
async fn holder_active(
    conn: &mut PgConnection,
    workspace: &str,
    card: &Scanned,
) -> Result<bool, sqlx::Error> {
    let status: Option<String> = match (&card.student_id, &card.staff_id) {
        (Some(id), _) => {
            sqlx::query_scalar("select status from student where workspace_id = $1 and id = $2")
                .bind(workspace)
                .bind(id)
                .fetch_optional(conn)
                .await?
        }
        (None, Some(id)) => {
            sqlx::query_scalar(
                "select status from staff_member where workspace_id = $1 and id = $2",
            )
            .bind(workspace)
            .bind(id)
            .fetch_optional(conn)
            .await?
        }
        (None, None) => None,
    };
    Ok(status.is_some_and(|s| s != "former" && s != "left"))
}

#[derive(FromRow)]
struct WindowRow {
    valid_from: Option<String>,
    valid_until: Option<String>,
    weekdays: Option<i32>,
    from_time: Option<String>,
    until_time: Option<String>,
}

/// The window a card has been given for a door, if it has been given it.
async fn window_of(
    conn: &mut PgConnection,
    card: &str,
    zone: &str,
) -> Result<Option<TimeWindow>, sqlx::Error> {
    let row: Option<WindowRow> = sqlx::query_as(
        "select valid_from::text as valid_from, valid_until::text as valid_until, weekdays,
                to_char(from_time, 'HH24:MI') as from_time, to_char(until_time, 'HH24:MI') as until_time
           from card_access where credential_id = $1 and zone_id = $2",
    )
    .bind(card)
    .bind(zone)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|row| TimeWindow {
        valid_from: row.valid_from,
        valid_until: row.valid_until,
        weekdays: row.weekdays.map(i64::from),
        from_time: row.from_time,
        until_time: row.until_time,
    }))
}

/// The card a signed code names, held for the length of the scan.
async fn held_card(
    conn: &mut PgConnection,
    workspace: &str,
    card_id: &str,
) -> Result<Option<Scanned>, sqlx::Error> {
    sqlx::query_as(
        "select id, number, status, revoked_reason, valid_from::text as valid_from,
                valid_until::text as valid_until, student_id, staff_id, holder_kind, holder_name,
                holder_number, holder_group
           from card_credential where workspace_id = $1 and id = $2 for share",
    )
    .bind(workspace)
    .bind(card_id)
    .fetch_optional(conn)
    .await
}

/// What the card is now, and the window it was given for the door.
async fn what_it_is(
    conn: &mut PgConnection,
    workspace: &str,
    card: Option<&Scanned>,
    zone_id: &str,
) -> Result<(Option<CardFacts>, Option<TimeWindow>), sqlx::Error> {
    let Some(card) = card else {
        return Ok((None, None));
    };
    let facts = CardFacts {
        revoked: card.status == "revoked",
        valid_from: card.valid_from.clone(),
        valid_until: card.valid_until.clone(),
        holder_active: holder_active(conn, workspace, card).await?,
    };
    Ok((Some(facts), window_of(conn, &card.id, zone_id).await?))
}

/// A scan to put on the record.
struct Scan<'a> {
    day: &'a str,
    zone: (&'a str, &'a str),
    card: Option<&'a Scanned>,
    reason: Option<&'a str>,
}

async fn record_scan(
    conn: &mut PgConnection,
    access: &Access,
    scan: &Scan<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into card_scan (id, workspace_id, day, at, zone_id, zone_name, credential_id, card_number,
                                holder_name, granted, reason, actor_id, actor_name)
         values ($1, $2, $3::date, now() at time zone 'utc', $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&access.workspace_id)
    .bind(scan.day)
    .bind(scan.zone.0)
    .bind(scan.zone.1)
    .bind(scan.card.map(|c| c.id.as_str()))
    .bind(scan.card.map(|c| c.number))
    .bind(scan.card.map_or_default(|c| c.holder_name.as_str()))
    .bind(scan.reason.is_none())
    .bind(scan.reason)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(())
}

/// Scan a card at a door: does it open?
///
/// Everything about the card is read afresh under a shared lock on its row, in the same
/// transaction that writes the scan, so a card withdrawn a moment ago is withdrawn here, and a
/// withdrawal that arrives while a scan is being decided waits for it: no scan is ever granted
/// after the withdrawal that follows it. A code that is not one of ours, or was not signed by this
/// server for this institution, names no card and is turned away; its signature is compared in
/// constant time, and the server's secret is never written anywhere.
#[utoipa::path(
    post,
    path = "/v1/scans/verify",
    tag = "cards",
    request_body(content = Value, description = "code (what the scanner read), zoneId (the door)"),
    responses(
        (status = 200, description = "Granted or turned away: both are answers", body = CardScanResult),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "That door is not set up for cards", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn verify(
    State(state): State<AppState>,
    access: Permitted<ScansEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardScanResult>, AppError> {
    let kept = input::verify_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let payload = read_payload(kept.text("code").unwrap_or_default());
    let signed = payload
        .as_ref()
        .filter(|p| is_signed(&state.auth_secret, workspace, p));
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let now = moment(conn, workspace).await?;
    let zone: Option<(String, String, bool, bool)> = sqlx::query_as(
        "select id, name, open, retired_at is not null from card_zone where workspace_id = $1 and id = $2",
    )
    .bind(workspace)
    .bind(kept.text("zoneId").unwrap_or_default())
    .fetch_optional(&mut *conn)
    .await?;
    let Some((zone_id, zone_name, zone_open, false)) = zone else {
        return Err(ApiError::not_found("That door is not set up for cards.").into());
    };
    let card = match signed {
        Some(p) => held_card(conn, workspace, &p.card_id).await?,
        None => None,
    };
    let (facts, window) = what_it_is(conn, workspace, card.as_ref(), &zone_id).await?;
    let reason = decide_access(facts.as_ref(), Some(zone_open), window.as_ref(), &now);
    let scan = Scan {
        day: &now.day,
        zone: (&zone_id, &zone_name),
        card: card.as_ref(),
        reason,
    };
    record_scan(conn, &access, &scan).await?;
    tx.commit().await?;
    let message = match reason {
        None => GRANTED_MESSAGE,
        Some(reason) => denial_message(
            reason,
            card.as_ref().and_then(|c| c.revoked_reason.as_deref()),
        ),
    };
    Ok(Json(CardScanResult {
        granted: reason.is_none(),
        reason,
        message: message.to_owned(),
        zone_name,
        card_label: card.as_ref().map(|c| card_label(i64::from(c.number))),
        holder: card.map(|c| ScannedHolder {
            kind: c.holder_kind,
            name: c.holder_name,
            number: c.holder_number,
            group: c.holder_group,
        }),
    }))
}
