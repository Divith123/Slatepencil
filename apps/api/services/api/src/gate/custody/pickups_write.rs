//! Who may collect which child: saying so, and withdrawing it. A permission is never edited or
//! deleted: it is withdrawn, with a reason, and a new one is made, so the record of who was
//! allowed when stays whole.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::{
    canteen::long_date,
    gate::{PermissionDraft, permission_problems},
};
use domain_core::{
    calendar::{TimeWindow, describe_window},
    text::is_js_space,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::gate::{
    clock::{STAMP, here},
    custody::permission_input,
    custody::permission_model::{PickupPermission, permission},
    handover::students::{name_of, on_register},
    history::log::log_event,
    policy::PickupsEdit,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
};

/// The permissions a step made.
#[derive(Debug, Serialize, ToSchema)]
pub struct PickupPermissionsMade {
    /// The new permissions, none when every guardian was already authorised.
    pub permissions: Vec<PickupPermission>,
}

fn non_empty(typed: &str, fallback: &str) -> String {
    if typed.is_empty() { fallback } else { typed }.to_owned()
}

/// What a permission that was just made says, for the log.
struct Said<'a> {
    effect: &'a str,
    person: &'a str,
    note: &'a str,
    window: &'a TimeWindow,
}

/// Writes the log line for a permission that was added.
async fn log_added(
    conn: &mut PgConnection,
    access: &Access,
    student_id: &str,
    said: &Said<'_>,
) -> Result<(), sqlx::Error> {
    let child = name_of(conn, student_id)
        .await?
        .unwrap_or_else(|| "them".to_owned());
    let when = describe_window(said.window, long_date);
    let when = if when.is_empty() {
        String::new()
    } else {
        format!(": {when}")
    };
    let person = said.person;
    let summary = if said.effect == "allow" {
        format!("{person} may collect {child}{when}.")
    } else {
        format!(
            "{person} is barred from collecting {child}{when}. Reason: {}",
            said.note
        )
    };
    log_event(conn, access, "permission.added", &summary, Some(student_id)).await
}

/// Say who may, or may not, collect a child, and when.
#[utoipa::path(
    post,
    path = "/v1/pickups/permissions",
    tag = "gate",
    request_body(content = Value, description = "studentId, effect; guardianId? or personName?, relation?, phone?, idHint?, note?, validFrom?, validUntil?, weekdays?, fromTime?, untilTime?"),
    responses(
        (status = 201, body = PickupPermission),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn add(
    State(state): State<AppState>,
    access: Permitted<PickupsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PickupPermission>), AppError> {
    let kept = permission_input::permission_body(&body)?;
    let text = |name: &str| kept.text(name).unwrap_or_default();
    let student_id = text("studentId");
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    on_register(conn, &access.workspace_id, student_id).await?;
    let (person, relation, phone) = who_they_are(conn, &kept, student_id).await?;
    let window = TimeWindow {
        valid_from: kept.text("validFrom").map(str::to_owned),
        valid_until: kept.text("validUntil").map(str::to_owned),
        weekdays: kept.whole("weekdays"),
        from_time: kept.text("fromTime").map(str::to_owned),
        until_time: kept.text("untilTime").map(str::to_owned),
    };
    let draft = PermissionDraft {
        effect: text("effect"),
        person_name: &person,
        note: text("note"),
        window: &window,
    };
    let problems = permission_problems(&draft);
    if !problems.is_empty() {
        return Err(ApiError::invalid(problems.join(" ")).into());
    }
    let person = person.trim_matches(is_js_space).to_owned();
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into gate_pickup_permission (id, workspace_id, student_id, guardian_id, effect, person_name,
                relation, phone, id_hint, note, valid_from, valid_until, weekdays, from_time, until_time,
                actor_id, actor_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::date, $12::date, $13, $14::time, $15::time, $16, $17)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(student_id)
    .bind(kept.text("guardianId"))
    .bind(text("effect"))
    .bind(&person)
    .bind(&relation)
    .bind(&phone)
    .bind(text("idHint"))
    .bind(text("note"))
    .bind(&window.valid_from)
    .bind(&window.valid_until)
    .bind(window.weekdays.and_then(|w| i32::try_from(w).ok()))
    .bind(&window.from_time)
    .bind(&window.until_time)
    .bind(&access.user.id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    let said = Said {
        effect: text("effect"),
        person: &person,
        note: text("note"),
        window: &window,
    };
    log_added(conn, &access, student_id, &said).await?;
    let now = here(conn, &access.workspace_id).await?.now;
    let made = permission(conn, &access.workspace_id, &id, &now).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// The person a permission names: what was typed, filled in from the guardian picked from the
/// child's own record where the typed text is empty.
async fn who_they_are(
    conn: &mut PgConnection,
    kept: &crate::http::pipe::Kept,
    student_id: &str,
) -> Result<(String, String, String), AppError> {
    let text = |name: &str| kept.text(name).unwrap_or_default().to_owned();
    let (person, relation, phone) = (text("personName"), text("relation"), text("phone"));
    let Some(guardian) = kept.text("guardianId") else {
        return Ok((person, relation, phone));
    };
    let entry: Option<(String, String, String)> = sqlx::query_as(
        "select name, relation, phone from guardian where id = $1 and student_id = $2",
    )
    .bind(guardian)
    .bind(student_id)
    .fetch_optional(conn)
    .await?;
    let (name, kin, number) = entry.ok_or_else(|| {
        ApiError::invalid("That person is not one of this {person}'s {guardian.many}.")
    })?;
    Ok((
        non_empty(&person, &name),
        non_empty(&relation, &kin),
        non_empty(&phone, &number),
    ))
}

/// The guardians on the child's record who hold no live permission yet.
async fn uncovered(
    conn: &mut PgConnection,
    workspace: &str,
    student_id: &str,
) -> Result<Vec<(String, String, String, String)>, sqlx::Error> {
    sqlx::query_as(
        "select g.id, g.name, g.relation, g.phone from guardian g
          where g.student_id = $2
            and not exists (select 1 from gate_pickup_permission p
                             where p.workspace_id = $1 and p.student_id = $2 and p.effect = 'allow'
                               and p.revoked_at is null and p.guardian_id = g.id)
          order by g.created_at, g.id",
    )
    .bind(workspace)
    .bind(student_id)
    .fetch_all(conn)
    .await
}

/// Authorise every guardian on a child's record to collect them, with no limits, for those who do
/// not already hold a live permission. A guardian on the record is not authorised by being there:
/// this is the explicit step that says so, and it is logged. Anyone barred stays barred, since a
/// bar beats a permission.
#[utoipa::path(
    post,
    path = "/v1/pickups/permissions/guardians",
    tag = "gate",
    request_body(content = Value, description = "studentId"),
    responses(
        (status = 201, body = PickupPermissionsMade),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn authorise_guardians(
    State(state): State<AppState>,
    access: Permitted<PickupsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PickupPermissionsMade>), AppError> {
    let kept = permission_input::child_body(&body)?;
    let student_id = kept.text("studentId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    on_register(conn, &access.workspace_id, student_id).await?;
    // Held so two desks authorising the same child's guardians take turns instead of both
    // adding the same people.
    sqlx::query("select 1 from student where workspace_id = $1 and id = $2 for update")
        .bind(&access.workspace_id)
        .bind(student_id)
        .fetch_optional(&mut *conn)
        .await?;
    let missing = uncovered(conn, &access.workspace_id, student_id).await?;
    let mut ids = Vec::with_capacity(missing.len());
    for (guardian, name, relation, phone) in &missing {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "insert into gate_pickup_permission (id, workspace_id, student_id, guardian_id, effect, person_name,
                    relation, phone, actor_id, actor_name)
             values ($1, $2, $3, $4, 'allow', $5, $6, $7, $8, $9)",
        )
        .bind(&id)
        .bind(&access.workspace_id)
        .bind(student_id)
        .bind(guardian)
        .bind(name)
        .bind(relation)
        .bind(phone)
        .bind(&access.user.id)
        .bind(&access.user.name)
        .execute(&mut *conn)
        .await?;
        ids.push(id);
    }
    if !missing.is_empty() {
        let child = name_of(conn, student_id)
            .await?
            .unwrap_or_else(|| "them".to_owned());
        let names: Vec<&str> = missing
            .iter()
            .map(|(_, name, _, _)| name.as_str())
            .collect();
        let summary = format!("{} may collect {child}.", names.join(", "));
        log_event(
            conn,
            &access,
            "permission.added",
            &summary,
            Some(student_id),
        )
        .await?;
    }
    let now = here(conn, &access.workspace_id).await?.now;
    let mut permissions = Vec::with_capacity(ids.len());
    for id in &ids {
        permissions.push(permission(conn, &access.workspace_id, id, &now).await?);
    }
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(PickupPermissionsMade { permissions }),
    ))
}

/// Withdraw a permission or lift a bar, once, with the reason kept on it.
#[utoipa::path(
    post,
    path = "/v1/pickups/permissions/{id}/revoke",
    tag = "gate",
    params(("id" = String, Path, description = "The permission")),
    request_body(content = Value, description = "note"),
    responses(
        (status = 200, body = PickupPermission),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It was already withdrawn", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::gate) async fn revoke(
    State(state): State<AppState>,
    access: Permitted<PickupsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<PickupPermission>, AppError> {
    record_id(&id)?;
    let kept = permission_input::revoke_body(&body)?;
    let note = kept.text("note").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let done: Option<(String, String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update gate_pickup_permission set revoked_at = {STAMP}, revoked_by = $3, revoked_note = $4,
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and revoked_at is null
          returning student_id, effect, person_name"
    )))
    .bind(&access.workspace_id)
    .bind(&id)
    .bind(&access.user.id)
    .bind(note)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((student_id, effect, person)) = done else {
        let known: bool = sqlx::query_scalar(
            "select exists (select 1 from gate_pickup_permission where workspace_id = $1 and id = $2)",
        )
        .bind(&access.workspace_id)
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
        return Err(if known {
            ApiError::conflict(
                "already-withdrawn",
                "That permission was already withdrawn.",
            )
            .into()
        } else {
            crate::gate::custody::permission_model::permission_missing()
        });
    };
    let child = name_of(conn, &student_id)
        .await?
        .unwrap_or_else(|| "them".to_owned());
    let summary = if effect == "allow" {
        format!("{person}'s permission to collect {child} was withdrawn. Reason: {note}")
    } else {
        format!("The bar on {person} collecting {child} was lifted. Reason: {note}")
    };
    log_event(
        conn,
        &access,
        "permission.revoked",
        &summary,
        Some(&student_id),
    )
    .await?;
    let now = here(conn, &access.workspace_id).await?.now;
    let revoked = permission(conn, &access.workspace_id, &id, &now).await?;
    tx.commit().await?;
    Ok(Json(revoked))
}
