//! Bringing records in from a spreadsheet. Each route asks for the same permission the matching
//! screen asks for to add one by hand: a file is no way round the rules.
//!
//! A request sends the rows; with `dryRun` it only checks them and says what would happen. A file
//! with problems is still imported for the rows that are fine, and the report says which were left
//! out. The same file is not added twice by a retry (see [`engine::run`]).

pub mod adults;
pub mod engine;
pub mod input;
pub mod policy;
mod school;
mod simple;
mod student_rows;

use axum::{
    Json,
    extract::{DefaultBodyLimit, State},
};
use utoipa_axum::{router::OpenApiRouter, routes};

pub use engine::report::{ClassReport, Report, StudentReport};
pub(crate) use engine::trial::{Trial, rehearse};
pub use school::class_rows::{
    CLASSES_MAX_ROWS, ClassPlan, NewSection, ParsedClassRow, SectionWish, StoredClass, class_row,
    merge_classes, plan_classes,
};

use self::{
    adults::members::Members,
    adults::people::{Applicants, Guardians},
    engine::run::{Failure, Importer, Request},
    policy::{AdmissionsEdit, FeesEdit, SettingsMembers, TimetableEdit, TransportEdit},
    school::classes::Classes,
    school::fees::{Dues, Fees},
    simple::{Books, Subjects, Transport},
    student_rows::students::Students,
};
use crate::{
    extract::access::{Access, Permitted},
    http::JsonBody,
    shared::policies::{LibraryEdit, SettingsWorkspace, StudentsEdit},
    state::AppState,
};

/// The most bytes the body of an import may hold: 10,000 rows of a dozen cells each. The router-wide
/// limit in `app.rs` is smaller and has to allow this for the import routes.
pub const BODY_LIMIT: usize = 16 * 1024 * 1024;

/// The import routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(classes_route))
        .routes(routes!(subjects_route))
        .routes(routes!(fees_route))
        .routes(routes!(dues_route))
        .routes(routes!(applicants_route))
        .routes(routes!(members_route))
        .routes(routes!(guardians_route))
        .routes(routes!(books_route))
        .routes(routes!(transport_route))
        .routes(routes!(students_route))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
}

/// Runs one import for the caller and returns its report and plan.
async fn import<I: Importer>(
    state: &AppState,
    access: &Access,
    body: &input::ImportBody,
    importer: &I,
) -> Result<(Report, I::Plan), Failure> {
    let request = Request {
        access,
        rows: &body.rows,
        dry_run: body.dry_run,
        repeat: body.repeat,
    };
    let (report, plan) = engine::run::run(state, importer, &request).await?;
    Ok((Report::from(report), plan))
}

macro_rules! simple_route {
    ($(#[$doc:meta])* $name:ident, $path:literal, $policy:ty, $importer:expr) => {
        $(#[$doc])*
        #[utoipa::path(
            post,
            path = $path,
            tag = "bulk",
            request_body(content = Value, description = "rows: the spreadsheet rows; dryRun?: only check; repeat?: import a file again"),
            responses(
                (status = 200, body = Report),
                (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
                (status = 409, description = "This exact file was imported before, or someone added the same thing a moment ago", body = api_contract::Problem, content_type = "application/problem+json"),
            ),
            security(("session" = []))
        )]
        pub(super) async fn $name(
            State(state): State<AppState>,
            access: Permitted<$policy>,
            JsonBody(body): JsonBody,
        ) -> Result<Json<Report>, Failure> {
            let body = input::import_body(&body)?;
            let importer = ($importer)(&state);
            Ok(Json(import(&state, &access, &body, &importer).await?.0))
        }
    };
}

simple_route!(
    /// Add subjects from spreadsheet rows, or check them first with `dryRun`.
    subjects_route,
    "/v1/import/subjects",
    TimetableEdit,
    |_: &AppState| Subjects
);
simple_route!(
    /// Add fee lines, each for a class or for everyone, or check them first with `dryRun`.
    fees_route,
    "/v1/import/fees",
    FeesEdit,
    |_: &AppState| Fees
);
simple_route!(
    /// Add what students owe from before Slatepencil, by admission number, or check first with `dryRun`.
    dues_route,
    "/v1/import/dues",
    FeesEdit,
    |_: &AppState| Dues
);
simple_route!(
    /// Add enquiries and applications from spreadsheet rows, or check them first with `dryRun`.
    applicants_route,
    "/v1/import/applicants",
    AdmissionsEdit,
    |_: &AppState| Applicants
);
simple_route!(
    /// Invite people from spreadsheet rows (this sends the emails), or check them first with `dryRun`.
    members_route,
    "/v1/import/members",
    SettingsMembers,
    |state: &AppState| Members {
        secret: state.auth_secret.to_string()
    }
);
simple_route!(
    /// Add more guardians to students, by admission number, or check first with `dryRun`.
    guardians_route,
    "/v1/import/guardians",
    StudentsEdit,
    |_: &AppState| Guardians
);
simple_route!(
    /// Add books to the catalogue from spreadsheet rows, or check first with `dryRun`.
    books_route,
    "/v1/import/books",
    LibraryEdit,
    |_: &AppState| Books
);
simple_route!(
    /// Give students a seat on a route from spreadsheet rows, or check first with `dryRun`.
    transport_route,
    "/v1/import/transport",
    TransportEdit,
    |_: &AppState| Transport
);

/// Add classes and their sections from spreadsheet rows, or check them first with `dryRun`.
#[utoipa::path(
    post,
    path = "/v1/import/classes",
    tag = "bulk",
    request_body(content = Value, description = "rows: the spreadsheet rows; dryRun?: only check; repeat?: import a file again"),
    responses(
        (status = 200, body = ClassReport),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "This exact file was imported before, or someone added the same thing a moment ago", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn classes_route(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<Json<ClassReport>, Failure> {
    let body = input::import_body(&body)?;
    let (report, data) = import(&state, &access, &body, &Classes).await?;
    let plan = &data.plan;
    Ok(Json(ClassReport {
        report,
        classes_to_add: plan.new_classes.len(),
        sections_to_add: plan
            .new_classes
            .iter()
            .map(|c| c.sections.len())
            .sum::<usize>()
            + plan.new_sections.len(),
    }))
}

/// Add students from spreadsheet rows, or check them first with `dryRun`.
#[utoipa::path(
    post,
    path = "/v1/students/import",
    tag = "students",
    request_body(content = Value, description = "rows: the spreadsheet rows; dryRun?: only check; repeat?: import a file again; createMissingClasses?: make the classes and sections a row names"),
    responses(
        (status = 200, body = StudentReport),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "This exact file was imported before, or someone added the same thing a moment ago", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn students_route(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    JsonBody(body): JsonBody,
) -> Result<Json<StudentReport>, Failure> {
    let body = input::student_import_body(&body)?;
    let importer = Students {
        create_missing: body.create_missing_classes,
    };
    let (report, plan) = import(&state, &access, &body, &importer).await?;
    Ok(Json(StudentReport {
        report,
        classes_to_create: plan.classes_to_create,
    }))
}
