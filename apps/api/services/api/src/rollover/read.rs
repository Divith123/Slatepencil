//! What the screen needs to offer a plan, and what a plan would do without doing it.

use axum::{Json, extract::State};
use domain_academic::rollover::{
    Destination, Drafts, Preview, Unit, default_destinations, preview, read_plan, resolve,
    unit_key, units_of,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

use super::{
    input::rollover_body,
    load::{YearRef, capacities, classes, institution_of, load, sitters, years},
};
use crate::{
    error::AppError, extract::access::Permitted, http::JsonBody,
    shared::policies::SettingsWorkspace, state::AppState,
};

/// A group of students and where it usually goes.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetupUnit {
    /// The class.
    pub class_id: String,
    /// Its name.
    pub class_name: String,
    /// The section, or `null` for students without one.
    pub section_id: Option<String>,
    /// The section's name, empty without one.
    pub section_name: String,
    /// How many students sit in it.
    pub students: i64,
    /// `{"kind":"move","classId":…,"sectionId":…}`, `{"kind":"repeat"}` or `{"kind":"graduate"}`.
    #[schema(value_type = Object)]
    pub destination: Destination,
}

/// A section a student can be moved to.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SetupSection {
    /// The section.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How many students it holds, or `null` for no limit.
    pub capacity: Option<i64>,
}

/// A class a student can be moved to.
#[derive(Debug, Serialize, ToSchema)]
pub struct SetupClass {
    /// The class.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its sections.
    pub sections: Vec<SetupSection>,
}

/// The years, the groups of students and the places to pick from.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    /// `school`, `college`, ...
    pub institution_type: String,
    /// The year that is running, or `null`.
    pub current: Option<YearRef>,
    /// The years that have not started, the soonest first.
    pub upcoming: Vec<YearRef>,
    /// The groups of students, with where each usually goes.
    pub units: Vec<SetupUnit>,
    /// The places to pick from.
    pub classes: Vec<SetupClass>,
}

fn setup_unit(unit: Unit, destination: Destination) -> SetupUnit {
    SetupUnit {
        class_id: unit.class_id,
        class_name: unit.class_name,
        section_id: unit.section_id,
        section_name: unit.section_name,
        students: unit.students,
        destination,
    }
}

/// The years, the groups of students with where each usually goes, and the places to pick from.
#[utoipa::path(
    get,
    path = "/v1/rollover",
    tag = "rollover",
    responses(
        (status = 200, body = Setup),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn setup(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
) -> Result<Json<Setup>, AppError> {
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let institution = institution_of(conn, workspace).await?;
    let all = years(conn, workspace).await?;
    let classes = classes(conn, workspace).await?;
    let sitters = sitters(conn, workspace, false).await?;
    let places = capacities(conn, workspace).await?;
    let units = units_of(&sitters, &classes);
    let defaults = default_destinations(&institution, &classes, &units);
    Ok(Json(Setup {
        institution_type: institution,
        current: all
            .iter()
            .find(|year| year.status == "current")
            .map(super::load::YearRow::reference),
        upcoming: all
            .iter()
            .filter(|year| year.status == "upcoming")
            .map(super::load::YearRow::reference)
            .collect(),
        units: units
            .into_iter()
            .map(|unit| {
                let key = unit_key(&unit.class_id, unit.section_id.as_deref());
                let destination = defaults
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map_or(Destination::Repeat, |(_, d)| d.clone());
                setup_unit(unit, destination)
            })
            .collect(),
        classes: classes
            .into_iter()
            .map(|class| SetupClass {
                id: class.id,
                name: class.name,
                sections: class
                    .sections
                    .into_iter()
                    .map(|section| SetupSection {
                        capacity: places.get(&section.id).copied(),
                        id: section.id,
                        name: section.name,
                    })
                    .collect(),
            })
            .collect(),
    }))
}

/// What a plan for the next year would do.
#[derive(Debug, Serialize, ToSchema)]
pub struct PreviewAnswer {
    /// The year that would end.
    pub from: YearRef,
    /// The year that would start.
    pub to: YearRef,
    /// Each group, where it goes and how many go each way.
    #[schema(value_type = Vec<Object>)]
    pub units: Vec<domain_academic::rollover::PreviewUnit>,
    /// What becomes of everyone.
    #[schema(value_type = Object)]
    pub totals: domain_academic::rollover::Totals,
    /// What the person should know before agreeing; none of it stops them.
    pub warnings: Vec<String>,
    /// What makes the plan impossible; nothing is done while there are any.
    pub problems: Vec<String>,
}

/// What a plan for the next year would do, without doing it.
#[utoipa::path(
    post,
    path = "/v1/rollover/preview",
    tag = "rollover",
    request_body(content = Value, description = "toYearId, moves [{classId, sectionId?, to: {kind: move|repeat|graduate, classId?, sectionId?}}], exceptions? [{studentId, action: repeat|leave}]"),
    responses(
        (status = 200, body = PreviewAnswer),
        (status = 400, description = "The body is not a plan, or no year was chosen", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year cannot be started", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn preview_plan(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<Json<PreviewAnswer>, AppError> {
    let kept = rollover_body(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let loaded = load(conn, workspace, kept.text("toYearId"), false).await?;
    let to = loaded.target.reference();
    let Some(current) = &loaded.current else {
        return Ok(Json(PreviewAnswer {
            from: to.clone(),
            to,
            units: Vec::new(),
            totals: domain_academic::rollover::Totals::default(),
            warnings: Vec::new(),
            problems: vec![
                "There is no {academicYear} running to end. Start one first.".to_owned(),
            ],
        }));
    };
    let resolved = match read_plan(&kept.into_value()) {
        Ok(plan) => resolve(&loaded.state, &plan),
        Err(problem) => domain_academic::rollover::Resolved {
            problems: vec![problem],
            units: Vec::new(),
            results: Vec::new(),
        },
    };
    let draft_exams: i64 = sqlx::query_scalar(
        "select count(*) from exam where workspace_id = $1 and academic_year_id = $2 and status = 'draft'",
    )
    .bind(workspace)
    .bind(&current.id)
    .fetch_one(&mut *conn)
    .await?;
    let Preview {
        units,
        totals,
        warnings,
        problems,
    } = preview(
        &loaded.state,
        &resolved,
        Drafts {
            year_name: &current.name,
            count: draft_exams,
        },
    );
    Ok(Json(PreviewAnswer {
        from: current.reference(),
        to,
        units,
        totals,
        warnings,
        problems,
    }))
}
