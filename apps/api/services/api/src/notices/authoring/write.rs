//! Writing notices: a new one, a change, and taking one away.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::notices::{
    authoring::fields::{Change, Fields, read_fields},
    input,
    model::{self, GONE, NoticeEnvelope, require_manage},
    policy::CommunicationEdit,
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{Done, JsonBody, record_id},
    state::AppState,
};

/// Replaces the classes a notice is for. Staff-only notices, and notices for all classes, have none.
async fn set_classes(
    conn: &mut PgConnection,
    notice: &str,
    audience: &str,
    class_ids: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from notice_class where notice_id = $1")
        .bind(notice)
        .execute(&mut *conn)
        .await?;
    if audience == "staff" || class_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "insert into notice_class (notice_id, class_id) select $1, c from unnest($2::text[]) as c",
    )
    .bind(notice)
    .bind(class_ids)
    .execute(conn)
    .await?;
    Ok(())
}

/// Write a notice, as a draft or published at once.
#[utoipa::path(
    post,
    path = "/v1/notices",
    tag = "notices",
    request_body(content = Value, description = "title; body?, audience? (staff, guardians or all), pinned?, requireAcknowledgement?, expiresOn?, classIds?, publish?"),
    responses(
        (status = 201, body = NoticeEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "One of the classes is not the institution's", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn create(
    State(state): State<AppState>,
    access: Permitted<CommunicationEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<NoticeEnvelope>), AppError> {
    let kept = input::notice_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let fields = read_fields(conn, &access.workspace_id, &kept, None).await?;
    let title = fields
        .title
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ApiError::invalid("Give the {notice} a title."))?;
    let publish = kept.flag("publish") == Some(true);
    let text = fields.body.unwrap_or_default();
    if publish && text.is_empty() {
        return Err(ApiError::invalid("Write the message before publishing it.").into());
    }
    let audience = fields.audience.as_deref().unwrap_or("all");
    let class_ids = match &fields.class_ids {
        Change::Set(ids) => ids.as_slice(),
        _ => &[],
    };
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into notice (id, workspace_id, title, body, audience, all_classes, pinned,
                require_acknowledgement, expires_on, published_at, created_by_id, created_by_name)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date,
                 case when $10 then now() at time zone 'utc' end, $11, $12)",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&title)
    .bind(&text)
    .bind(audience)
    .bind(audience == "staff" || class_ids.is_empty())
    .bind(fields.pinned.unwrap_or(false))
    .bind(fields.require_acknowledgement.unwrap_or(false))
    .bind(match &fields.expires_on {
        Change::Set(day) => Some(day.as_str()),
        _ => None,
    })
    .bind(publish)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    set_classes(conn, &id, audience, class_ids).await?;
    let notice = model::get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(NoticeEnvelope { notice })))
}

struct Edit<'a> {
    fields: &'a Fields,
    reworded: bool,
    all_classes: Option<bool>,
}

async fn apply(conn: &mut PgConnection, id: &str, edit: &Edit<'_>) -> Result<(), sqlx::Error> {
    let fields = edit.fields;
    let (set_end, end) = match &fields.expires_on {
        Change::Keep => (false, None),
        Change::Clear => (true, None),
        Change::Set(day) => (true, Some(day.as_str())),
    };
    sqlx::query(
        "update notice set title = coalesce($2, title), body = coalesce($3, body),
                audience = coalesce($4, audience), pinned = coalesce($5, pinned),
                require_acknowledgement = coalesce($6, require_acknowledgement),
                revision = revision + case when $7 then 1 else 0 end,
                expires_on = case when $8 then $9::date else expires_on end,
                all_classes = coalesce($10, all_classes), updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&fields.title)
    .bind(&fields.body)
    .bind(&fields.audience)
    .bind(fields.pinned)
    .bind(fields.require_acknowledgement)
    .bind(edit.reworded)
    .bind(set_end)
    .bind(end)
    .bind(edit.all_classes)
    .execute(conn)
    .await?;
    Ok(())
}

/// Change a notice. Its author, or whoever may delete notices, may; new words in a published notice
/// ask its readers to confirm again.
#[utoipa::path(
    patch,
    path = "/v1/notices/{id}",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    request_body(content = Value, description = "Any of title, body, audience, pinned, requireAcknowledgement, expiresOn, classIds"),
    responses(
        (status = 200, body = NoticeEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author or an administrator", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn update(
    State(state): State<AppState>,
    access: Permitted<CommunicationEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<NoticeEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::notice_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // Held so two edits cannot both count the same revision.
    sqlx::query("select 1 from notice where id = $1 and workspace_id = $2 for update")
        .bind(&id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found(GONE))?;
    let current = model::get(conn, &access, &id).await?;
    require_manage(&current)?;
    let fields = read_fields(conn, &access.workspace_id, &kept, Some(&current)).await?;
    if fields.title.as_deref() == Some("") {
        return Err(ApiError::invalid("The {notice} needs a title.").into());
    }
    let published = current.status != "draft";
    if published && fields.body.as_deref().unwrap_or(&current.body).is_empty() {
        return Err(ApiError::invalid("A published {notice} needs its message.").into());
    }
    // Words that people may already have read or confirmed are now different words.
    let reworded = published
        && (fields.title.as_ref().is_some_and(|t| *t != current.title)
            || fields.body.as_ref().is_some_and(|b| *b != current.body));
    let audience = fields.audience.as_deref().unwrap_or(&current.audience);
    let replaces_classes = !matches!(fields.class_ids, Change::Keep) || fields.audience.is_some();
    // `None` is "every class", which is not the same as a notice whose classes are all gone.
    let class_ids: Option<Vec<String>> = if audience == "staff" {
        None
    } else {
        match &fields.class_ids {
            Change::Set(ids) => Some(ids.clone()),
            Change::Clear => None,
            Change::Keep if current.all_classes => None,
            Change::Keep => Some(current.classes.iter().map(|c| c.id.clone()).collect()),
        }
    };
    let touched = reworded
        || replaces_classes
        || fields.title.is_some()
        || fields.body.is_some()
        || fields.audience.is_some()
        || fields.pinned.is_some()
        || fields.require_acknowledgement.is_some()
        || !matches!(fields.expires_on, Change::Keep);
    if touched {
        let edit = Edit {
            fields: &fields,
            reworded,
            all_classes: replaces_classes.then_some(class_ids.is_none()),
        };
        apply(conn, &id, &edit).await?;
    }
    if replaces_classes {
        set_classes(
            conn,
            &id,
            audience,
            class_ids.as_deref().unwrap_or_default(),
        )
        .await?;
    }
    let notice = model::get(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(NoticeEnvelope { notice }))
}

/// Delete a notice, with who has read it.
#[utoipa::path(
    delete,
    path = "/v1/notices/{id}",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 200, body = Done),
        (status = 403, description = "Not its author or an administrator", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn remove(
    State(state): State<AppState>,
    access: Permitted<CommunicationEdit>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = model::get(conn, &access, &id).await?;
    require_manage(&current)?;
    sqlx::query("delete from notice where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
