//! Daily attendance: the registers of a day and of each lesson, the marks, who took them and what
//! was corrected, and how well the school keeps up.

pub mod input;
mod model;
mod policy;
mod registers;
mod reports;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use registers::lessons::{AttendanceLesson, AttendanceLessons};
pub use reports::history::{
    AttendanceHistory, AttendanceHistoryChange, AttendanceHistoryCounts, AttendanceHistoryRecord,
    AttendanceHistoryStudent,
};
pub use reports::overview::{AttendanceOverview, AttendanceOverviewRow};
pub use reports::posting::{AttendancePosting, AttendancePostingLine};
pub use reports::report::{AttendanceReport, AttendanceReportRow};
pub use types::{
    AttendanceChange, AttendanceRegister, AttendanceSheet, AttendanceStamp, AttendanceStudent,
    LessonRegister,
};

use crate::{error::AppError, extract::access::Access, state::AppState};

/// What a register save made by the sync API came to.
#[derive(Debug)]
pub(crate) enum RegisterSave {
    /// Applied, or already applied (`replay`); the register is now at `revision`.
    Done {
        /// This was a resend of a batch that had been applied.
        replay: bool,
        /// The register's revision now.
        revision: i32,
    },
    /// The device read an older register; nothing was written.
    Stale {
        /// The register's revision now.
        revision: i32,
    },
}

/// Saves a day's register for a device, by the rules of the register route. The body is the route's
/// own (`classId`, `sectionId?`, `date?`, `entries`, `revision?`, `batchId?`, `reason?`). The caller
/// has checked the `attendance.edit` permission.
///
/// # Errors
///
/// The route's own refusals (400, 404, 409) and database failures.
pub(crate) async fn save_day_register(
    conn: &mut sqlx::PgConnection,
    access: &Access,
    body: &serde_json::Value,
) -> Result<RegisterSave, AppError> {
    let saved = registers::register::save_day(conn, access, body).await?;
    let revision = saved.current.sheet.revision;
    Ok(match saved.outcome {
        registers::save::Saved::Stale => RegisterSave::Stale { revision },
        registers::save::Saved::Done { replay } => RegisterSave::Done { replay, revision },
    })
}

/// The attendance routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(reports::overview::overview))
        .routes(routes!(reports::posting::posting))
        .routes(routes!(
            registers::register::register,
            registers::register::save_register
        ))
        .routes(routes!(registers::lessons::periods))
        .routes(routes!(
            registers::lessons::period_register,
            registers::lessons::save_period_register
        ))
        .routes(routes!(reports::report::report))
        .routes(routes!(reports::history::history))
}
