//! Liveness and readiness. Public on purpose: they say nothing about any institution.

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The body of both probes.
#[derive(Debug, Serialize, ToSchema)]
pub struct Status {
    /// `ok` or `unavailable`.
    pub status: &'static str,
}

/// The process is up. Does not touch the database.
#[utoipa::path(get, path = "/health", tag = "ops", responses((status = 200, body = Status)))]
async fn health() -> Json<Status> {
    Json(Status { status: "ok" })
}

/// The process can serve: the database answers.
#[utoipa::path(get, path = "/ready", tag = "ops", responses((status = 200, body = Status), (status = 503, body = Status)))]
async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Status>) {
    if persistence::ping(&state.pool).await {
        (StatusCode::OK, Json(Status { status: "ok" }))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(Status {
                status: "unavailable",
            }),
        )
    }
}

/// The legacy liveness greeting: the API is up. Public, like the probes, and tells nothing else.
#[utoipa::path(get, path = "/", tag = "ops", responses((status = 200, description = "A greeting confirming the API is up.", body = String, content_type = "text/plain")))]
async fn hello() -> ([(http::HeaderName, &'static str); 1], &'static str) {
    (
        [(http::header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "Hello World!",
    )
}

/// The probe routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(hello))
        .routes(routes!(health))
        .routes(routes!(ready))
}
