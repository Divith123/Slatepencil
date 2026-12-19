//! Reading the bank: the questions found, how the whole bank stands, and the tags in use.

use axum::{Json, extract::State};
use domain_academic::questions::normalize_tags;
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

use crate::questions::{input, model::ISO, policy::QuestionsView};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Page, PageBounds, Params, like_pattern},
    state::AppState,
};

/// The newest version of each question of the institution, whatever its state.
const LATEST: &str = "latest as (
    select distinct on (question_id) question_id, version, status, stem, difficulty, tags, marks, created_by_id
      from question_version where workspace_id = $1 order by question_id, version desc)";

/// The newest version of a question.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LatestVersion {
    /// Its number.
    pub version: i32,
    /// `draft`, `in-review`, `approved` or `superseded`.
    pub status: String,
    /// The question.
    pub stem: String,
}

/// A question in a list.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionSummary {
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
    /// `easy`, `medium` or `hard`.
    pub difficulty: String,
    /// The tags.
    pub tags: Vec<String>,
    /// The marks.
    pub marks: i32,
    /// How many papers have drawn any version of it.
    pub uses: i32,
    /// When it last changed.
    pub updated_at: String,
}

/// How the whole bank stands, whatever the list is filtered to.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BankCounts {
    /// Questions in use that have an approved version, which papers may draw.
    pub approved: i32,
    /// Questions whose newest version waits for a second person.
    pub in_review: i32,
    /// Questions whose newest version is still being written.
    pub drafts: i32,
    /// Retired questions.
    pub retired: i32,
}

/// A page of the bank.
#[derive(Debug, Serialize, ToSchema)]
pub struct QuestionList {
    /// The questions, newest change first.
    pub questions: Vec<QuestionSummary>,
    /// How many questions match the filters.
    pub total: i64,
    /// How the whole bank stands.
    pub counts: BankCounts,
}

#[derive(FromRow)]
struct ListRow {
    id: String,
    subject_id: String,
    subject_name: String,
    status: String,
    approved_version: Option<i32>,
    updated_at: String,
    version: i32,
    latest_status: String,
    stem: String,
    difficulty: String,
    tags: Vec<String>,
    marks: i32,
}

const FILTER: &str = "q.workspace_id = $1
    and ($2::text is null or q.subject_id = $2)
    and ($3::text is null or q.status = $3)
    and ($4::text is null or l.difficulty = $4)
    and ($5::text is null or l.tags @> array[$5]::text[])
    and ($6::text is null or l.stem ilike $6)
    and ($7::text is null or l.status = $7)
    and ($8::text is null or l.created_by_id = $8)";

/// What a list is narrowed to.
struct Filters<'a> {
    subject: Option<&'a str>,
    status: Option<&'a str>,
    difficulty: Option<&'a str>,
    tag: Option<String>,
    words: Option<String>,
    review: Option<&'a str>,
    mine: Option<String>,
}

impl Filters<'_> {
    async fn rows(
        &self,
        conn: &mut PgConnection,
        workspace_id: &str,
        page: Page,
    ) -> Result<Vec<ListRow>, sqlx::Error> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "with {LATEST}
             select q.id, q.subject_id, s.name as subject_name, q.status, q.approved_version,
                    to_char(q.updated_at, {ISO}) as updated_at,
                    l.version, l.status as latest_status, l.stem, l.difficulty, l.tags, l.marks
               from question q
               join latest l on l.question_id = q.id
               join subject s on s.id = q.subject_id
              where {FILTER}
              order by q.updated_at desc, q.id limit $9 offset $10"
        )))
        .bind(workspace_id)
        .bind(self.subject)
        .bind(self.status)
        .bind(self.difficulty)
        .bind(&self.tag)
        .bind(&self.words)
        .bind(self.review)
        .bind(&self.mine)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(conn)
        .await
    }

    async fn total(&self, conn: &mut PgConnection, workspace_id: &str) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "with {LATEST}
             select count(*) from question q join latest l on l.question_id = q.id where {FILTER}"
        )))
        .bind(workspace_id)
        .bind(self.subject)
        .bind(self.status)
        .bind(self.difficulty)
        .bind(&self.tag)
        .bind(&self.words)
        .bind(self.review)
        .bind(&self.mine)
        .fetch_one(conn)
        .await
    }
}

/// How the whole bank stands, whatever the list is filtered to.
async fn bank_counts(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<BankCounts, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with {LATEST}
         select (count(*) filter (where q.status = 'active' and q.approved_version is not null))::int as approved,
                (count(*) filter (where l.status = 'in-review'))::int as in_review,
                (count(*) filter (where l.status = 'draft'))::int as drafts,
                (count(*) filter (where q.status = 'retired'))::int as retired
           from question q join latest l on l.question_id = q.id where q.workspace_id = $1"
    )))
    .bind(workspace_id)
    .fetch_one(conn)
    .await
}

/// The questions of the bank, newest change first.
#[utoipa::path(
    get,
    path = "/v1/questions",
    tag = "questions",
    params(
        ("subjectId" = Option<String>, Query, description = "Only this subject"),
        ("status" = Option<String>, Query, description = "`active` or `retired`"),
        ("difficulty" = Option<String>, Query, description = "`easy`, `medium` or `hard`"),
        ("tag" = Option<String>, Query, description = "Only questions carrying this tag"),
        ("q" = Option<String>, Query, description = "Words in the question (at most 200 characters)"),
        ("show" = Option<String>, Query, description = "`review` for those waiting for a second person, `mine` for the caller's own"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = QuestionList),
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
) -> Result<Json<QuestionList>, AppError> {
    let query = input::question_query(&params)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let text = |name: &str| query.text(name).filter(|t| !t.is_empty());
    let show = text("show");
    let filters = Filters {
        subject: text("subjectId"),
        status: text("status"),
        difficulty: text("difficulty"),
        tag: text("tag").map(|t| normalize_tags(&[t]).into_iter().next().unwrap_or_default()),
        words: text("q").map(like_pattern),
        review: (show == Some("review")).then_some("in-review"),
        mine: (show == Some("mine")).then(|| access.member_id.clone()),
    };

    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let rows = filters.rows(conn, &access.workspace_id, page).await?;
    let total = filters.total(conn, &access.workspace_id).await?;
    let counts = bank_counts(conn, &access.workspace_id).await?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let uses: Vec<(String, i32)> = sqlx::query_as(
        "select v.question_id, count(distinct d.draw_id)::int
           from paper_draw_question d join question_version v on v.id = d.question_version_id
          where v.workspace_id = $1 and v.question_id = any($2)
          group by v.question_id",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let questions = rows
        .into_iter()
        .map(|row| QuestionSummary {
            uses: uses
                .iter()
                .find(|(id, _)| *id == row.id)
                .map_or(0, |(_, n)| *n),
            latest: LatestVersion {
                version: row.version,
                status: row.latest_status,
                stem: row.stem,
            },
            id: row.id,
            subject_id: row.subject_id,
            subject_name: row.subject_name,
            status: row.status,
            approved_version: row.approved_version,
            difficulty: row.difficulty,
            tags: row.tags,
            marks: row.marks,
            updated_at: row.updated_at,
        })
        .collect();
    Ok(Json(QuestionList {
        questions,
        total,
        counts,
    }))
}

/// A tag in use in the bank.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct QuestionTag {
    /// The tag.
    pub tag: String,
    /// How many questions carry it.
    pub questions: i32,
    /// How many of those papers may draw.
    pub ready: i32,
}

/// The tags in use.
#[derive(Debug, Serialize, ToSchema)]
pub struct QuestionTags {
    /// The tags, in order.
    pub tags: Vec<QuestionTag>,
}

/// The tags in use, with how many questions carry each and how many of those papers may draw.
#[utoipa::path(
    get,
    path = "/v1/questions/tags",
    tag = "questions",
    params(("subjectId" = Option<String>, Query, description = "Only this subject")),
    responses(
        (status = 200, body = QuestionTags),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn tags(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    params: Params,
) -> Result<Json<QuestionTags>, AppError> {
    let query = input::subject_query(&params)?;
    let subject = query.text("subjectId").filter(|s| !s.is_empty());
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let tags = sqlx::query_as(
        "with newest as (
            select distinct on (v.question_id) v.tags
              from question_version v join question q on q.id = v.question_id
             where q.workspace_id = $1 and ($2::text is null or q.subject_id = $2)
             order by v.question_id, v.version desc
         ), ready as (
            select v.tags
              from question_version v join question q on q.id = v.question_id
             where q.workspace_id = $1 and ($2::text is null or q.subject_id = $2)
               and q.status = 'active' and v.status = 'approved'
         )
         select tag, sum(questions)::int as questions, sum(ready)::int as ready
           from (select unnest(tags) as tag, 1 as questions, 0 as ready from newest
                 union all
                 select unnest(tags) as tag, 0 as questions, 1 as ready from ready) tagged
          group by tag order by tag",
    )
    .bind(&access.workspace_id)
    .bind(subject)
    .fetch_all(tx.conn())
    .await?;
    Ok(Json(QuestionTags { tags }))
}
