//! The institution's certificate templates: its wording for each kind of certificate, kept as
//! versions. A change of wording adds a version and the certificates already issued keep the one
//! they were issued with; a template is archived rather than deleted, so every issued certificate
//! keeps it.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use sqlx::FromRow;
use uuid::Uuid;

use crate::certificates::{
    input,
    policy::{SettingsWorkspace, TemplatesView},
    wording::template_model::{
        GONE, HEAD, Head, TemplateEnvelope, TemplateList, TemplateVersion, add_version,
        get_template, name_of, present, refuse_duplicate, version_columns, wording_of,
    },
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Params, record_id},
    state::AppState,
};

/// Templates in use, or with `archived=1` every template.
#[utoipa::path(
    get,
    path = "/v1/certificate-templates",
    tag = "certificates",
    params(("archived" = Option<String>, Query, description = "1 to include archived templates")),
    responses(
        (status = 200, body = TemplateList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn list(
    State(state): State<AppState>,
    access: Permitted<TemplatesView>,
    params: Params,
) -> Result<Json<TemplateList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let heads: Vec<Head> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {HEAD} from certificate_template t
          where t.workspace_id = $1 and ($2 or t.archived_at is null)
          order by t.kind, t.name"
    )))
    .bind(&access.workspace_id)
    .bind(params.get("archived") == Some("1"))
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<&str> = heads.iter().map(|h| h.id.as_str()).collect();
    let versions: Vec<(String, TemplateVersion)> = {
        #[derive(FromRow)]
        struct Current {
            template_id: String,
            #[sqlx(flatten)]
            version: TemplateVersion,
        }
        let rows: Vec<Current> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select {}, v.template_id from certificate_template_version v
               join certificate_template t on t.id = v.template_id and t.current_version = v.version
              where v.template_id = any($1) and t.workspace_id = $2",
            version_columns()
        )))
        .bind(&ids)
        .bind(&access.workspace_id)
        .fetch_all(&mut *conn)
        .await?;
        rows.into_iter()
            .map(|r| (r.template_id, r.version))
            .collect()
    };
    let templates = heads
        .into_iter()
        .filter_map(|head| {
            let current = versions.iter().find(|(id, _)| *id == head.id)?.1.clone();
            Some(present(head, current))
        })
        .collect();
    Ok(Json(TemplateList { templates }))
}

/// One template with every version of its wording.
#[utoipa::path(
    get,
    path = "/v1/certificate-templates/{id}",
    tag = "certificates",
    params(("id" = String, Path, description = "The template")),
    responses(
        (status = 200, body = TemplateEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn get(
    State(state): State<AppState>,
    access: Permitted<TemplatesView>,
    Path(id): Path<String>,
) -> Result<Json<TemplateEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let template = get_template(tx.conn(), &access.workspace_id, &id).await?;
    Ok(Json(TemplateEnvelope { template }))
}

/// Add a template with the first version of its wording.
#[utoipa::path(
    post,
    path = "/v1/certificate-templates",
    tag = "certificates",
    request_body(content = Value, description = "kind, name, prefix, title, body; signatoryName?, signatoryTitle?"),
    responses(
        (status = 201, body = TemplateEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another template has that name", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn create(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TemplateEnvelope>), AppError> {
    let kept = input::template_body(&body)?;
    let wording = wording_of(&kept)?;
    let name = name_of(&kept)?;
    let id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query(
        "insert into certificate_template (id, workspace_id, kind, name, prefix) values ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(kept.text("kind").unwrap_or_default())
    .bind(&name)
    .bind(kept.text("prefix").unwrap_or_default())
    .execute(&mut *conn)
    .await
    .map_err(refuse_duplicate)?;
    add_version(
        conn,
        &access.workspace_id,
        &id,
        1,
        &wording,
        &access.user.name,
    )
    .await?;
    let template = get_template(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(TemplateEnvelope { template })))
}

/// Rename a template or change its prefix; new wording becomes the next version.
#[utoipa::path(
    patch,
    path = "/v1/certificate-templates/{id}",
    tag = "certificates",
    params(("id" = String, Path, description = "The template")),
    request_body(content = Value, description = "name, prefix, title, body; signatoryName?, signatoryTitle?"),
    responses(
        (status = 200, body = TemplateEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Another template has that name", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn update(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TemplateEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::template_changes(&body)?;
    let wording = wording_of(&kept)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current_number: i32 = sqlx::query_scalar(
        "select current_version from certificate_template where id = $1 and workspace_id = $2 for update",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiError::not_found(GONE))?;
    let name = name_of(&kept)?;
    let current: Option<(String, String, String, String)> = sqlx::query_as(
        "select title, body, signatory_name, signatory_title from certificate_template_version
          where template_id = $1 and version = $2",
    )
    .bind(&id)
    .bind(current_number)
    .fetch_optional(&mut *conn)
    .await?;
    let same = current.is_some_and(|(title, text, who, role)| {
        title == wording.title
            && text == wording.body
            && who == wording.signatory_name
            && role == wording.signatory_title
    });
    let next = if same {
        current_number
    } else {
        current_number + 1
    };
    if !same {
        add_version(
            conn,
            &access.workspace_id,
            &id,
            next,
            &wording,
            &access.user.name,
        )
        .await?;
    }
    sqlx::query(
        "update certificate_template set name = $2, prefix = $3, current_version = $4,
                updated_at = now() at time zone 'utc' where id = $1",
    )
    .bind(&id)
    .bind(&name)
    .bind(kept.text("prefix").unwrap_or_default())
    .bind(next)
    .execute(&mut *conn)
    .await
    .map_err(refuse_duplicate)?;
    let template = get_template(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(TemplateEnvelope { template }))
}

/// Archive a template, taking it out of the list new certificates are prepared from, or bring it
/// back into use.
#[utoipa::path(
    post,
    path = "/v1/certificate-templates/{id}/archive",
    tag = "certificates",
    params(("id" = String, Path, description = "The template")),
    request_body(content = Value, description = "archived: true to archive, false to bring it back"),
    responses(
        (status = 200, body = TemplateEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::certificates) async fn archive(
    State(state): State<AppState>,
    access: Permitted<SettingsWorkspace>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TemplateEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::archive_body(&body)?;
    let archived = kept.flag("archived") == Some(true);
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let updated = sqlx::query(
        "update certificate_template
            set archived_at = case when $3 then now() at time zone 'utc' end, updated_at = now() at time zone 'utc'
          where id = $1 and workspace_id = $2",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(archived)
    .execute(&mut *conn)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::not_found(GONE).into());
    }
    let template = get_template(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(TemplateEnvelope { template }))
}
