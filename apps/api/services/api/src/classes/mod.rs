//! Classes (grades) and their sections.

mod input;
mod model;
mod sections;
mod write;

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use model::{Class, ClassTeacher, Section};

use crate::{
    error::AppError, extract::access::Permitted, http::record_id, shared::policies::StudentsView,
    state::AppState,
};

/// One class.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClassEnvelope {
    /// The class.
    pub class: Class,
}

/// Every class.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClassList {
    /// Classes in display order, each with its sections.
    pub classes: Vec<Class>,
}

/// Classes with their sections and class teachers.
#[utoipa::path(
    get,
    path = "/v1/classes",
    tag = "classes",
    responses(
        (status = 200, body = ClassList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn list(
    State(state): State<AppState>,
    access: Permitted<StudentsView>,
) -> Result<Json<ClassList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let classes = model::list(tx.conn(), &access.workspace_id).await?;
    Ok(Json(ClassList { classes }))
}

/// One class.
#[utoipa::path(
    get,
    path = "/v1/classes/{id}",
    tag = "classes",
    params(("id" = String, Path, description = "The class")),
    responses(
        (status = 200, body = ClassEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
async fn one(
    State(state): State<AppState>,
    access: Permitted<StudentsView>,
    Path(id): Path<String>,
) -> Result<Json<ClassEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let class = model::get(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(ClassEnvelope { class }))
}

/// The class routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, write::create))
        .routes(routes!(write::remove_many))
        .routes(routes!(one, write::update, write::remove))
        .routes(routes!(sections::add))
        .routes(routes!(sections::update, sections::remove))
}
