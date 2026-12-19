//! Setting the zones a card opens, and when.

use std::collections::HashSet;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_campus::cards::card_label;
use domain_core::calendar::{TimeWindow, window_problems};
use persistence::tenant::TenantTx;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::cards::{
    history::events::log_event,
    input,
    model::{CardCredential, credential, no_card},
    policy::CardsEdit,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// A zone asked for, with the window it is given for.
struct Wanted {
    zone_id: String,
    window: TimeWindow,
}

fn text(zone: &Value, name: &str) -> Option<String> {
    zone.get(name).and_then(Value::as_str).map(str::to_owned)
}

fn wanted_of(zone: &Value) -> Wanted {
    Wanted {
        zone_id: text(zone, "zoneId").unwrap_or_default(),
        window: TimeWindow {
            valid_from: text(zone, "validFrom"),
            valid_until: text(zone, "validUntil"),
            weekdays: zone.get("weekdays").and_then(Value::as_i64),
            from_time: text(zone, "fromTime"),
            until_time: text(zone, "untilTime"),
        },
    }
}

/// Checks the zones asked for and replaces what the card opens with them.
async fn rewrite_zones(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    wanted: &[Wanted],
) -> Result<(), AppError> {
    let ids: Vec<&str> = wanted.iter().map(|w| w.zone_id.as_str()).collect();
    let zones: Vec<(String, bool)> = sqlx::query_as(
        "select id, retired_at is not null from card_zone where workspace_id = $1 and id = any($2)",
    )
    .bind(workspace)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    if zones.len() != wanted.len() {
        return Err(ApiError::not_found("One of those zones does not exist.").into());
    }
    let kept_zones: Vec<String> =
        sqlx::query_scalar("select zone_id from card_access where credential_id = $1")
            .bind(id)
            .fetch_all(&mut *conn)
            .await?;
    if zones
        .iter()
        .any(|(zone, retired)| *retired && !kept_zones.contains(zone))
    {
        return Err(ApiError::conflict(
            "zone-retired",
            "A zone that is no longer used cannot be given.",
        )
        .into());
    }
    sqlx::query("delete from card_access where credential_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    for one in wanted {
        sqlx::query(
            "insert into card_access (id, credential_id, zone_id, valid_from, valid_until, weekdays, from_time, until_time)
             values ($1, $2, $3, $4::date, $5::date, $6, $7::time, $8::time)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(id)
        .bind(&one.zone_id)
        .bind(one.window.valid_from.as_deref())
        .bind(one.window.valid_until.as_deref())
        .bind(one.window.weekdays.and_then(|w| i32::try_from(w).ok()))
        .bind(one.window.from_time.as_deref())
        .bind(one.window.until_time.as_deref())
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Set the zones a card opens, and when, written out in full: a zone not listed is taken away. A
/// withdrawn card cannot be given anything, so a withdrawn card never opens again by this route.
#[utoipa::path(
    put,
    path = "/v1/cards/{id}/access",
    tag = "cards",
    params(("id" = String, Path, description = "The card")),
    request_body(content = Value, description = "zones: [{zoneId; validFrom?, validUntil?, weekdays?, fromTime?, untilTime?}]"),
    responses(
        (status = 200, body = CardCredential),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such card or zone", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The card is withdrawn, or a zone is no longer used", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::cards) async fn set_access(
    State(state): State<AppState>,
    access: Permitted<CardsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CardCredential>, AppError> {
    record_id(&id)?;
    let kept = input::access_body(&body)?;
    let wanted: Vec<Wanted> = kept
        .list("zones")
        .map_or_default(|zones| zones.iter().map(wanted_of).collect());
    let distinct: HashSet<&str> = wanted.iter().map(|w| w.zone_id.as_str()).collect();
    if distinct.len() != wanted.len() {
        return Err(ApiError::invalid("A zone is listed twice.").into());
    }
    let problems: Vec<&str> = wanted
        .iter()
        .flat_map(|w| window_problems(&w.window))
        .collect();
    if !problems.is_empty() {
        return Err(ApiError::invalid(problems.join(" ")).into());
    }
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, workspace).await?;
    let card: (String, i32, String) = sqlx::query_as(
        "select status, number, holder_name from card_credential
          where workspace_id = $1 and id = $2 for update",
    )
    .bind(workspace)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(no_card)?;
    if card.0 != "active" {
        return Err(ApiError::conflict(
            "card-withdrawn",
            "A withdrawn card cannot be given anything.",
        )
        .into());
    }
    rewrite_zones(conn, workspace, &id, &wanted).await?;
    log_event(
        conn,
        &access,
        &today,
        "card.access",
        &format!(
            "The zones card {} of {} opens were changed: {} now.",
            card_label(i64::from(card.1)),
            card.2,
            wanted.len()
        ),
    )
    .await?;
    let made = credential(conn, workspace, &id, &today).await?;
    tx.commit().await?;
    Ok(Json(made))
}
