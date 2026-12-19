//! Drawing papers. A paper is drawn from an approved blueprint, out of approved questions only, and
//! keeps the exact versions it drew and the seed it was drawn with, so a later edit to a question
//! never changes a paper that was already drawn, and the paper can be drawn again from its seed.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_academic::questions::{Drawn, draw_paper};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::questions::{
    bank::fields,
    blueprint::blueprints::{approved_pool, find},
    input,
    model::{may_know_key, record_event},
    papers::drawn::{
        ExamPaperChoices, Narrowed, PaperDrawEnvelope, PaperDrawList, read, summaries,
    },
    policy::{QuestionsEdit, QuestionsView},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, Page, PageBounds, Params, record_id},
    state::AppState,
};

/// The exam paper a draw is for must be this institution's, in the blueprint's subject.
async fn assert_paper(
    conn: &mut PgConnection,
    workspace_id: &str,
    subject_id: &str,
    paper_id: &str,
) -> Result<(), AppError> {
    let found: Option<String> = sqlx::query_scalar(
        "select p.subject_id from exam_paper p join exam e on e.id = p.exam_id
          where p.id = $1 and e.workspace_id = $2",
    )
    .bind(paper_id)
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    match found {
        None => Err(ApiError::not_found("That paper was not found.").into()),
        Some(subject) if subject != subject_id => {
            Err(ApiError::invalid("That paper is for a different {subject}.").into())
        }
        Some(_) => Ok(()),
    }
}

/// What a drawn paper is filed under.
struct Stored<'a> {
    id: &'a str,
    blueprint_id: &'a str,
    name: &'a str,
    seed: &'a str,
    paper_id: Option<&'a str>,
}

/// Writes a drawn paper, the exact versions it drew, and a line in each question's history.
async fn store(
    conn: &mut PgConnection,
    access: &Access,
    stored: &Stored<'_>,
    drawn: &Drawn,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into paper_draw (id, workspace_id, blueprint_id, name, seed, exam_paper_id, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(stored.id)
    .bind(&access.workspace_id)
    .bind(stored.blueprint_id)
    .bind(stored.name)
    .bind(stored.seed)
    .bind(stored.paper_id)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "insert into paper_draw_question (draw_id, position, question_version_id, marks)
         select $1, position, version_id, marks
           from unnest($2::int[], $3::text[], $4::int[]) as t(position, version_id, marks)",
    )
    .bind(stored.id)
    .bind(
        (0..drawn.picked.len())
            .map(|p| i32::try_from(p).unwrap_or(i32::MAX))
            .collect::<Vec<_>>(),
    )
    .bind(
        drawn
            .picked
            .iter()
            .map(|p| p.version_id.clone())
            .collect::<Vec<_>>(),
    )
    .bind(drawn.picked.iter().map(|p| p.marks).collect::<Vec<_>>())
    .execute(&mut *conn)
    .await?;
    for one in &drawn.picked {
        record_event(
            conn,
            access,
            &one.question_id,
            one.version,
            "drawn",
            stored.name,
        )
        .await?;
    }
    Ok(())
}

/// Draw a paper from an approved blueprint.
#[utoipa::path(
    post,
    path = "/v1/question-blueprints/{id}/papers",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    request_body(content = Value, description = "name; seed?, paperId? (an exam paper of the blueprint's subject)"),
    responses(
        (status = 201, body = PaperDrawEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The blueprint is not approved, or a rule falls short", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn draw(
    State(state): State<AppState>,
    access: Permitted<QuestionsEdit>,
    Path(blueprint_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<PaperDrawEnvelope>), AppError> {
    record_id(&blueprint_id)?;
    let kept = input::draw_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &blueprint_id).await?;
    if row.status != "approved" {
        return Err(ApiError::conflict(
            "blueprint-not-approved",
            "Papers are drawn from an approved blueprint.",
        )
        .into());
    }
    let paper_id = kept.text("paperId").filter(|p| !p.is_empty());
    if let Some(paper) = paper_id {
        assert_paper(conn, &access.workspace_id, &row.subject_id, paper).await?;
    }
    let seed = kept.text("seed").filter(|s| !s.is_empty()).map_or_else(
        || {
            Uuid::new_v4()
                .simple()
                .to_string()
                .chars()
                .take(8)
                .collect()
        },
        str::to_owned,
    );
    let name = fields::name_in(&kept);
    let pool = approved_pool(conn, &access.workspace_id, &row.subject_id).await?;
    let drawn = draw_paper(&pool, &row.rules.0, &seed);
    if !drawn.shortfalls.is_empty() {
        let lines: Vec<String> = drawn
            .shortfalls
            .iter()
            .map(|s| {
                format!(
                    "Rule {} asks for {} questions but only {} are approved.",
                    s.rule + 1,
                    s.wanted,
                    s.found
                )
            })
            .collect();
        return Err(ApiError::conflict("rule-short", lines.join(" ")).into());
    }
    let id = Uuid::new_v4().to_string();
    let stored = Stored {
        id: &id,
        blueprint_id: &blueprint_id,
        name: &name,
        seed: &seed,
        paper_id,
    };
    store(conn, &access, &stored, &drawn).await?;
    let paper = read(conn, &access.workspace_id, &id, false).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(PaperDrawEnvelope { paper })))
}

/// The papers drawn from a blueprint, newest first.
#[utoipa::path(
    get,
    path = "/v1/question-blueprints/{id}/papers",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 200, body = PaperDrawList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn list_for(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    Path(id): Path<String>,
) -> Result<Json<PaperDrawList>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    find(conn, &access.workspace_id, &id).await?;
    let narrowed = Narrowed {
        subject: None,
        blueprint: Some(&id),
        draw: None,
    };
    let page = Page::read(None, None, PageBounds::default());
    let (papers, total) = summaries(conn, &access.workspace_id, &narrowed, page).await?;
    Ok(Json(PaperDrawList { papers, total }))
}

/// Every paper drawn, newest first, a page at a time.
#[utoipa::path(
    get,
    path = "/v1/question-blueprints/papers",
    tag = "questions",
    params(
        ("subjectId" = Option<String>, Query, description = "Only this subject"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = PaperDrawList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn list_all(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    params: Params,
) -> Result<Json<PaperDrawList>, AppError> {
    let query = input::papers_query(&params)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let narrowed = Narrowed {
        subject: query.text("subjectId").filter(|s| !s.is_empty()),
        blueprint: None,
        draw: None,
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let (papers, total) = summaries(tx.conn(), &access.workspace_id, &narrowed, page).await?;
    Ok(Json(PaperDrawList { papers, total }))
}

/// One drawn paper; add `?key=true` for its answer key (only those who write papers may ask).
#[utoipa::path(
    get,
    path = "/v1/question-blueprints/papers/{paperId}",
    tag = "questions",
    params(
        ("paperId" = String, Path, description = "The drawn paper"),
        ("key" = Option<String>, Query, description = "`true` for the answer key"),
    ),
    responses(
        (status = 200, body = PaperDrawEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Only those who write papers may see the answer key", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn paper(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    Path(paper_id): Path<String>,
    params: Params,
) -> Result<Json<PaperDrawEnvelope>, AppError> {
    record_id(&paper_id)?;
    let query = input::key_query(&params)?;
    let with_key = query.text("key") == Some("true");
    if with_key && !may_know_key(&access) {
        return Err(ApiError::Forbidden(
            "Only those who write papers may see the answer key.".to_owned(),
        )
        .into());
    }
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let paper = read(tx.conn(), &access.workspace_id, &paper_id, with_key).await?;
    Ok(Json(PaperDrawEnvelope { paper }))
}

/// The exam papers in the blueprint's subject a paper may be drawn for.
#[utoipa::path(
    get,
    path = "/v1/question-blueprints/{id}/exam-papers",
    tag = "questions",
    params(("id" = String, Path, description = "The blueprint")),
    responses(
        (status = 200, body = ExamPaperChoices),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::questions) async fn exam_papers(
    State(state): State<AppState>,
    access: Permitted<QuestionsView>,
    Path(id): Path<String>,
) -> Result<Json<ExamPaperChoices>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = find(conn, &access.workspace_id, &id).await?;
    let papers = sqlx::query_as(
        "select p.id as paper_id, e.id as exam_id, e.name as exam_name, c.name as class_name, p.max_marks,
                p.exam_date::text as exam_date,
                (select count(*) from paper_draw d where d.workspace_id = $1 and d.exam_paper_id = p.id)::int as drawn
           from exam_paper p
           join exam e on e.id = p.exam_id
           join school_class c on c.id = e.class_id
          where e.workspace_id = $1 and p.subject_id = $2
          order by e.start_date desc, e.name, c.name, p.id",
    )
    .bind(&access.workspace_id)
    .bind(&row.subject_id)
    .fetch_all(conn)
    .await?;
    Ok(Json(ExamPaperChoices { papers }))
}
