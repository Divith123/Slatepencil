//! Starting a form as a draft and changing it.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::calendar::is_day;
use domain_operations::forms::{FormInput, form_problems};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::forms::{
    authoring::merge,
    model::{self, FormEnvelope, FormRow, NOT_YOURS},
    policy::FormsEdit,
    request::input::{self, FormPatch},
    sending::audience::sync_recipients,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::workspace_now,
    state::AppState,
};

/// Refuses a form the shared rules refuse, with the first thing wrong.
pub(in crate::forms) fn refuse(problems: &[String]) -> Result<(), AppError> {
    match problems.first() {
        Some(first) => Err(ApiError::invalid(first.clone()).into()),
        None => Ok(()),
    }
}

/// The checks every form must pass to be kept: the shared rules, and a last day that exists.
pub(in crate::forms) fn fit_to_keep(input: &FormInput) -> Result<(), AppError> {
    refuse(&form_problems(input))?;
    if input.closes_on.as_deref().is_some_and(|day| !is_day(day)) {
        return Err(
            ApiError::invalid("Choose the last day it takes answers, or leave it empty.").into(),
        );
    }
    Ok(())
}

/// The groups and reviewers must be this institution's, and a reviewer must be staff.
pub(in crate::forms) async fn check_people(
    conn: &mut PgConnection,
    workspace: &str,
    input: &FormInput,
) -> Result<(), AppError> {
    if !input.all_classes && !input.class_ids.is_empty() {
        let found: i64 = sqlx::query_scalar(
            "select count(*) from school_class where workspace_id = $1 and id = any($2)",
        )
        .bind(workspace)
        .bind(&input.class_ids)
        .fetch_one(&mut *conn)
        .await?;
        if usize::try_from(found).ok() != Some(input.class_ids.len()) {
            return Err(ApiError::not_found("One of those {group.many} was not found.").into());
        }
    }
    if !input.reviewer_ids.is_empty() {
        let found: Vec<String> = sqlx::query_scalar(
            "select role from workspace_member where workspace_id = $1 and id = any($2)",
        )
        .bind(workspace)
        .bind(&input.reviewer_ids)
        .fetch_all(&mut *conn)
        .await?;
        if found.len() != input.reviewer_ids.len()
            || found.iter().any(|role| authz::roles::is_portal_role(role))
        {
            return Err(ApiError::not_found("One of those people was not found.").into());
        }
    }
    Ok(())
}

/// Replaces the groups and reviewers a form names.
pub(in crate::forms) async fn set_people(
    conn: &mut PgConnection,
    id: &str,
    input: &FormInput,
    classes: bool,
    reviewers: bool,
) -> Result<(), sqlx::Error> {
    if classes {
        sqlx::query("delete from form_class where form_id = $1")
            .bind(id)
            .execute(&mut *conn)
            .await?;
        if !input.all_classes && !input.class_ids.is_empty() {
            sqlx::query("insert into form_class (form_id, class_id) select $1, unnest($2::text[])")
                .bind(id)
                .bind(&input.class_ids)
                .execute(&mut *conn)
                .await?;
        }
    }
    if reviewers {
        sqlx::query("delete from form_reviewer where form_id = $1")
            .bind(id)
            .execute(&mut *conn)
            .await?;
        if !input.reviewer_ids.is_empty() {
            sqlx::query(
                "insert into form_reviewer (form_id, member_id) select $1, unnest($2::text[])",
            )
            .bind(id)
            .bind(&input.reviewer_ids)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// Start a form as a draft, owned by whoever writes it.
#[utoipa::path(
    post,
    path = "/v1/forms",
    tag = "forms",
    request_body(content = Value, description = "Any part of a form; what the shared rules need is checked when it is saved"),
    responses(
        (status = 201, body = FormEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "A group or reviewer that is not this institution's", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn create(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<FormEnvelope>), AppError> {
    let patch = input::form_body(&body)?;
    let form = merge::merge(&merge::blank(), &patch)?;
    fit_to_keep(&form)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    check_people(conn, &access.workspace_id, &form).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into form (id, workspace_id, name, description, kind, purpose, anonymous, allow_change,
            consent_text, retention_days, closes_on, questions, all_classes, created_by_id,
            created_by_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::date, $12, $13, $14, $15,
            now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&form.name)
    .bind(&form.description)
    .bind(form.kind.as_str())
    .bind(&form.purpose)
    .bind(form.anonymous)
    .bind(form.allow_change)
    .bind(&form.consent_text)
    .bind(i32::try_from(form.retention_days).unwrap_or(i32::MAX))
    .bind(&form.closes_on)
    .bind(sqlx::types::Json(&form.questions))
    .bind(form.all_classes)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    set_people(conn, &id, &form, true, true).await?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let detail = model::detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(FormEnvelope { form: detail })))
}

/// What has gone out cannot change what it is: its kind, whether it is anonymous, or what a
/// question asks for.
async fn refuse_breaking_change(
    conn: &mut PgConnection,
    row: &FormRow,
    input: &FormInput,
) -> Result<(), AppError> {
    if row.version == 0 {
        return Ok(());
    }
    if input.kind.as_str() != row.kind {
        return Err(ApiError::conflict(
            "kind-fixed",
            "A form that has gone out cannot become another kind.",
        )
        .into());
    }
    if input.anonymous != row.anonymous {
        return Err(ApiError::conflict(
            "anonymity-fixed",
            "A form that has gone out cannot change whether it is anonymous.",
        )
        .into());
    }
    let published: Option<sqlx::types::Json<Vec<domain_operations::forms::Question>>> =
        sqlx::query_scalar("select questions from form_version where form_id = $1 and number = $2")
            .bind(&row.id)
            .bind(row.version)
            .fetch_optional(conn)
            .await?;
    for asked in published.map_or_default(|p| p.0) {
        if input
            .questions
            .iter()
            .any(|now| now.id == asked.id && now.kind != asked.kind)
        {
            return Err(ApiError::conflict(
                "question-type-fixed",
                "A question that has gone out cannot change what kind of answer it takes. Add a new question instead.",
            )
            .into());
        }
    }
    Ok(())
}

async fn write_form(
    conn: &mut PgConnection,
    id: &str,
    input: &FormInput,
    unpublished: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update form set name = $2, description = $3, kind = $4, purpose = $5, anonymous = $6,
            allow_change = $7, consent_text = $8, retention_days = $9, closes_on = $10::date,
            questions = $11, all_classes = $12, unpublished_changes = $13,
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&input.name)
    .bind(&input.description)
    .bind(input.kind.as_str())
    .bind(&input.purpose)
    .bind(input.anonymous)
    .bind(input.allow_change)
    .bind(&input.consent_text)
    .bind(i32::try_from(input.retention_days).unwrap_or(i32::MAX))
    .bind(&input.closes_on)
    .bind(sqlx::types::Json(&input.questions))
    .bind(input.all_classes)
    .bind(unpublished)
    .execute(conn)
    .await?;
    Ok(())
}

/// What the form's author, reviewers and administrators may change; a draft or a form with
/// changes waiting is the working copy, which reaches no one until it is published.
async fn apply(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    patch: &FormPatch,
) -> Result<(), AppError> {
    let row = model::find_form(conn, &access.workspace_id, id, true).await?;
    let class_ids = model::ids(model::classes_of(conn, &[id.to_owned()]).await?.get(id));
    let reviewer_ids = model::ids(model::reviewers_of(conn, &[id.to_owned()]).await?.get(id));
    if !model::may_manage(access, row.created_by_id.as_deref(), &reviewer_ids) {
        return Err(ApiError::Forbidden(NOT_YOURS.to_owned()).into());
    }
    let before = model::input_of(&row, class_ids, reviewer_ids);
    let input = merge::merge(&before, patch)?;
    fit_to_keep(&input)?;
    check_people(conn, &access.workspace_id, &input).await?;
    refuse_breaking_change(conn, &row, &input).await?;
    let changed =
        row.version > 0 && merge::wording_differs(&before, &input, patch.questions.is_some());
    write_form(conn, id, &input, row.unpublished_changes || changed).await?;
    set_people(
        conn,
        id,
        &input,
        patch.names_classes || patch.all_classes.is_some(),
        patch.names_reviewers,
    )
    .await?;
    if input.retention_days != i64::from(row.retention_days) {
        // A shorter time takes effect on answers already given, not only on new ones.
        sqlx::query(
            "update form_response set expires_at = submitted_at + make_interval(days => $2),
                    updated_at = now() at time zone 'utc'
              where form_id = $1",
        )
        .bind(id)
        .bind(i32::try_from(input.retention_days).unwrap_or(i32::MAX))
        .execute(&mut *conn)
        .await?;
    }
    if row.status == "open" {
        sync_recipients(conn, &access.workspace_id, id, input.all_classes).await?;
    }
    Ok(())
}

/// Change a form. Changes to what it asks reach no one until it is published.
#[utoipa::path(
    put,
    path = "/v1/forms/{id}",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    request_body(content = Value, description = "Any part of a form"),
    responses(
        (status = 200, body = FormEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "What has gone out cannot change what it is", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn update(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<FormEnvelope>, AppError> {
    record_id(&id)?;
    let patch = input::form_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    apply(conn, &access, &id, &patch).await?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let detail = model::detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok(Json(FormEnvelope { form: detail }))
}
