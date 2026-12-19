//! The forms list and one form.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;

use super::{
    model::{self, Form, FormEnvelope, FormRow},
    policy::FormsView,
    request::query,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Page, PageBounds, Params, like_pattern, record_id, search_text},
    shared::workspace_now,
    state::AppState,
};

/// A page of forms with the totals the strip above the list shows.
#[derive(Debug, Serialize, ToSchema)]
pub struct FormList {
    /// The forms on this page, last changed first.
    pub forms: Vec<Form>,
    /// How many match in all.
    pub total: i64,
    /// How many forms are in each state, and how many answers wait.
    pub counts: FormCounts,
}

/// How many forms are in each state.
#[derive(Debug, Serialize, ToSchema)]
pub struct FormCounts {
    /// Drafts.
    pub draft: i64,
    /// Open.
    pub open: i64,
    /// Closed.
    pub closed: i64,
    /// Answers waiting to be given, across the forms in force.
    pub waiting: i64,
    /// Answers given, across the forms in force.
    pub answered: i64,
}

/// A draft is seen by its author, its reviewers and those who may delete forms.
const SCOPE: &str =
    "form.workspace_id = $1 and ($2 or form.status <> 'draft' or form.created_by_id = $3
    or exists (select 1 from form_reviewer r where r.form_id = form.id and r.member_id = $3))";
const OPEN: &str =
    "(form.status = 'open' and (form.closes_on is null or form.closes_on >= $4::date))";
const CLOSED: &str =
    "(form.status = 'closed' or (form.status = 'open' and form.closes_on < $4::date))";

/// How many forms are in each state, and how many answers wait.
async fn counts_of(
    conn: &mut PgConnection,
    access: &Access,
    can_delete: bool,
    today: &str,
) -> Result<FormCounts, sqlx::Error> {
    let (draft, open, closed): (i64, i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select count(*) filter (where form.status = 'draft'), count(*) filter (where {OPEN}),
                count(*) filter (where {CLOSED}) from form where {SCOPE}"
    )))
    .bind(&access.workspace_id)
    .bind(can_delete)
    .bind(&access.member_id)
    .bind(today)
    .fetch_one(&mut *conn)
    .await?;
    let (waiting, answered): (i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select count(*) filter (where r.responded_at is null),
                count(*) filter (where r.responded_at is not null)
           from form_recipient r join form on form.id = r.form_id where {SCOPE} and {OPEN}"
    )))
    .bind(&access.workspace_id)
    .bind(can_delete)
    .bind(&access.member_id)
    .bind(today)
    .fetch_one(conn)
    .await?;
    Ok(FormCounts {
        draft,
        open,
        closed,
        waiting,
        answered,
    })
}

/// Forms, with how many have been asked and have answered.
#[utoipa::path(
    get,
    path = "/v1/forms",
    tag = "forms",
    params(
        ("q" = Option<String>, Query, description = "Part of a name or description (at most 80 characters)"),
        ("kind" = Option<String>, Query, description = "form, survey, poll or consent"),
        ("status" = Option<String>, Query, description = "draft, open or closed"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = FormList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<FormsView>,
    params: Params,
) -> Result<Json<FormList>, AppError> {
    let query = query::run(&params, query::forms_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let can_delete = authz::roles::can(&access.role, "forms.delete");
    let words = search_text(query.text("q"));
    let pattern = (!words.is_empty()).then(|| like_pattern(&words));
    let status = query
        .text("status")
        .filter(|s| matches!(*s, "draft" | "open" | "closed"));
    let filter = format!(
        "{SCOPE} and ($5::text is null or form.name ilike $5 or form.description ilike $5)
           and ($6::text is null or form.kind = $6)
           and ($7::text is null or ($7 = 'draft' and form.status = 'draft')
                or ($7 = 'open' and {OPEN}) or ($7 = 'closed' and {CLOSED}))"
    );
    let columns = model::columns();
    let rows: Vec<FormRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {columns} from form where {filter} order by form.updated_at desc, form.id limit $8 offset $9"
    )))
    .bind(&access.workspace_id)
    .bind(can_delete)
    .bind(&access.member_id)
    .bind(&today)
    .bind(&pattern)
    .bind(query.text("kind"))
    .bind(status)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select count(*) from form where {filter}"
    )))
    .bind(&access.workspace_id)
    .bind(can_delete)
    .bind(&access.member_id)
    .bind(&today)
    .bind(&pattern)
    .bind(query.text("kind"))
    .bind(status)
    .fetch_one(&mut *conn)
    .await?;
    let counts = counts_of(conn, &access, can_delete, &today).await?;
    let forms = model::present(conn, &access, rows, &today).await?;
    Ok(Json(FormList {
        forms,
        total,
        counts,
    }))
}

/// One form with its questions.
#[utoipa::path(
    get,
    path = "/v1/forms/{id}",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = FormEnvelope),
        (status = 404, description = "No such form, or a draft the caller may not see", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn get(
    State(state): State<AppState>,
    access: Permitted<FormsView>,
    Path(id): Path<String>,
) -> Result<Json<FormEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let form = model::detail(conn, &access, &id, &today).await?;
    Ok(Json(FormEnvelope { form }))
}
