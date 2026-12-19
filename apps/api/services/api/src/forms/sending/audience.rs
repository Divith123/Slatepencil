//! Sending a form to the people it is for.

use axum::{
    Json,
    extract::{Path, State},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::forms::{
    model::{self, effective_status},
    policy::FormsEdit,
};
use crate::{
    error::AppError, extract::access::Permitted, http::record_id, shared::workspace_now,
    state::AppState,
};
use api_contract::ApiError;

/// Sends the form to everyone it is for who has not been sent it: the students at the institution
/// now, in its groups unless it is for everyone. A recipient is never removed, so that who was
/// asked, and what they answered, stays true when a group is taken off the audience. Returns how
/// many were added.
///
/// # Errors
///
/// The database error.
pub(in crate::forms) async fn sync_recipients(
    conn: &mut PgConnection,
    workspace: &str,
    form: &str,
    all_classes: bool,
) -> Result<u64, sqlx::Error> {
    let added = sqlx::query(
        "insert into form_recipient (id, form_id, student_id, created_at)
         select gen_random_uuid()::text, $1, s.id, now() at time zone 'utc'
           from student s
          where s.workspace_id = $2 and s.status = 'active'
            and ($3 or s.class_id in (select class_id from form_class where form_id = $1))
            and not exists (select 1 from form_recipient r where r.form_id = $1 and r.student_id = s.id)
         on conflict do nothing",
    )
    .bind(form)
    .bind(workspace)
    .bind(all_classes)
    .execute(conn)
    .await?;
    Ok(added.rows_affected())
}

/// The people added.
#[derive(Debug, Serialize, ToSchema)]
pub struct Added {
    /// How many were sent the form.
    pub added: u64,
}

/// Send the form to people who joined its audience since it went out.
#[utoipa::path(
    post,
    path = "/v1/forms/{id}/recipients/sync",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, body = Added),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A draft or a closed form", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn sync(
    State(state): State<AppState>,
    access: Permitted<FormsEdit>,
    Path(id): Path<String>,
) -> Result<Json<Added>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::find_form(conn, &access.workspace_id, &id, true).await?;
    crate::forms::sending::lifecycle::must_manage(conn, &access, &id, row.created_by_id.as_deref())
        .await?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    if effective_status(&row.status, row.closes_on.as_deref(), &today) != "open" {
        return Err(ApiError::conflict(
            if row.status == "draft" {
                "not-published"
            } else {
                "closed"
            },
            if row.status == "draft" {
                "Publish it first."
            } else {
                "It is closed. Open it again to send it to anyone new."
            },
        )
        .into());
    }
    let added = sync_recipients(conn, &access.workspace_id, &id, row.all_classes).await?;
    tx.commit().await?;
    Ok(Json(Added { added }))
}
