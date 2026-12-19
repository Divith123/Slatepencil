//! The answers to a form, read by whoever may: one by one, added up, and erased.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_operations::forms::{Question, QuestionSummary, summarise};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::{FromRow, PgConnection, types::Json as SqlJson};
use utoipa::ToSchema;

use crate::forms::{
    answers::retention::purge_form,
    model::{self, ISO},
    policy::{FormsDelete, FormsView},
    request::query,
    sending::lifecycle::must_manage,
    sending::recipients::{PersonRef, person_name},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Page, PageBounds, Params, record_id},
    state::AppState,
};

/// The most responses a summary or a file reads; a form is not for more people than this.
pub(in crate::forms) const READ_MAX: i64 = 10_000;

/// One response.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    /// The response.
    pub id: String,
    /// The version of the form answered.
    pub version: i32,
    /// Who it is about; none on an anonymous form.
    pub person: Option<PersonRef>,
    /// Who answered; empty on an anonymous form.
    pub responded_by_name: String,
    /// When it was given.
    pub submitted_at: String,
    /// `given`, `declined` or `withdrawn` on a form that asks consent.
    pub consent: Option<String>,
    /// The answers by question id.
    #[schema(value_type = Object)]
    pub answers: Value,
    /// When the answers are erased.
    pub expires_at: String,
}

/// A page of responses.
#[derive(Debug, Serialize, ToSchema)]
pub struct ResponseList {
    /// The responses on this page, newest first.
    pub responses: Vec<Response>,
    /// How many there are in all.
    pub total: i64,
    /// Every question asked in any version, the latest wording of each.
    #[schema(value_type = Vec<Object>)]
    pub questions: Vec<Question>,
}

/// The answers added up.
#[derive(Debug, Serialize, ToSchema)]
pub struct Summary {
    /// How many responses were added up.
    pub responses: usize,
    /// Totals for each question.
    #[schema(value_type = Vec<Object>)]
    pub questions: Vec<QuestionSummary>,
}

/// How many answers were erased.
#[derive(Debug, Serialize, ToSchema)]
pub struct Erased {
    /// The number erased.
    pub erased: u64,
}

#[derive(FromRow)]
pub(in crate::forms) struct ResponseRow {
    pub(in crate::forms) id: String,
    pub(in crate::forms) version: i32,
    pub(in crate::forms) answers: SqlJson<Value>,
    pub(in crate::forms) consent: Option<String>,
    pub(in crate::forms) responded_by_name: String,
    pub(in crate::forms) submitted_at: String,
    pub(in crate::forms) expires_at: String,
    pub(in crate::forms) person_id: Option<String>,
    pub(in crate::forms) first_name: Option<String>,
    pub(in crate::forms) last_name: Option<String>,
    pub(in crate::forms) admission_number: Option<String>,
    pub(in crate::forms) class_name: Option<String>,
}

impl ResponseRow {
    /// The name the response is about, empty when it is about no one.
    pub(in crate::forms) fn name(&self) -> String {
        person_name(
            self.first_name.as_deref().unwrap_or_default(),
            self.last_name.as_deref().unwrap_or_default(),
        )
    }
}

/// Responses to a form, newest first.
pub(in crate::forms) async fn rows(
    conn: &mut PgConnection,
    form: &str,
    window: (i64, i64),
) -> Result<Vec<ResponseRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select fr.id, fr.version, fr.answers, fr.consent, fr.responded_by_name,
                to_char(fr.submitted_at, {ISO}) as submitted_at, to_char(fr.expires_at, {ISO}) as expires_at,
                s.id as person_id, s.first_name, s.last_name, s.admission_number, c.name as class_name
           from form_response fr
           left join student s on s.id = fr.student_id
           left join school_class c on c.id = s.class_id
          where fr.form_id = $1
          order by fr.submitted_at desc, fr.id limit $2 offset $3"
    )))
    .bind(form)
    .bind(window.0)
    .bind(window.1)
    .fetch_all(conn)
    .await
}

/// Every question asked in any version, the latest wording of each, in the order first asked.
pub(in crate::forms) async fn questions_of(
    conn: &mut PgConnection,
    form: &str,
) -> Result<Vec<Question>, sqlx::Error> {
    let versions: Vec<SqlJson<Vec<Question>>> =
        sqlx::query_scalar("select questions from form_version where form_id = $1 order by number")
            .bind(form)
            .fetch_all(conn)
            .await?;
    let mut kept: Vec<Question> = Vec::new();
    for question in versions.into_iter().flat_map(|v| v.0) {
        match kept.iter_mut().find(|k| k.id == question.id) {
            Some(slot) => *slot = question,
            None => kept.push(question),
        }
    }
    Ok(kept)
}

/// The form, held by a reader who may read its responses, with expired answers erased.
pub(in crate::forms) async fn readable(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<model::FormRow, AppError> {
    let row = model::find_form(conn, &access.workspace_id, id, false).await?;
    must_manage(conn, access, id, row.created_by_id.as_deref()).await?;
    purge_form(conn, id).await?;
    Ok(row)
}

/// The answers to a form, one response at a time.
#[utoipa::path(
    get,
    path = "/v1/forms/{id}/responses",
    tag = "forms",
    params(
        ("id" = String, Path, description = "The form"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = ResponseList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn list(
    State(state): State<AppState>,
    access: Permitted<FormsView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<ResponseList>, AppError> {
    record_id(&id)?;
    query::run(&params, query::page_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    readable(conn, &access, &id).await?;
    let found = rows(conn, &id, (page.limit, page.offset)).await?;
    let total: i64 = sqlx::query_scalar("select count(*) from form_response where form_id = $1")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    let questions = questions_of(conn, &id).await?;
    let responses = found
        .into_iter()
        .map(|one| Response {
            person: one.person_id.clone().map(|person| PersonRef {
                name: one.name(),
                id: person,
                admission_number: one.admission_number.clone().unwrap_or_default(),
                class_name: one.class_name.clone(),
            }),
            id: one.id,
            version: one.version,
            responded_by_name: one.responded_by_name,
            submitted_at: one.submitted_at,
            consent: one.consent,
            answers: one.answers.0,
            expires_at: one.expires_at,
        })
        .collect();
    tx.commit().await?;
    Ok(Json(ResponseList {
        responses,
        total,
        questions,
    }))
}

/// The answers to a form added up, question by question.
#[utoipa::path(
    get,
    path = "/v1/forms/{id}/summary",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = Summary),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn summary(
    State(state): State<AppState>,
    access: Permitted<FormsView>,
    Path(id): Path<String>,
) -> Result<Json<Summary>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    readable(conn, &access, &id).await?;
    let answers: Vec<SqlJson<Value>> = sqlx::query_scalar(
        "select answers from form_response
          where form_id = $1 and (consent is null or consent = 'given')
          order by submitted_at desc, id limit $2",
    )
    .bind(&id)
    .bind(READ_MAX)
    .fetch_all(&mut *conn)
    .await?;
    let questions = questions_of(conn, &id).await?;
    let answers: Vec<Value> = answers.into_iter().map(|a| a.0).collect();
    tx.commit().await?;
    Ok(Json(Summary {
        responses: answers.len(),
        questions: summarise(&questions, &answers),
    }))
}

/// Erase every answer to a form now. Who answered stays recorded, so nobody is asked twice.
#[utoipa::path(
    post,
    path = "/v1/forms/{id}/erase",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = Erased),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn erase(
    State(state): State<AppState>,
    access: Permitted<FormsDelete>,
    Path(id): Path<String>,
) -> Result<Json<Erased>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::find_form(conn, &access.workspace_id, &id, false).await?;
    must_manage(conn, &access, &id, row.created_by_id.as_deref()).await?;
    let gone = sqlx::query("delete from form_response where form_id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(Erased {
        erased: gone.rows_affected(),
    }))
}
