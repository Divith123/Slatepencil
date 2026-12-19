//! Sending a form out, closing it, opening it again and removing it.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::is_js_space;
use domain_operations::forms::publish_problems;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::forms::{
    authoring::write::refuse,
    model::{self, FormEnvelope, FormRow, NOT_YOURS, effective_status},
    policy::FormsEdit,
    sending::audience::sync_recipients,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::record_id,
    shared::workspace_now,
    state::AppState,
};

/// Refuses anyone but the author, the reviewers and those who may delete forms.
pub(in crate::forms) async fn must_manage(
    conn: &mut PgConnection,
    access: &Access,
    form: &str,
    created_by: Option<&str>,
) -> Result<(), AppError> {
    let reviewers = model::ids(
        model::reviewers_of(conn, &[form.to_owned()])
            .await?
            .get(form),
    );
    if model::may_manage(access, created_by, &reviewers) {
        Ok(())
    } else {
        Err(ApiError::Forbidden(NOT_YOURS.to_owned()).into())
    }
}

/// The form, held for this transaction, when the caller may manage it.
async fn managed(conn: &mut PgConnection, access: &Access, id: &str) -> Result<FormRow, AppError> {
    let row = model::find_form(conn, &access.workspace_id, id, true).await?;
    must_manage(conn, access, id, row.created_by_id.as_deref()).await?;
    Ok(row)
}

fn trimmed(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// Freezes the working copy as the next version and opens the form to it.
async fn freeze(conn: &mut PgConnection, access: &Access, row: &FormRow) -> Result<(), AppError> {
    let number = row.version + 1;
    let previous: Option<String> = if row.version > 0 {
        sqlx::query_scalar(
            "select consent_text from form_version where form_id = $1 and number = $2",
        )
        .bind(&row.id)
        .bind(row.version)
        .fetch_optional(&mut *conn)
        .await?
    } else {
        None
    };
    let same_consent = previous
        .as_deref()
        .is_some_and(|p| trimmed(p) == trimmed(&row.consent_text));
    sqlx::query(
        "insert into form_version (id, form_id, number, name, description, purpose, consent_text,
            retention_days, questions, published_at, published_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now() at time zone 'utc', $10)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&row.id)
    .bind(number)
    .bind(&row.name)
    .bind(&row.description)
    .bind(&row.purpose)
    .bind(&row.consent_text)
    .bind(row.retention_days)
    .bind(sqlx::types::Json(&row.questions))
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "update form set status = 'open', version = $2, consent_version = $3,
            unpublished_changes = false,
            published_at = coalesce(published_at, now() at time zone 'utc'), closed_at = null,
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&row.id)
    .bind(number)
    .bind(if same_consent {
        row.consent_version
    } else {
        number
    })
    .execute(conn)
    .await?;
    Ok(())
}

/// Send a draft out, or send changes to a form already out as a new version. Everyone it is for is
/// added as a recipient. A version is frozen: later edits to the working copy do not reach anyone
/// until it is published again.
#[utoipa::path(
    post,
    path = "/v1/forms/{id}/publish",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = FormEnvelope),
        (status = 400, description = "It is not fit to send yet", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Nothing has changed, or it is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn publish(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    Path(id): Path<String>,
) -> Result<Json<FormEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = managed(conn, &access, &id).await?;
    if row.status == "open" && !row.unpublished_changes {
        return Err(ApiError::conflict(
            "unchanged",
            "Nothing has changed since it was last published.",
        )
        .into());
    }
    if row.status == "closed" && row.version > 0 && !row.unpublished_changes {
        return Err(
            ApiError::conflict("closed", "It is closed. Reopen it to take answers again.").into(),
        );
    }
    let class_ids = model::ids(
        model::classes_of(conn, std::slice::from_ref(&id))
            .await?
            .get(&id),
    );
    let reviewer_ids = model::ids(
        model::reviewers_of(conn, std::slice::from_ref(&id))
            .await?
            .get(&id),
    );
    refuse(&publish_problems(&model::input_of(
        &row,
        class_ids,
        reviewer_ids,
    )))?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    if row
        .closes_on
        .as_deref()
        .is_some_and(|day| day < today.as_str())
    {
        return Err(ApiError::invalid(
            "The last day it takes answers has passed. Choose a later day.",
        )
        .into());
    }
    freeze(conn, &access, &row).await?;
    sync_recipients(conn, &access.workspace_id, &id, row.all_classes).await?;
    let detail = model::detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok(Json(FormEnvelope { form: detail }))
}

/// Closes or opens a form, if the one asking may and the rule allows.
async fn transition(
    state: &AppState,
    access: &Access,
    id: &str,
    open: bool,
) -> Result<FormEnvelope, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = managed(conn, access, id).await?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    if open {
        if row.status == "draft" {
            return Err(ApiError::conflict("not-published", "Publish it first.").into());
        }
        if effective_status(&row.status, row.closes_on.as_deref(), &today) != "closed" {
            return Err(ApiError::conflict("already-open", "It is already open.").into());
        }
        if row
            .closes_on
            .as_deref()
            .is_some_and(|day| day < today.as_str())
        {
            return Err(ApiError::invalid(
                "The last day it takes answers has passed. Choose a later day first.",
            )
            .into());
        }
    } else if row.status != "open" {
        return Err(
            ApiError::conflict("not-open", "Only a form that is open can be closed.").into(),
        );
    }
    sqlx::query(
        "update form set status = $2,
            closed_at = case when $2 = 'closed' then now() at time zone 'utc' else null end,
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(if open { "open" } else { "closed" })
    .execute(&mut *conn)
    .await?;
    let detail = model::detail(conn, access, id, &today).await?;
    tx.commit().await?;
    Ok(FormEnvelope { form: detail })
}

/// Stop taking answers.
#[utoipa::path(
    post,
    path = "/v1/forms/{id}/close",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = FormEnvelope),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "It is not open", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn close(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    Path(id): Path<String>,
) -> Result<Json<FormEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(transition(&state, &access, &id, false).await?))
}

/// Take answers again.
#[utoipa::path(
    post,
    path = "/v1/forms/{id}/reopen",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = FormEnvelope),
        (status = 400, description = "The last day it takes answers has passed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A draft, or already open", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn reopen(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    Path(id): Path<String>,
) -> Result<Json<FormEnvelope>, AppError> {
    record_id(&id)?;
    Ok(Json(transition(&state, &access, &id, true).await?))
}

/// Remove a form. It must not hold answers, unless the one asking may delete forms, who is
/// destroying them knowingly.
#[utoipa::path(
    delete,
    path = "/v1/forms/{id}",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 204, description = "Removed with its recipients, versions and answers"),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Answers have been given to it", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn remove(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    managed(conn, &access, &id).await?;
    let answered: i64 = sqlx::query_scalar(
        "select count(*) from form_recipient where form_id = $1 and responded_at is not null",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    if answered > 0 && !authz::roles::can(&access.role, "forms.delete") {
        return Err(ApiError::conflict(
            "has-answers",
            "Answers have been given to it. Close it instead, or ask someone who may delete forms.",
        )
        .into());
    }
    sqlx::query("delete from form where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
