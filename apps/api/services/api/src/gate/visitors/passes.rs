//! Visits planned ahead, and the pass each one brings. The pass is shown once, when it is issued,
//! and only a keyed hash of it is kept. It is good for one arrival on its own day: using it moves
//! the appointment from `expected` to `used` in a single conditional update, so two officers
//! scanning the same pass at once cannot both let the visitor in.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::{
    canteen::long_date,
    gate::{format_pass, new_pass, pass_hash, pass_tail},
};
use domain_core::calendar::is_day;
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::gate::{
    clock::here,
    history::log::log_event,
    input,
    model::{self, GateAppointment, IssuedPass, appointment_select},
    policy::{GateEdit, GateView},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::{JsonBody, Params, query_object, record_id},
    state::AppState,
};

/// A new pass colliding with one that exists is a one-in-a-quadrillion event; this is just a bound.
const ATTEMPTS: usize = 3;

/// The visits planned for a day.
#[derive(Debug, Serialize, ToSchema)]
pub struct GateAppointmentList {
    /// The day, `YYYY-MM-DD`.
    pub day: String,
    /// The visits, in the order they are expected.
    pub appointments: Vec<GateAppointment>,
}

/// Twelve random letters for a pass, from the operating system's generator: a version 4 UUID holds
/// 13 whole random bytes (its version and variant bits are fixed), and those are what is used.
fn pass_letters() -> String {
    let mut bytes = Vec::with_capacity(16);
    while bytes.len() < 12 {
        let id = Uuid::new_v4().into_bytes();
        bytes.extend_from_slice(id.get(..6).unwrap_or_default());
        bytes.extend_from_slice(id.get(9..).unwrap_or_default());
    }
    new_pass(&bytes)
}

/// The visits planned for a day, the earliest first (those with no time last).
#[utoipa::path(
    get,
    path = "/v1/gate/appointments",
    tag = "gate",
    params(("day" = Option<String>, Query, description = "`YYYY-MM-DD`; today by default")),
    responses(
        (status = 200, body = GateAppointmentList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn list(
    State(state): State<AppState>,
    access: Permitted<GateView>,
    params: Params,
) -> Result<Json<GateAppointmentList>, AppError> {
    let query = input::appointments_query(&query_object(&params))?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let day = match query.text("day") {
        Some(day) if is_day(day) => day.to_owned(),
        Some(_) => return Err(ApiError::invalid("Use a date written as YYYY-MM-DD.").into()),
        None => here(conn, &access.workspace_id).await?.now.day,
    };
    let appointments = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where a.workspace_id = $1 and a.expected_on = $2::date
          order by a.expected_from asc nulls last, a.visitor_name asc, a.id",
        appointment_select()
    )))
    .bind(&access.workspace_id)
    .bind(&day)
    .fetch_all(conn)
    .await?;
    Ok(Json(GateAppointmentList { day, appointments }))
}

/// Plan a visit and give the visitor a pass. The pass is in this reply and nowhere else.
#[utoipa::path(
    post,
    path = "/v1/gate/appointments",
    tag = "gate",
    request_body(content = Value, description = "visitorName, purpose, expectedOn; visitorPhone?, organisation?, hostName?, expectedFrom?, expectedUntil?"),
    responses(
        (status = 201, body = IssuedPass),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A pass could not be made", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn issue(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<IssuedPass>), AppError> {
    let kept = input::appointment_body(&body)?;
    let text = |name: &str| kept.text(name).unwrap_or_default().to_owned();
    let on = text("expectedOn");
    if !is_day(&on) {
        return Err(ApiError::invalid("Choose the day of the visit.").into());
    }
    let (from, until) = (kept.text("expectedFrom"), kept.text("expectedUntil"));
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let today = here(tx.conn(), &access.workspace_id).await?.now.day;
    drop(tx);
    if on < today {
        return Err(ApiError::invalid("A visit cannot be planned for a past day.").into());
    }
    if let (Some(from), Some(until)) = (from, until)
        && until <= from
    {
        return Err(ApiError::invalid("The visit must end after it starts.").into());
    }
    for attempt in 1..=ATTEMPTS {
        let pass = pass_letters();
        match plan(&state, &access, &kept_fields(&kept), &pass).await {
            Ok(appointment) => {
                let pass = format_pass(&pass);
                return Ok((StatusCode::CREATED, Json(IssuedPass { appointment, pass })));
            }
            Err(Planned::Clash) if attempt < ATTEMPTS => {}
            Err(Planned::Clash) => break,
            Err(Planned::Failed(error)) => return Err(error),
        }
    }
    Err(ApiError::conflict("pass-not-made", "A pass could not be made. Try again.").into())
}

/// What a visit being planned says, as text.
struct Fields {
    name: String,
    phone: String,
    organisation: String,
    purpose: String,
    host: String,
    on: String,
    from: Option<String>,
    until: Option<String>,
}

fn kept_fields(kept: &crate::http::pipe::Kept) -> Fields {
    let text = |name: &str| kept.text(name).unwrap_or_default().to_owned();
    Fields {
        name: text("visitorName"),
        phone: text("visitorPhone"),
        organisation: text("organisation"),
        purpose: text("purpose"),
        host: text("hostName"),
        on: text("expectedOn"),
        from: kept.text("expectedFrom").map(str::to_owned),
        until: kept.text("expectedUntil").map(str::to_owned),
    }
}

enum Planned {
    /// The pass collided with one that exists.
    Clash,
    Failed(AppError),
}

impl<E: Into<AppError>> From<E> for Planned {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

/// Writes the appointment and its log line in one transaction.
async fn plan(
    state: &AppState,
    access: &Access,
    f: &Fields,
    pass: &str,
) -> Result<GateAppointment, Planned> {
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let inserted = sqlx::query(
        "insert into gate_appointment (id, workspace_id, visitor_name, visitor_phone, organisation, purpose,
                host_name, expected_on, expected_from, expected_until, pass_hash, pass_tail, actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8::date, $9::time, $10::time, $11, $12, $13, $14)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&f.name)
    .bind(&f.phone)
    .bind(&f.organisation)
    .bind(&f.purpose)
    .bind(&f.host)
    .bind(&f.on)
    .bind(&f.from)
    .bind(&f.until)
    .bind(pass_hash(&state.auth_secret, &access.workspace_id, pass))
    .bind(pass_tail(pass))
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    match inserted {
        Err(error) if is_unique_violation(&error) => return Err(Planned::Clash),
        other => other?,
    };
    let summary = format!(
        "A pass for {} on {}, ending {}.",
        f.name,
        long_date(&f.on),
        pass_tail(pass)
    );
    log_event(conn, access, "pass.issued", &summary, None).await?;
    let made = model::appointment(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(made)
}

/// Call off a visit that has not happened, which stops its pass working.
#[utoipa::path(
    post,
    path = "/v1/gate/appointments/{id}/cancel",
    tag = "gate",
    params(("id" = String, Path, description = "The visit")),
    responses(
        (status = 200, body = GateAppointment),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They have already come in, or the visit was called off", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn cancel(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    Path(id): Path<String>,
) -> Result<Json<GateAppointment>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let called: Option<(String, String)> = sqlx::query_as(
        "update gate_appointment set status = 'cancelled', updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and status = 'expected'
          returning visitor_name, expected_on::text",
    )
    .bind(&access.workspace_id)
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((name, on)) = called else {
        let status: Option<String> = sqlx::query_scalar(
            "select status from gate_appointment where workspace_id = $1 and id = $2",
        )
        .bind(&access.workspace_id)
        .bind(&id)
        .fetch_optional(&mut *conn)
        .await?;
        return Err(match status.as_deref() {
            None => ApiError::not_found("That visit is not in the gate's record.").into(),
            Some("used") => {
                ApiError::conflict("already-came-in", "They have already come in.").into()
            }
            Some(_) => {
                ApiError::conflict("already-called-off", "That visit was already called off.")
                    .into()
            }
        });
    };
    let summary = format!("The visit of {name} on {} was called off.", long_date(&on));
    log_event(conn, &access, "pass.cancelled", &summary, None).await?;
    let cancelled = model::appointment(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(cancelled))
}
