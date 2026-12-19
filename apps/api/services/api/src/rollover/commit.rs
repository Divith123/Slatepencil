//! Moving the students, ending the year that is running and starting the next, all or nothing.

use api_contract::ApiError;
use axum::{Json, extract::State};
use domain_academic::rollover::{Counts, read_plan, resolve};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    apply::carry_out,
    input::rollover_body,
    load::{YearRef, load},
};
use crate::{
    error::AppError, extract::access::Permitted, http::JsonBody,
    shared::policies::SettingsWorkspace, state::AppState,
};

/// What a rollover did.
#[derive(Debug, Serialize, ToSchema)]
pub struct Committed {
    /// The year that now runs.
    pub year: YearRef,
    /// What became of the students.
    #[schema(value_type = Object)]
    pub counts: Counts,
}

/// Move the students, end the year that is running and start the next. The new year's name typed in
/// as `confirm` is what makes it happen; a plan with any problem does nothing.
#[utoipa::path(
    post,
    path = "/v1/rollover",
    tag = "rollover",
    request_body(content = Value, description = "toYearId, confirm (the new year's name), moves, exceptions?"),
    responses(
        (status = 200, body = Committed),
        (status = 400, description = "The body is not a plan, the name was not typed, or the plan has problems", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "No year is running, or the year cannot be started", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn handler(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<Json<Committed>, AppError> {
    let kept = rollover_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let loaded = load(conn, workspace, kept.text("toYearId"), true).await?;
    if kept.text("confirm") != Some(loaded.target.name.as_str()) {
        return Err(ApiError::invalid(format!(
            "Type the name of the new year, {}, to confirm.",
            escape_braces(&loaded.target.name)
        ))
        .into());
    }
    let plan = read_plan(&kept.into_value());
    let resolved = match plan {
        Ok(plan) => resolve(&loaded.state, &plan),
        Err(problem) => domain_academic::rollover::Resolved {
            problems: vec![problem],
            units: Vec::new(),
            results: Vec::new(),
        },
    };
    if !resolved.problems.is_empty() {
        return Err(ApiError::invalid(resolved.problems.join(" ")).into());
    }
    let Some(ending) = &loaded.current else {
        return Err(ApiError::conflict(
            "no-year-running",
            "There is no {academicYear} running to end.",
        )
        .into());
    };
    let counts = carry_out(
        conn,
        &access,
        &loaded.state.classes,
        &resolved,
        (ending, &loaded.target),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Committed {
        year: loaded.target.reference(),
        counts,
    }))
}
