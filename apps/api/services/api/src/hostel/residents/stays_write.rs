//! Giving beds, moving residents and ending stays. A bed holds one resident at a time and a
//! resident holds one bed, and the database enforces both with unique indexes over the stays that
//! have not ended, so two desks giving the same bed, or the same resident two beds, cannot both
//! succeed. A move ends the old stay and begins the new one in one transaction, and leaves the
//! history of both.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::calendar::is_day;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::hostel::{
    input,
    model::{bed_missing, owned_bed},
    policy::HostelEdit,
    residents::stays::{HostelStay, stay},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

const BED_TAKEN: &str = "That bed is taken.";
const ALREADY_HOUSED: &str = "They already have a bed.";

/// Which of the two "one at a time" rules a unique violation broke, by the index that refused.
fn broken_rule(error: sqlx::Error) -> AppError {
    let index = error
        .as_database_error()
        .filter(|e| e.code().as_deref() == Some("23505"))
        .and_then(|e| e.constraint().map(str::to_owned));
    match index.as_deref() {
        Some("hostel_allocation_open_student_idx") => {
            ApiError::conflict("already-housed", ALREADY_HOUSED).into()
        }
        Some(_) => ApiError::conflict("bed-taken", BED_TAKEN).into(),
        None => error.into(),
    }
}

fn stay_missing() -> AppError {
    ApiError::not_found("That stay is not in the hostel.").into()
}

fn stay_ended() -> AppError {
    ApiError::conflict("stay-ended", "That stay has already ended.").into()
}

/// Takes hold of the bed, so two desks giving it take turns.
async fn lock_bed(conn: &mut PgConnection, workspace: &str, bed: &str) -> Result<(), AppError> {
    sqlx::query_scalar::<_, String>(
        "select id from hostel_bed where workspace_id = $1 and id = $2 for update",
    )
    .bind(workspace)
    .bind(bed)
    .fetch_optional(conn)
    .await?
    .map(|_| ())
    .ok_or_else(bed_missing)
}

/// Whether a bed can be given out: it, its room and its building are all switched on.
async fn refuse_unavailable(conn: &mut PgConnection, bed: &str) -> Result<(), AppError> {
    let on: Option<bool> = sqlx::query_scalar(
        "select b.active and r.active and bu.active from hostel_bed b
           join hostel_room r on r.id = b.room_id
           join hostel_building bu on bu.id = r.building_id
          where b.id = $1",
    )
    .bind(bed)
    .fetch_optional(conn)
    .await?;
    if on == Some(true) {
        Ok(())
    } else {
        Err(ApiError::conflict("bed-off", "That bed is switched off.").into())
    }
}

/// Begins a stay.
async fn begin(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    bed: &str,
    student: &str,
    started_on: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into hostel_allocation (id, workspace_id, bed_id, student_id, started_on, recorded_by)
         values ($1, $2, $3, $4, $5::date, $6)",
    )
    .bind(id)
    .bind(&access.workspace_id)
    .bind(bed)
    .bind(student)
    .bind(started_on)
    .bind(&access.member_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Give a resident a bed from a day: today unless a day before it is named.
#[utoipa::path(
    post,
    path = "/v1/hostel/allocations",
    tag = "hostel",
    request_body(content = Value, description = "studentId, bedId; startedOn? (not in the future)"),
    responses(
        (status = 201, body = HostelStay),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The bed is taken or switched off, or they have a bed, or have left", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn check_in(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<HostelStay>), AppError> {
    let kept = input::check_in_body(&body)?;
    let (student, bed) = (
        kept.text("studentId").unwrap_or_default(),
        kept.text("bedId").unwrap_or_default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let started_on = kept.text("startedOn").unwrap_or(&today);
    if !is_day(started_on) {
        return Err(ApiError::invalid("Choose a real day.").into());
    }
    if started_on > today.as_str() {
        return Err(ApiError::invalid("A stay cannot begin in the future.").into());
    }
    owned_bed(conn, &access.workspace_id, bed).await?;
    let status: Option<String> =
        sqlx::query_scalar("select status from student where workspace_id = $1 and id = $2")
            .bind(&access.workspace_id)
            .bind(student)
            .fetch_optional(&mut *conn)
            .await?;
    match status.as_deref() {
        None => return Err(ApiError::not_found("That person is not on the register.").into()),
        Some("active") => {}
        Some(_) => {
            return Err(ApiError::conflict(
                "not-on-register",
                "Only someone currently on the register can be given a bed.",
            )
            .into());
        }
    }
    let id = Uuid::new_v4().to_string();
    lock_bed(conn, &access.workspace_id, bed).await?;
    refuse_unavailable(conn, bed).await?;
    begin(conn, &access, &id, bed, student, started_on)
        .await
        .map_err(broken_rule)?;
    let made = stay(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Move a resident to another bed: ends the stay in the old one and begins the next, as of today.
#[utoipa::path(
    post,
    path = "/v1/hostel/allocations/{id}/move",
    tag = "hostel",
    params(("id" = String, Path, description = "The stay")),
    request_body(content = Value, description = "bedId"),
    responses(
        (status = 200, description = "The new stay", body = HostelStay),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The stay has ended, the bed is taken or switched off, or they are in it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn move_to(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    Path(allocation): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<HostelStay>, AppError> {
    record_id(&allocation)?;
    let kept = input::move_body(&body)?;
    let bed = kept.text("bedId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    owned_bed(conn, &access.workspace_id, bed).await?;
    let id = Uuid::new_v4().to_string();
    lock_bed(conn, &access.workspace_id, bed).await?;
    refuse_unavailable(conn, bed).await?;
    let ended: Option<(String, String)> = sqlx::query_as(
        "update hostel_allocation set ended_on = $3::date, ended_by = $4, updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and ended_on is null
          returning student_id, bed_id",
    )
    .bind(&access.workspace_id)
    .bind(&allocation)
    .bind(&today)
    .bind(&access.member_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((student, old_bed)) = ended else {
        let known: bool = sqlx::query_scalar(
            "select exists (select 1 from hostel_allocation where workspace_id = $1 and id = $2)",
        )
        .bind(&access.workspace_id)
        .bind(&allocation)
        .fetch_one(&mut *conn)
        .await?;
        return Err(if known { stay_ended() } else { stay_missing() });
    };
    if old_bed == bed {
        return Err(ApiError::conflict("same-bed", "They are already in that bed.").into());
    }
    begin(conn, &access, &id, bed, &student, &today)
        .await
        .map_err(broken_rule)?;
    let made = stay(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(made))
}

/// End a stay: the resident has left the hostel. Leaves they asked for that have not finished are
/// called off with it, since there is no one left to go on them.
#[utoipa::path(
    post,
    path = "/v1/hostel/allocations/{id}/end",
    tag = "hostel",
    params(("id" = String, Path, description = "The stay")),
    request_body(content = Value, description = "endedOn? (not in the future, not before the stay began)"),
    responses(
        (status = 200, body = HostelStay),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The stay has already ended", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::hostel) async fn check_out(
    State(state): State<AppState>,
    access: Permitted<HostelEdit>,
    Path(allocation): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<HostelStay>, AppError> {
    record_id(&allocation)?;
    let kept = input::check_out_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let before: Option<(String, String, bool)> = sqlx::query_as(
        "select student_id, started_on::text, ended_on is not null from hostel_allocation
          where workspace_id = $1 and id = $2 for update",
    )
    .bind(&access.workspace_id)
    .bind(&allocation)
    .fetch_optional(&mut *conn)
    .await?;
    let (student, started_on, ended) = before.ok_or_else(stay_missing)?;
    if ended {
        return Err(stay_ended());
    }
    let ended_on = kept.text("endedOn").unwrap_or(&today);
    if !is_day(ended_on) {
        return Err(ApiError::invalid("Choose a real day.").into());
    }
    if ended_on > today.as_str() {
        return Err(ApiError::invalid("A stay cannot end in the future.").into());
    }
    if ended_on < started_on.as_str() {
        return Err(ApiError::invalid("A stay cannot end before it began.").into());
    }
    let done = sqlx::query(
        "update hostel_allocation set ended_on = $3::date, ended_by = $4, updated_at = now() at time zone 'utc'
          where workspace_id = $1 and id = $2 and ended_on is null",
    )
    .bind(&access.workspace_id)
    .bind(&allocation)
    .bind(ended_on)
    .bind(&access.member_id)
    .execute(&mut *conn)
    .await?;
    if done.rows_affected() == 0 {
        return Err(stay_ended());
    }
    sqlx::query(
        "update hostel_leave set status = 'cancelled', cancelled_by = $3, cancelled_at = now() at time zone 'utc',
                updated_at = now() at time zone 'utc'
          where workspace_id = $1 and student_id = $2 and status in ('requested', 'approved')
            and returns_on > $4::date",
    )
    .bind(&access.workspace_id)
    .bind(&student)
    .bind(&access.member_id)
    .bind(ended_on)
    .execute(&mut *conn)
    .await?;
    let ended = stay(conn, &access.workspace_id, &allocation).await?;
    tx.commit().await?;
    Ok(Json(ended))
}
