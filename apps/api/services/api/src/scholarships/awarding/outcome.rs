//! What deciding, taking back or syncing an award did to the student's charges, as the answer says it.

use axum::Json;
use domain_finance::scholarships::SkippedCharge;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::scholarships::{
    awarding::application::Application,
    awards::{AwardDetail, read_award},
};
use crate::{error::AppError, extract::access::Access};

/// A charge an award could not touch, and why: it already carries a concession.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    /// The charge.
    pub charge_id: String,
    /// Its name.
    pub charge_name: String,
    /// When it falls due, `YYYY-MM-DD`.
    pub charge_due_date: String,
    /// The concession it carries, minor units.
    pub concession: i64,
}

impl From<&SkippedCharge> for Skipped {
    fn from(one: &SkippedCharge) -> Self {
        Self {
            charge_id: one.charge_id.clone(),
            charge_name: one.charge_name.clone(),
            charge_due_date: one.charge_due_date.clone(),
            concession: one.concession,
        }
    }
}

/// What deciding, revoking or syncing an award did to the student's charges.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AwardOutcome {
    /// The application as it now stands.
    pub award: AwardDetail,
    /// Charges it took money off in this step.
    pub applied: i64,
    /// What it took, minor units.
    pub applied_amount: i64,
    /// Charges it left alone for a concession of their own.
    pub skipped: Vec<Skipped>,
}

pub(in crate::scholarships) async fn outcome(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    application: Option<&Application>,
) -> Result<Json<AwardOutcome>, AppError> {
    let award = read_award(conn, access, id).await?;
    let planned = application.map_or(&[][..], |a| a.planned.as_slice());
    Ok(Json(AwardOutcome {
        award,
        applied: i64::try_from(planned.len()).unwrap_or(i64::MAX),
        applied_amount: planned.iter().map(|one| one.amount).sum(),
        skipped: application.map_or_default(|a| a.skipped.iter().map(Skipped::from).collect()),
    }))
}

pub(in crate::scholarships) async fn currency_of(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("select currency from workspace where id = $1")
        .bind(workspace_id)
        .fetch_one(conn)
        .await
}

pub(in crate::scholarships) fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

pub(in crate::scholarships) fn plural(count: i64) -> &'static str {
    if count == 1 { "" } else { "s" }
}
