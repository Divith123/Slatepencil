//! Schemes, awards and adjustments as the API shows them, and the reads that make them.

use api_contract::ApiError;
use domain_finance::scholarships::{Kind, PlanScheme};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::error::AppError;

/// A timestamp as the legacy wrote it with `toISOString()`.
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

const SCHEME_MISSING: &str = "That scholarship was not found.";
const AWARD_MISSING: &str = "That application was not found.";

/// A scholarship on offer, with what it has awarded.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Scheme {
    /// The scheme.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// Who pays for it.
    pub funder: String,
    /// Who may have it.
    pub eligibility: String,
    /// `percent` or `fixed`.
    pub kind: String,
    /// Hundredths of a percent for a share, minor units for a fixed sum.
    pub value: i64,
    /// The kinds of charge it touches, lower case; none means any.
    pub charge_names: Vec<String>,
    /// First day it covers, `YYYY-MM-DD`.
    pub valid_from: String,
    /// Last day it covers, `YYYY-MM-DD`.
    pub valid_to: String,
    /// What it may give in all, or `null` for no limit.
    pub budget: Option<i64>,
    /// How many awards it may have in force, or `null` for no limit.
    pub seats: Option<i32>,
    /// `open` or `closed`.
    pub status: String,
    /// Awards waiting for a second person.
    pub pending: i64,
    /// Awards in force.
    pub approved: i64,
    /// What its awards take off charges now.
    pub awarded: i64,
    /// What the budget has left, `null` without a budget.
    #[sqlx(skip)]
    pub budget_left: Option<i64>,
    /// Who offered it.
    pub created_by_name: String,
    /// When it last changed, ISO 8601.
    pub updated_at: String,
}

impl Scheme {
    /// Fills in what the budget has left.
    pub(super) fn with_budget_left(mut self) -> Self {
        self.budget_left = self.budget.map(|budget| (budget - self.awarded).max(0));
        self
    }
}

/// The columns of [`Scheme`], with the counts, for a select from `scholarship_scheme s`.
pub(super) fn scheme_columns() -> String {
    format!(
        "s.id, s.name, s.description, s.funder, s.eligibility, s.kind, s.value,
    s.charge_names, s.valid_from::text as valid_from, s.valid_to::text as valid_to, s.budget, s.seats, s.status,
    (select count(*) from scholarship_award a where a.scheme_id = s.id and a.status = 'pending')::bigint as pending,
    (select count(*) from scholarship_award a where a.scheme_id = s.id and a.status = 'approved')::bigint as approved,
    coalesce((select sum(d.amount) from scholarship_adjustment d join scholarship_award w on w.id = d.award_id
               where w.scheme_id = s.id and d.reversed_at is null), 0)::bigint as awarded,
    s.created_by_name, to_char(s.updated_at, {ISO}) as updated_at"
    )
}

/// A scheme's own columns, as the rules read them.
#[derive(Debug, Clone, FromRow)]
pub(super) struct SchemeRow {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) value: i64,
    pub(super) charge_names: Vec<String>,
    pub(super) valid_from: String,
    pub(super) valid_to: String,
    pub(super) budget: Option<i64>,
    pub(super) seats: Option<i32>,
    pub(super) status: String,
}

impl SchemeRow {
    /// The terms that decide which charges an award touches.
    pub(super) fn terms(&self) -> PlanScheme {
        PlanScheme {
            kind: if self.kind == "fixed" {
                Kind::Fixed
            } else {
                Kind::Percent
            },
            value: self.value,
            charge_names: self.charge_names.clone(),
            valid_from: self.valid_from.clone(),
            valid_to: self.valid_to.clone(),
        }
    }
}

const SCHEME_ROW: &str = "id, name, kind, value, charge_names, valid_from::text as valid_from,
    valid_to::text as valid_to, budget, seats, status";

/// A scheme of this institution, or the 404. With `lock` the row is held until the transaction
/// ends: it is locked in its own statement and read afterwards, so what is returned is what the
/// lock protects.
pub(super) async fn find_scheme(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
    lock: bool,
) -> Result<SchemeRow, AppError> {
    if lock {
        sqlx::query_scalar::<_, String>(
            "select id from scholarship_scheme where id = $1 and workspace_id = $2 for update",
        )
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(SCHEME_MISSING))?;
    }
    let row: Option<SchemeRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {SCHEME_ROW} from scholarship_scheme where id = $1 and workspace_id = $2"
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| ApiError::not_found(SCHEME_MISSING).into())
}

/// An award's own columns, as the rules read them.
#[derive(Debug, Clone, FromRow)]
pub(super) struct AwardRow {
    pub(super) id: String,
    pub(super) workspace_id: String,
    pub(super) scheme_id: String,
    pub(super) student_id: String,
    pub(super) status: String,
    pub(super) raised_by_id: Option<String>,
}

/// An award of this institution, held until the transaction ends, or the 404.
pub(super) async fn lock_award(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<AwardRow, AppError> {
    sqlx::query_scalar::<_, String>(
        "select id from scholarship_award where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found(AWARD_MISSING))?;
    let row: AwardRow = sqlx::query_as(
        "select id, workspace_id, scheme_id, student_id, status, raised_by_id from scholarship_award where id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    Ok(row)
}

/// The sentence for an application that is not there.
pub(super) fn award_missing() -> ApiError {
    ApiError::not_found(AWARD_MISSING)
}

/// What one award took off one charge.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Adjustment {
    /// The adjustment.
    pub id: String,
    /// The charge, or `null` once it has been removed.
    pub charge_id: Option<String>,
    /// The charge's name when it was adjusted.
    pub charge_name: String,
    /// When the charge fell due, `YYYY-MM-DD`.
    pub charge_due_date: String,
    /// Minor units taken off.
    pub amount: i64,
    /// When it was applied, ISO 8601.
    pub applied_at: String,
    /// When it was reversed, ISO 8601, or `null` while it stands.
    pub reversed_at: Option<String>,
    /// Why it was reversed.
    pub reversed_for: String,
}

/// An award's adjustments, by the day the charge fell due.
pub(super) async fn adjustments_of(
    conn: &mut PgConnection,
    award_id: &str,
) -> Result<Vec<Adjustment>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, charge_id, charge_name, charge_due_date::text as charge_due_date, amount,
                to_char(applied_at, {ISO}) as applied_at, to_char(reversed_at, {ISO}) as reversed_at, reversed_for
           from scholarship_adjustment where award_id = $1 order by charge_due_date, charge_name, id"
    )))
    .bind(award_id)
    .fetch_all(conn)
    .await
}
