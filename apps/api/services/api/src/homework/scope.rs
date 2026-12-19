//! Who may set, change and evaluate which homework.

use sqlx::PgConnection;

use super::model::{Placement, oversees};
use crate::{
    error::AppError, extract::access::Access, timetable::staffing::teaching::teaches_subject_to,
};

/// Whether this person may set the work, change it and record what came in: they teach it by the
/// timetable, or they oversee homework.
pub(super) async fn may_teach(
    conn: &mut PgConnection,
    access: &Access,
    placement: &Placement,
) -> Result<bool, AppError> {
    if !authz::can(&access.role, "homework.edit") {
        return Ok(false);
    }
    if oversees(access) {
        return Ok(true);
    }
    teaches_subject_to(
        conn,
        &access.workspace_id,
        &access.member_id,
        &placement.class,
        &placement.subject,
        placement.section.as_deref(),
    )
    .await
}
