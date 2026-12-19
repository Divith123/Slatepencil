//! The `OpenAPI` document, generated from the handlers.
//!
//! `GET /v1/openapi.json` serves it, and `cargo run -p api --bin openapi` prints it, so the web and
//! mobile clients are generated from the code that answers requests, not from a hand-kept copy.

use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};

struct SessionCookie;

impl Modify for SessionCookie {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "session",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::with_description(
                "better-auth.session_token",
                "The signed session cookie the sign-in library issues.",
            ))),
        );
    }
}

/// Document-level metadata.
#[derive(OpenApi)]
#[openapi(
    info(title = "Slatepencil API", version = "1.0.0", description = "Versioned under /v1. Errors are RFC 9457 problem details. Every route is held to 600 requests a minute per caller, and some to far fewer; a caller over its limit is answered 429 with a Retry-After header."),
    modifiers(&SessionCookie),
    tags(
        (name = "academic", description = "Academic years and their terms"),
        (name = "calendar", description = "The school calendar"),
        (name = "classes", description = "Classes and their sections"),
        (name = "students", description = "The student register and guardians"),
        (name = "fees", description = "Taking payments and reading receipts"),
        (name = "library", description = "Books, loans and how the library lends"),
        (name = "payroll", description = "Payroll runs, salary structures and payslips"),
        (name = "integrations", description = "API keys, webhooks, `OneRoster` and the integration log"),
        (name = "canteen", description = "Menus, the wallet and meal orders"),
        (name = "questions", description = "The question bank"),
        (name = "cards", description = "ID cards and their credentials"),
        (name = "hostel", description = "Buildings, rooms, beds and residents"),
        (name = "timetable", description = "Periods, slots and substitutions"),
        (name = "gate", description = "Visitors, pickups and the gate log"),
        (name = "records", description = "Notes, tasks and the timeline on a record"),
        (name = "forms", description = "Forms, their fields and submissions"),
        (name = "workflows", description = "Approval workflows"),
        (name = "certificates", description = "Certificates and their verification"),
        (name = "requests", description = "Requests from parents and staff"),
        (name = "exams", description = "Exams, papers and marks"),
        (name = "workspace", description = "The institution, its members and settings"),
        (name = "messages", description = "Messages and their delivery"),
        (name = "admissions", description = "Applicants, leads and enrolment"),
        (name = "portal", description = "What a parent sees"),
        (name = "notices", description = "Notices and announcements"),
        (name = "scholarships", description = "Scholarships and concessions"),
        (name = "transport", description = "Routes, stops and vehicles"),
        (name = "curriculum", description = "Subjects, syllabi and lesson plans"),
        (name = "attendance", description = "Daily attendance and alerts"),
        (name = "bulk", description = "Spreadsheet imports and exports"),
        (name = "homework", description = "Homework and submissions"),
        (name = "staff", description = "The staff register"),
        (name = "ai", description = "Assistant features"),
        (name = "data-records", description = "Data records and retention"),
        (name = "profile", description = "The signed-in person's own profile"),
        (name = "report-cards", description = "Report cards and published grades"),
        (name = "onboarding", description = "Setting up a new institution"),
        (name = "accounting", description = "Accounts and reports"),
        (name = "ledger", description = "The double-entry ledger: accounts, journal and trial balance"),
        (name = "rollover", description = "Moving to the next academic year"),
        (name = "security", description = "Sessions and security settings"),
        (name = "storage", description = "Files and signed downloads"),
        (name = "email", description = "Email delivery hooks"),
        (name = "auth", description = "Sign-in hand-off"),
        (name = "ops", description = "Probes")
    ),
    components(schemas(api_contract::Problem))
)]
pub struct ApiDoc;
