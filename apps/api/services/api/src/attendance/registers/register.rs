//! One group's register for one day: reading it and saving its marks.

use api_contract::ApiError;
use axum::{
    Json,
    extract::State,
    http::{HeaderName, StatusCode, header},
    response::{IntoResponse, Response},
};
use domain_academic::attendance::parse_marks;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;

use crate::attendance::{
    input,
    model::{self},
    policy::{AttendanceEdit, AttendanceView},
    registers::save::{Save, Saved, check_members, commit},
    types::AttendanceRegister,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Params, query_object},
    shared::trace,
    state::AppState,
    timetable::week::place::find_place,
};

const REGISTER_MAX: usize = 500;

/// Marks a response that repeats an earlier one.
pub(in crate::attendance) const REPLAY: HeaderName = HeaderName::from_static("idempotent-replay");

/// The answer to a save that was turned away because the caller read an older register: the
/// register as it now stands, with the problem's members beside it, so the screen can show what
/// changed and the caller can tell why it was refused.
pub(in crate::attendance) fn stale<T: Serialize>(current: &T) -> Response {
    let problem = ApiError::conflict(
        "register-changed",
        "The register has changed since it was opened. Reload it.",
    )
    .problem(&trace::current());
    let mut body = serde_json::to_value(current).unwrap_or(Value::Null);
    if let (Some(map), Ok(Value::Object(extra))) =
        (body.as_object_mut(), serde_json::to_value(&problem))
    {
        for (name, value) in extra {
            map.entry(name).or_insert(value);
        }
    }
    (
        StatusCode::CONFLICT,
        [(header::CONTENT_TYPE, api_contract::problem::MEDIA_TYPE)],
        Json(body),
    )
        .into_response()
}

/// A saved register, marked as a repeat when the batch had already been applied.
pub(in crate::attendance) fn saved<T: Serialize>(register: &T, replay: bool) -> Response {
    if replay {
        (StatusCode::OK, [(REPLAY, "true")], Json(register)).into_response()
    } else {
        (StatusCode::OK, Json(register)).into_response()
    }
}

/// The students of one section (or of a class with none) and how each was marked on a day.
#[utoipa::path(
    get,
    path = "/v1/attendance/register",
    tag = "attendance",
    params(
        ("classId" = Option<String>, Query, description = "The class"),
        ("sectionId" = Option<String>, Query, description = "Its section, if it has any"),
        ("date" = Option<String>, Query, description = "YYYY-MM-DD; today when left out"),
    ),
    responses(
        (status = 200, body = AttendanceRegister),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn register(
    State(state): State<AppState>,
    access: Permitted<AttendanceView>,
    params: Params,
) -> Result<Json<AttendanceRegister>, AppError> {
    let query = input::register_query(&query_object(&params))?;
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    let clock = model::clock(conn, ws).await?;
    let date = model::read_date(query.text("date"), &clock.today, false)?;
    let place = find_place(conn, ws, query.text("classId"), query.text("sectionId")).await?;
    Ok(Json(
        model::register(conn, ws, &clock, &place, &date).await?,
    ))
}

/// Save the marks of one register. Every student named must belong to it; a student left out keeps
/// what they had, and a mark of `null` takes a mark back. The first save takes the register; later
/// saves that change a mark are corrections and need a reason. A save naming an older `revision` is
/// answered 409 with the register as it stands; a `batchId` delivered twice is applied once.
#[utoipa::path(
    put,
    path = "/v1/attendance/register",
    tag = "attendance",
    request_body(content = Value, description = "date, classId, sectionId?, entries [{studentId, status|null, note?}]; revision?, batchId?, reason?"),
    responses(
        (status = 200, body = AttendanceRegister),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The register changed since it was read (the body is the register), or the batch id was used for different marks", body = AttendanceRegister),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::attendance) async fn save_register(
    State(state): State<AppState>,
    access: Permitted<AttendanceEdit>,
    JsonBody(body): JsonBody,
) -> Result<Response, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let day = save_day(tx.conn(), &access, &body).await?;
    tx.commit().await?;
    Ok(match day.outcome {
        Saved::Stale => stale(&day.current),
        Saved::Done { replay } => saved(&day.current, replay),
    })
}

/// A day's register as it stands after a save, and what the save came to.
pub(in crate::attendance) struct DaySaved {
    pub(in crate::attendance) outcome: Saved,
    pub(in crate::attendance) current: AttendanceRegister,
}

/// The save of one day's register inside the caller's transaction, shared by the register route and
/// the sync API so a device and a screen are held to the same rules.
pub(in crate::attendance) async fn save_day(
    conn: &mut PgConnection,
    access: &Access,
    body: &Value,
) -> Result<DaySaved, AppError> {
    let kept = input::register_body(body)?;
    let ws = &access.workspace_id;
    let clock = model::clock(conn, ws).await?;
    let date = model::read_date(kept.text("date"), &clock.today, true)?;
    if date > clock.today {
        return Err(ApiError::invalid("Attendance cannot be marked for a future date.").into());
    }
    let place = find_place(conn, ws, kept.text("classId"), kept.text("sectionId")).await?;
    let entries = parse_marks(kept.0.get("entries"), REGISTER_MAX).map_err(ApiError::invalid)?;
    let options = input::options_of(&kept);
    let scope = model::Scope::Day(&place);
    check_members(conn, ws, scope, &entries).await?;
    let outcome = commit(
        conn,
        &Save {
            access,
            scope,
            date: &date,
            entries: &entries,
            options: &options,
        },
    )
    .await?;
    let current = model::register(conn, ws, &clock, &place, &date).await?;
    Ok(DaySaved { outcome, current })
}
