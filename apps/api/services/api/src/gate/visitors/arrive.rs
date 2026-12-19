//! Letting a visitor in on their pass.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_campus::{
    canteen::long_date,
    gate::{pass_hash, pass_problem, read_pass},
};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::gate::{
    clock::{STAMP, here},
    history::log::log_event,
    input,
    model::{self, GateVisit},
    policy::GateEdit,
    visitors::visits::BADGE_TAKEN,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::JsonBody,
    state::AppState,
};

const NO_SUCH_PASS: &str = "That pass was not found. Check it, or sign the visitor in by hand.";

/// The appointment a pass belongs to, in this institution only.
struct Found {
    id: String,
    visitor_name: String,
    visitor_phone: String,
    organisation: String,
    purpose: String,
    host_name: String,
    expected_on: String,
    status: String,
}

type FoundRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
);

async fn find(
    conn: &mut PgConnection,
    state: &AppState,
    workspace: &str,
    pass: &str,
) -> Result<Found, AppError> {
    let row: Option<FoundRow> = sqlx::query_as(
        "select id, visitor_name, visitor_phone, organisation, purpose, host_name, expected_on::text, status
           from gate_appointment where workspace_id = $1 and pass_hash = $2",
    )
    .bind(workspace)
    .bind(pass_hash(&state.auth_secret, workspace, pass))
    .fetch_optional(conn)
    .await?;
    let (id, visitor_name, visitor_phone, organisation, purpose, host_name, expected_on, status) =
        row.ok_or_else(|| ApiError::not_found(NO_SUCH_PASS))?;
    Ok(Found {
        id,
        visitor_name,
        visitor_phone,
        organisation,
        purpose,
        host_name,
        expected_on,
        status,
    })
}

/// Let a visitor in on their pass. A pass that does not exist, or is not this institution's, is
/// answered exactly like one that was never issued. A pass that exists but cannot be used says why,
/// so the officer knows whether to send the visitor to reception or let them in by hand. The visit
/// and the use of the pass are one transaction: if the badge is already taken, the pass is still
/// good.
#[utoipa::path(
    post,
    path = "/v1/gate/visits/arrive",
    tag = "gate",
    request_body(content = Value, description = "pass; badgeNo?, idSeen?"),
    responses(
        (status = 201, body = GateVisit),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such pass", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The pass cannot be used, or the badge is taken", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn arrive(
    State(state): State<AppState>,
    access: Permitted<GateEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<GateVisit>), AppError> {
    let kept = input::arrive_body(&body)?;
    let pass = read_pass(kept.text("pass").unwrap_or_default())
        .ok_or_else(|| ApiError::not_found(NO_SUCH_PASS))?;
    let badge = kept.text("badgeNo").unwrap_or_default().to_owned();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let here = here(conn, &access.workspace_id).await?;
    let found = find(conn, &state, &access.workspace_id, &pass).await?;
    if let Some(problem) = pass_problem(&found.status, &found.expected_on, &here.now.day, long_date)
    {
        return Err(ApiError::conflict("pass-unusable", problem).into());
    }
    let used = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update gate_appointment set status = 'used', used_at = {STAMP}, updated_at = now() at time zone 'utc'
          where id = $1 and status = 'expected'"
    )))
    .bind(&found.id)
    .execute(&mut *conn)
    .await?;
    if used.rows_affected() == 0 {
        return Err(ApiError::conflict("pass-used", "That pass has already been used.").into());
    }
    let id = Uuid::new_v4().to_string();
    let inserted = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into gate_visit (id, workspace_id, appointment_id, visitor_name, visitor_phone, organisation,
                purpose, host_name, badge_no, id_seen, arrived_at, arrived_by)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, {STAMP}, $11)"
    )))
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&found.id)
    .bind(&found.visitor_name)
    .bind(&found.visitor_phone)
    .bind(&found.organisation)
    .bind(&found.purpose)
    .bind(&found.host_name)
    .bind(&badge)
    .bind(kept.text("idSeen").unwrap_or_default())
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict("badge-taken", BADGE_TAKEN).into()
        } else {
            error.into()
        });
    }
    let summary = format!(
        "{} came in with a pass{}{}.",
        found.visitor_name,
        if found.host_name.is_empty() {
            String::new()
        } else {
            format!(" to see {}", found.host_name)
        },
        if badge.is_empty() {
            String::new()
        } else {
            format!(", badge {badge}")
        },
    );
    log_event(conn, &access, "pass.used", &summary, None).await?;
    let visit = model::visit(conn, &access.workspace_id, &id, &here.zone, &here.now.day).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(visit)))
}
