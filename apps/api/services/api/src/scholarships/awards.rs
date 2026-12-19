//! Applications and awards, read: a page of them with the counts, and one with what it took off.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_finance::scholarships::may_decide_award;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use super::{
    input,
    model::{Adjustment, ISO, adjustments_of, award_missing},
    policy::ScholarshipsView,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Page, PageBounds, Params, like_pattern, query_object, record_id},
    state::AppState,
};

/// The student an application is for.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AwardStudent {
    /// The student.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their number at the institution, empty without one.
    pub admission_number: String,
    /// Their class, empty without one.
    pub class_name: String,
}

/// An application or an award.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Award {
    /// The application.
    pub id: String,
    /// The scheme it is made to.
    pub scheme_id: String,
    /// The scheme's name.
    pub scheme_name: String,
    /// `percent` or `fixed`.
    pub scheme_kind: String,
    /// The scheme's value.
    pub scheme_value: i64,
    /// Who it is for.
    pub student: AwardStudent,
    /// `pending`, `approved`, `rejected` or `revoked`.
    pub status: String,
    /// Why they qualify.
    pub statement: String,
    /// Who raised it.
    pub raised_by_name: String,
    /// When, ISO 8601.
    pub raised_at: String,
    /// Who decided it.
    pub decided_by_name: String,
    /// When, ISO 8601, or `null`.
    pub decided_at: Option<String>,
    /// What the decider wrote.
    pub decision_note: String,
    /// Who took it back.
    pub revoked_by_name: String,
    /// When, ISO 8601, or `null`.
    pub revoked_at: Option<String>,
    /// Why it was taken back.
    pub revoke_reason: String,
    /// What it takes off charges now.
    pub awarded: i64,
    /// Whether the viewer may decide it: it waits, they may decide, and someone else raised it.
    pub may_decide: bool,
    /// When it last changed, ISO 8601.
    pub updated_at: String,
}

/// An application with what it took off which charges.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AwardDetail {
    /// The application.
    #[serde(flatten)]
    pub award: Award,
    /// What it took off charges, by the day the charge fell due.
    pub adjustments: Vec<Adjustment>,
}

/// An award wrapped as the legacy API wrapped it.
#[derive(Debug, Serialize, ToSchema)]
pub struct AwardEnvelope {
    /// The application.
    pub award: AwardDetail,
}

/// How many applications stand in each state.
#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct AwardCounts {
    /// Waiting for a second person.
    pub pending: i64,
    /// In force.
    pub approved: i64,
    /// Declined.
    pub rejected: i64,
    /// Taken back.
    pub revoked: i64,
    /// What approved awards take off charges, over every scheme.
    pub awarded: i64,
}

/// A page of applications.
#[derive(Debug, Serialize, ToSchema)]
pub struct AwardList {
    /// This page, newest change first.
    pub awards: Vec<Award>,
    /// How many match the filter.
    pub total: i64,
    /// The institution's counts, whatever the filter.
    pub counts: AwardCounts,
}

#[derive(FromRow)]
struct AwardRowData {
    id: String,
    scheme_id: String,
    scheme_name: String,
    scheme_kind: String,
    scheme_value: i64,
    student_id: String,
    first_name: String,
    last_name: String,
    admission_number: Option<String>,
    class_name: Option<String>,
    status: String,
    statement: String,
    raised_by_id: Option<String>,
    raised_by_name: String,
    raised_at: String,
    decided_by_name: String,
    decided_at: Option<String>,
    decision_note: String,
    revoked_by_name: String,
    revoked_at: Option<String>,
    revoke_reason: String,
    updated_at: String,
    awarded: i64,
}

impl AwardRowData {
    fn into_award(self, access: &Access) -> Award {
        let name = [self.first_name.as_str(), self.last_name.as_str()]
            .iter()
            .filter(|part| !part.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        let may_decide = self.status == "pending"
            && authz::roles::can(&access.role, "scholarships.delete")
            && may_decide_award(self.raised_by_id.as_deref(), &access.member_id);
        Award {
            id: self.id,
            scheme_id: self.scheme_id,
            scheme_name: self.scheme_name,
            scheme_kind: self.scheme_kind,
            scheme_value: self.scheme_value,
            student: AwardStudent {
                id: self.student_id,
                name,
                admission_number: self.admission_number.unwrap_or_default(),
                class_name: self.class_name.unwrap_or_default(),
            },
            status: self.status,
            statement: self.statement,
            raised_by_name: self.raised_by_name,
            raised_at: self.raised_at,
            decided_by_name: self.decided_by_name,
            decided_at: self.decided_at,
            decision_note: self.decision_note,
            revoked_by_name: self.revoked_by_name,
            revoked_at: self.revoked_at,
            revoke_reason: self.revoke_reason,
            awarded: self.awarded,
            may_decide,
            updated_at: self.updated_at,
        }
    }
}

/// The select every read of an award starts from: the award, its scheme, its student and their class.
fn base() -> String {
    format!(
        "select a.id, s.id as scheme_id, s.name as scheme_name, s.kind as scheme_kind, s.value as scheme_value,
                st.id as student_id, st.first_name, st.last_name, st.admission_number, c.name as class_name,
                a.status, a.statement, a.raised_by_id, a.raised_by_name, to_char(a.created_at, {ISO}) as raised_at,
                a.decided_by_name, to_char(a.decided_at, {ISO}) as decided_at, a.decision_note,
                a.revoked_by_name, to_char(a.revoked_at, {ISO}) as revoked_at, a.revoke_reason,
                to_char(a.updated_at, {ISO}) as updated_at,
                coalesce((select sum(d.amount) from scholarship_adjustment d
                           where d.award_id = a.id and d.reversed_at is null), 0)::bigint as awarded
           from scholarship_award a
           join scholarship_scheme s on s.id = a.scheme_id
           join student st on st.id = a.student_id
           left join school_class c on c.id = st.class_id"
    )
}

/// One application with what it took off, or the 404.
pub(super) async fn read_award(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<AwardDetail, AppError> {
    let row: Option<AwardRowData> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where a.id = $1 and a.workspace_id = $2",
        base()
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?;
    let row = row.ok_or_else(award_missing)?;
    let adjustments = adjustments_of(conn, id).await?;
    Ok(AwardDetail {
        award: row.into_award(access),
        adjustments,
    })
}

const FILTER: &str = "a.workspace_id = $1
    and ($2::text is null or a.status = $2)
    and ($3::text is null or a.scheme_id = $3)
    and ($4::text is null or a.student_id = $4)
    and ($5::text is null or st.first_name ilike $5 or st.last_name ilike $5 or st.admission_number ilike $5)";

/// Applications and awards, newest change first, a page at a time.
#[utoipa::path(
    get,
    path = "/v1/scholarships/awards",
    tag = "scholarships",
    params(
        ("status" = Option<String>, Query, description = "pending, approved, rejected or revoked"),
        ("schemeId" = Option<String>, Query, description = "One scheme"),
        ("studentId" = Option<String>, Query, description = "One student"),
        ("q" = Option<String>, Query, description = "Part of a name or admission number (at most 80 characters)"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = AwardList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsView>,
    params: Params,
) -> Result<Json<AwardList>, AppError> {
    let query = input::awards_query(&query_object(&params))?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let pattern = query.text("q").map(like_pattern);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<AwardRowData> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} where {FILTER} order by a.updated_at desc, a.id limit $6 offset $7",
        base()
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .bind(query.text("schemeId"))
    .bind(query.text("studentId"))
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from scholarship_award a join student st on st.id = a.student_id where {FILTER}"
    )))
    .bind(&access.workspace_id)
    .bind(query.text("status"))
    .bind(query.text("schemeId"))
    .bind(query.text("studentId"))
    .bind(&pattern)
    .fetch_one(&mut *conn)
    .await?;
    let counts: AwardCounts = sqlx::query_as(
        "select count(*) filter (where a.status = 'pending')::bigint as pending,
                count(*) filter (where a.status = 'approved')::bigint as approved,
                count(*) filter (where a.status = 'rejected')::bigint as rejected,
                count(*) filter (where a.status = 'revoked')::bigint as revoked,
                coalesce(sum((select sum(d.amount) from scholarship_adjustment d
                               where d.award_id = a.id and d.reversed_at is null))
                         filter (where a.status = 'approved'), 0)::bigint as awarded
           from scholarship_award a where a.workspace_id = $1",
    )
    .bind(&access.workspace_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Json(AwardList {
        awards: rows
            .into_iter()
            .map(|row| row.into_award(&access))
            .collect(),
        total,
        counts,
    }))
}

/// One application, with what it took off which charges.
#[utoipa::path(
    get,
    path = "/v1/scholarships/awards/{id}",
    tag = "scholarships",
    params(("id" = String, Path, description = "The application")),
    responses(
        (status = 200, body = AwardEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn one(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsView>,
    Path(id): Path<String>,
) -> Result<Json<AwardEnvelope>, AppError> {
    record_id(&id).map_err(|e: ApiError| e)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let award = read_award(tx.conn(), &access, &id).await?;
    Ok(Json(AwardEnvelope { award }))
}
