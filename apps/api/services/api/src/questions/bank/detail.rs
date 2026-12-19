//! One question: every version, its history and the papers that used it.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::questions::{
    bank::list::LatestVersion,
    model::{self, ISO, QuestionVersion, VersionRow, version_columns},
    policy::QuestionsView,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::record_id,
    state::AppState,
};

/// One line of a question's history.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct QuestionEvent {
    /// The line.
    pub id: String,
    /// `created`, `drafted`, `submitted`, `approved`, `returned`, `retired`, `reinstated` or `drawn`.
    pub kind: String,
    /// The version it concerns (0 when none had been approved).
    pub version: i32,
    /// Who did it.
    pub actor_name: String,
    /// What was said.
    pub note: String,
    /// When.
    pub at: String,
}

/// Where a version of a question was used.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct QuestionUse {
    /// The paper drawn.
    pub draw_id: String,
    /// Its name.
    pub draw_name: String,
    /// The blueprint behind it.
    pub blueprint_id: String,
    /// The blueprint's name.
    pub blueprint_name: String,
    /// The version it drew.
    pub version: i32,
    /// When.
    pub at: String,
}

/// A question with all it holds.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionDetail {
    /// The question.
    pub id: String,
    /// Its subject.
    pub subject_id: String,
    /// The subject's name.
    pub subject_name: String,
    /// `active` or `retired`.
    pub status: String,
    /// The version papers draw from; null until one is approved.
    pub approved_version: Option<i32>,
    /// The newest version, whatever its state.
    pub latest: LatestVersion,
    /// The newest version's difficulty.
    pub difficulty: String,
    /// The newest version's tags.
    pub tags: Vec<String>,
    /// The newest version's marks.
    pub marks: i32,
    /// How many papers have drawn any version of it.
    pub uses: usize,
    /// When it last changed.
    pub updated_at: String,
    /// Every version, newest first.
    pub versions: Vec<QuestionVersion>,
    /// Its history, oldest first.
    pub events: Vec<QuestionEvent>,
    /// The papers that drew it, newest first.
    pub used_in: Vec<QuestionUse>,
}

/// A question in an envelope.
#[derive(Debug, Serialize, ToSchema)]
pub struct QuestionEnvelope {
    /// The question.
    pub question: QuestionDetail,
}

/// Reads a question as the screens show it.
pub(in crate::questions) async fn read(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<QuestionDetail, AppError> {
    let row = model::find(conn, &access.workspace_id, id).await?;
    let versions: Vec<VersionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from question_version v where v.question_id = $1 order by v.version desc",
        version_columns("v")
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let events: Vec<QuestionEvent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, kind, version, actor_name, note, to_char(\"at\", {ISO}) as at
           from question_event where question_id = $1 order by \"at\", id"
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let used_in: Vec<QuestionUse> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.id as draw_id, d.name as draw_name, b.id as blueprint_id, b.name as blueprint_name,
                v.version, to_char(d.created_at, {ISO}) as at
           from paper_draw_question x
           join question_version v on v.id = x.question_version_id
           join paper_draw d on d.id = x.draw_id
           join paper_blueprint b on b.id = d.blueprint_id
          where v.question_id = $1
          order by d.created_at desc, d.id"
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let uses = used_in
        .iter()
        .map(|u| u.draw_id.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let newest = versions.first().ok_or(api_contract::ApiError::Internal)?;
    Ok(QuestionDetail {
        latest: LatestVersion {
            version: newest.version,
            status: newest.status.clone(),
            stem: newest.stem.clone(),
        },
        difficulty: newest.difficulty.clone(),
        tags: newest.tags.clone(),
        marks: newest.marks,
        uses,
        versions: versions.iter().map(|v| v.dto(access)).collect(),
        id: row.id,
        subject_id: row.subject_id,
        subject_name: row.subject_name,
        status: row.status,
        approved_version: row.approved_version,
        updated_at: row.updated_at,
        events,
        used_in,
    })
}

/// One question: every version, its history and the papers that used it.
#[utoipa::path(
    get,
    path = "/v1/questions/{id}",
    tag = "questions",
    params(("id" = String, Path, description = "The question")),
    responses(
        (status = 200, body = QuestionEnvelope),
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
) -> Result<Json<QuestionEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let question = read(tx.conn(), &access, &id).await?;
    Ok(Json(QuestionEnvelope { question }))
}
