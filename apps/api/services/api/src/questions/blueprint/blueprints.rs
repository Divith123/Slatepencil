//! Blueprints: the rules a paper is drawn by, as they are read.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::questions::{
    BlueprintRule, Difficulty, DrawCandidate, draw_paper, meets_rule,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection, types::Json as Jsonb};
use utoipa::ToSchema;

use crate::questions::{
    input,
    model::{ISO, may_change},
    policy::QuestionsView,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Params, record_id},
    state::AppState,
};

pub(in crate::questions) const NOT_FOUND: &str = "That blueprint was not found.";

/// A rule of a blueprint, with how many approved questions meet it now.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BlueprintRuleView {
    /// The tag a question must carry.
    pub tag: Option<String>,
    /// The difficulty a question must have.
    pub difficulty: Option<Difficulty>,
    /// How many to draw.
    pub count: i64,
    /// How many approved questions match it now, so the drawer knows before drawing.
    pub available: usize,
}

/// A blueprint.
#[allow(clippy::struct_excessive_bools)] // the facts the screen shows, one for one
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Blueprint {
    /// The blueprint.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its subject.
    pub subject_id: String,
    /// The subject's name.
    pub subject_name: String,
    /// `draft`, `approved` or `retired`.
    pub status: String,
    /// Its rules.
    pub rules: Vec<BlueprintRuleView>,
    /// The questions a paper drawn from it holds, if every rule is met.
    pub questions: i64,
    /// Whether the approved questions in use can meet every rule at once, none drawn twice.
    pub drawable: bool,
    /// Who wrote it.
    pub created_by_name: String,
    /// Who approved it.
    pub approved_by_name: String,
    /// When.
    pub approved_at: Option<String>,
    /// The approver wrote it, which only the founder may do.
    pub self_approved: bool,
    /// How many papers were drawn from it.
    pub draws: i64,
    /// The viewer wrote the blueprint, so someone else has to approve it.
    pub own_work: bool,
    /// The viewer may change or remove it while it is a draft.
    pub may_change: bool,
    /// When it last changed.
    pub updated_at: String,
}

/// A blueprint in an envelope.
#[derive(Debug, Serialize, ToSchema)]
pub struct BlueprintEnvelope {
    /// The blueprint.
    pub blueprint: Blueprint,
}

/// The blueprints.
#[derive(Debug, Serialize, ToSchema)]
pub struct BlueprintList {
    /// By subject, then name.
    pub blueprints: Vec<Blueprint>,
}

/// A blueprint as stored.
#[derive(Debug, Clone, FromRow)]
pub(in crate::questions) struct BlueprintRow {
    pub(in crate::questions) id: String,
    pub(in crate::questions) subject_id: String,
    pub(in crate::questions) subject_name: String,
    pub(in crate::questions) name: String,
    pub(in crate::questions) rules: Jsonb<Vec<BlueprintRule>>,
    pub(in crate::questions) status: String,
    pub(in crate::questions) created_by_id: Option<String>,
    pub(in crate::questions) created_by_name: String,
    pub(in crate::questions) approved_by_name: String,
    pub(in crate::questions) approved_at: Option<String>,
    pub(in crate::questions) self_approved: bool,
    pub(in crate::questions) updated_at: String,
}

pub(in crate::questions) fn columns() -> String {
    format!(
        "b.id, b.subject_id, s.name as subject_name, b.name, b.rules, b.status, b.created_by_id,
         b.created_by_name, b.approved_by_name, to_char(b.approved_at, {ISO}) as approved_at,
         b.self_approved, to_char(b.updated_at, {ISO}) as updated_at"
    )
}

/// The blueprint of this institution with its subject's name, or a 404.
pub(in crate::questions) async fn find(
    conn: &mut PgConnection,
    workspace_id: &str,
    id: &str,
) -> Result<BlueprintRow, AppError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from paper_blueprint b join subject s on s.id = b.subject_id
          where b.id = $1 and b.workspace_id = $2",
        columns()
    )))
    .bind(id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiError::not_found(NOT_FOUND).into())
}

#[derive(FromRow)]
struct PoolRow {
    question_id: String,
    version_id: String,
    version: i32,
    tags: Vec<String>,
    difficulty: String,
    marks: i32,
}

/// The questions a paper in this subject may draw from: the approved version of every question in
/// use. A draft, a version in review, a superseded version and a retired question are never in it.
pub(in crate::questions) async fn approved_pool(
    conn: &mut PgConnection,
    workspace_id: &str,
    subject_id: &str,
) -> Result<Vec<DrawCandidate>, sqlx::Error> {
    let rows: Vec<PoolRow> = sqlx::query_as(
        "select v.question_id, v.id as version_id, v.version, v.tags, v.difficulty, v.marks
           from question_version v join question q on q.id = v.question_id
          where q.workspace_id = $1 and q.subject_id = $2 and q.status = 'active' and v.status = 'approved'",
    )
    .bind(workspace_id)
    .bind(subject_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| DrawCandidate {
            question_id: r.question_id,
            version_id: r.version_id,
            version: r.version,
            tags: r.tags,
            difficulty: Difficulty::parse(&r.difficulty).unwrap_or(Difficulty::Medium),
            marks: r.marks,
        })
        .collect())
}

pub(in crate::questions) fn dto(
    access: &Access,
    row: BlueprintRow,
    pool: &[DrawCandidate],
    draws: i64,
) -> Blueprint {
    let rules = row.rules.0;
    let drawable = !rules.is_empty() && draw_paper(pool, &rules, &row.id).shortfalls.is_empty();
    Blueprint {
        questions: rules.iter().map(|r| r.count).sum(),
        rules: rules
            .into_iter()
            .map(|rule| BlueprintRuleView {
                available: pool
                    .iter()
                    .filter(|c| meets_rule(&c.tags, c.difficulty, &rule))
                    .count(),
                tag: rule.tag,
                difficulty: rule.difficulty,
                count: rule.count,
            })
            .collect(),
        drawable,
        own_work: row.created_by_id.as_deref() == Some(access.member_id.as_str()),
        may_change: may_change(access, row.created_by_id.as_deref()),
        id: row.id,
        name: row.name,
        subject_id: row.subject_id,
        subject_name: row.subject_name,
        status: row.status,
        created_by_name: row.created_by_name,
        approved_by_name: row.approved_by_name,
        approved_at: row.approved_at,
        self_approved: row.self_approved,
        draws,
        updated_at: row.updated_at,
    }
}

async fn draw_count(
    conn: &mut PgConnection,
    workspace_id: &str,
    blueprint_id: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from paper_draw where workspace_id = $1 and blueprint_id = $2",
    )
    .bind(workspace_id)
    .bind(blueprint_id)
    .fetch_one(conn)
    .await
}

/// One blueprint as the screens show it.
pub(in crate::questions) async fn read(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<Blueprint, AppError> {
    let row = find(conn, &access.workspace_id, id).await?;
    let pool = approved_pool(conn, &access.workspace_id, &row.subject_id).await?;
    let draws = draw_count(conn, &access.workspace_id, id).await?;
    Ok(dto(access, row, &pool, draws))
}

/// The blueprints, each with how many approved questions its rules find.
#[utoipa::path(
    get,
    path = "/v1/question-blueprints",
    tag = "questions",
    params(("subjectId" = Option<String>, Query, description = "Only this subject")),
    responses(
        (status = 200, body = BlueprintList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn list(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    params: Params,
) -> Result<Json<BlueprintList>, AppError> {
    let query = input::subject_query(&params)?;
    let subject = query.text("subjectId").filter(|s| !s.is_empty());
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows: Vec<BlueprintRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from paper_blueprint b join subject s on s.id = b.subject_id
          where b.workspace_id = $1 and ($2::text is null or b.subject_id = $2)
          order by s.name, b.name, b.id",
        columns()
    )))
    .bind(&access.workspace_id)
    .bind(subject)
    .fetch_all(&mut *conn)
    .await?;
    let draws: Vec<(String, i64)> = sqlx::query_as(
        "select blueprint_id, count(*) from paper_draw where workspace_id = $1 group by blueprint_id",
    )
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut pools: Vec<(String, Vec<DrawCandidate>)> = Vec::new();
    let mut blueprints = Vec::with_capacity(rows.len());
    for row in rows {
        if !pools
            .iter()
            .any(|(subject_id, _)| *subject_id == row.subject_id)
        {
            let pool = approved_pool(conn, &access.workspace_id, &row.subject_id).await?;
            pools.push((row.subject_id.clone(), pool));
        }
        let pool = pools
            .iter()
            .find(|(subject_id, _)| *subject_id == row.subject_id)
            .map_or(&[][..], |(_, pool)| pool.as_slice());
        let count = draws
            .iter()
            .find(|(id, _)| *id == row.id)
            .map_or(0, |(_, n)| *n);
        blueprints.push(dto(&access, row, pool, count));
    }
    Ok(Json(BlueprintList { blueprints }))
}

/// One blueprint.
#[utoipa::path(
    get,
    path = "/v1/question-blueprints/{id}",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 200, body = BlueprintEnvelope),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn get(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    Path(id): Path<String>,
) -> Result<Json<BlueprintEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let blueprint = read(tx.conn(), &access, &id).await?;
    Ok(Json(BlueprintEnvelope { blueprint }))
}
