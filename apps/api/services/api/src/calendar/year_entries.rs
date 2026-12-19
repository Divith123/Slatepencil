//! The entry routes addressed through an academic year, as the year settings use them. They share
//! the calendar's one writer.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::{
    entries::{EventEnvelope, add, change, drop_entry},
    input,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Done, JsonBody, record_id},
    shared::policies::SettingsWorkspace,
    state::AppState,
};

/// Add a holiday, exam or event to a year's calendar.
#[utoipa::path(
    post,
    path = "/v1/academic-years/{id}/events",
    tag = "academic",
    params(("id" = String, Path, description = "The year")),
    request_body(content = Value, description = "As a calendar entry; `eventType` may name the type"),
    responses(
        (status = 201, body = EventEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn year_create(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(year): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<EventEnvelope>), AppError> {
    record_id(&year)?;
    let wanted = input::entry(&body, true)?;
    Ok((
        StatusCode::CREATED,
        Json(EventEnvelope {
            event: add(&state, &access, &wanted, Some(&year)).await?,
        }),
    ))
}

/// Change an entry of a year's calendar.
#[utoipa::path(
    patch,
    path = "/v1/academic-years/{id}/events/{eventId}",
    tag = "academic",
    params(("id" = String, Path, description = "The year"), ("eventId" = String, Path, description = "The entry")),
    request_body(content = Value, description = "As a calendar entry; `eventType` may name the type"),
    responses(
        (status = 200, body = EventEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn year_update(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path((year, event)): Path<(String, String)>,
    JsonBody(body): JsonBody,
) -> Result<Json<EventEnvelope>, AppError> {
    record_id(&year)?;
    record_id(&event)?;
    let wanted = input::entry(&body, true)?;
    Ok(Json(EventEnvelope {
        event: change(&state, &access, &event, &wanted, Some(&year)).await?,
    }))
}

/// Remove an entry from a year's calendar.
#[utoipa::path(
    delete,
    path = "/v1/academic-years/{id}/events/{eventId}",
    tag = "academic",
    params(("id" = String, Path, description = "The year"), ("eventId" = String, Path, description = "The entry")),
    responses(
        (status = 200, body = Done),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn year_remove(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path((year, event)): Path<(String, String)>,
) -> Result<Json<Done>, AppError> {
    record_id(&year)?;
    record_id(&event)?;
    drop_entry(&state, &access, &event, Some(&year)).await?;
    Ok(Json(Done::ok()))
}
