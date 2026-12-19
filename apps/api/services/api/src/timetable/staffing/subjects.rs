//! The subjects taught: listed, added, renamed and removed.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::{
    names::{ParsedNames, parse_names, split_names},
    text::{clean_text, escape_braces},
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::timetable::{
    input,
    model::{self, TimetableSubject},
    policy::{TimetableDelete, TimetableEdit, TimetableView},
    week::periods::TimetableRemoved,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Field, JsonBody, pipe::Kept, record_id},
    state::AppState,
};

const NAME_MAX: usize = 60;
const CODE_MAX: usize = 12;
const BATCH_MAX: usize = 50;

/// The subjects taught.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableSubjectList {
    /// The subjects, by name.
    pub subjects: Vec<TimetableSubject>,
}

/// One subject.
#[derive(Debug, Serialize, ToSchema)]
pub struct TimetableSubjectEnvelope {
    /// The subject.
    pub subject: TimetableSubject,
}

/// The names a body lists: `names` (a text split on commas, semicolons and lines, or a list) or,
/// when that is absent or `null`, `name`.
fn parsed(kept: &Kept) -> ParsedNames {
    let source = match (kept.field("names"), kept.field("name")) {
        (Field::Set(value), _) | (_, Field::Set(value)) => Some(value),
        _ => None,
    };
    let items: Vec<&str> = match source {
        Some(Value::String(text)) => split_names(text),
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    parse_names(&items, NAME_MAX)
}

fn name_taken(error: sqlx::Error, sentence: &'static str) -> AppError {
    if is_unique_violation(&error) {
        ApiError::conflict("subject-name-taken", sentence).into()
    } else {
        error.into()
    }
}

/// The subjects taught, by name, each with how many lessons teach it.
#[utoipa::path(
    get,
    path = "/v1/timetable/subjects",
    tag = "timetable",
    responses(
        (status = 200, body = TimetableSubjectList),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn list(
    State(state): State<AppState>,
    access: Permitted<TimetableView>,
) -> Result<Json<TimetableSubjectList>, AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let subjects = model::subjects(tx.conn(), &access.workspace_id).await?;
    Ok(Json(TimetableSubjectList { subjects }))
}

/// Add one subject, or several at once when `names` lists them (separated by commas or lines).
#[utoipa::path(
    post,
    path = "/v1/timetable/subjects",
    tag = "timetable",
    request_body(content = Value, description = "names (text or list) or name; code? for a single subject"),
    responses(
        (status = 201, body = TimetableSubjectList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A subject with that name exists", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn create(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<TimetableSubjectList>), AppError> {
    let kept = input::subject_body(&body)?;
    let ParsedNames { names, too_long } = parsed(&kept);
    if !too_long.is_empty() {
        return Err(ApiError::invalid("Keep {subject} names under 60 characters.").into());
    }
    if names.is_empty() {
        return Err(ApiError::invalid("Give the {subject} a name.").into());
    }
    if names.len() > BATCH_MAX {
        return Err(ApiError::invalid("Add at most 50 {subject.many} at a time.").into());
    }
    let code = match (names.len(), kept.field("code")) {
        (1, Field::Set(code)) => clean_text(code.as_str().unwrap_or_default(), CODE_MAX),
        _ => String::new(),
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("subjects:{}", access.workspace_id))
        .execute(&mut *conn)
        .await?;
    let existing = model::subjects(conn, &access.workspace_id).await?;
    let taken: Vec<String> = names
        .iter()
        .filter(|name| {
            existing
                .iter()
                .any(|item| item.name.to_lowercase() == name.to_lowercase())
        })
        .map(|name| escape_braces(name))
        .collect();
    if !taken.is_empty() {
        return Err(ApiError::conflict(
            "subject-name-taken",
            format!("Already added: {}.", taken.join(", ")),
        )
        .into());
    }
    let mut ids = Vec::with_capacity(names.len());
    for name in &names {
        let id = Uuid::new_v4().to_string();
        sqlx::query("insert into subject (id, workspace_id, name, code) values ($1, $2, $3, $4)")
            .bind(&id)
            .bind(&access.workspace_id)
            .bind(name)
            .bind(&code)
            .execute(&mut *conn)
            .await
            .map_err(|e| name_taken(e, "One of those {subject.many} already exists."))?;
        ids.push(id);
    }
    let subjects = model::subjects(conn, &access.workspace_id)
        .await?
        .into_iter()
        .filter(|item| ids.contains(&item.id))
        .collect();
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(TimetableSubjectList { subjects })))
}

/// Rename a subject or change its short code.
#[utoipa::path(
    patch,
    path = "/v1/timetable/subjects/{id}",
    tag = "timetable",
    params(("id" = String, Path, description = "The subject")),
    request_body(content = Value, description = "name?, code?"),
    responses(
        (status = 200, body = TimetableSubjectEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A subject with that name exists", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn update(
    State(state): State<AppState>,
    access: Permitted<TimetableEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<TimetableSubjectEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::subject_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::subject(conn, &access.workspace_id, &id).await?;
    let text = |field: Field<'_>| match field {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(value.as_str().unwrap_or_default().to_owned()),
    };
    let name = text(kept.field("name")).map(|typed| clean_text(&typed, NAME_MAX));
    if name.as_deref() == Some("") {
        return Err(ApiError::invalid("Give the {subject} a name.").into());
    }
    let code = text(kept.field("code")).map(|typed| clean_text(&typed, CODE_MAX));
    if name.is_some() || code.is_some() {
        sqlx::query(
            "update subject set name = coalesce($2, name), code = coalesce($3, code),
                    updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&id)
        .bind(&name)
        .bind(&code)
        .execute(&mut *conn)
        .await
        .map_err(|e| name_taken(e, "There is already {a subject} with that name."))?;
    }
    let subject = model::subject(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(TimetableSubjectEnvelope { subject }))
}

/// Remove a subject and the lessons that teach it. Refused once papers have been drawn from its
/// question bank.
#[utoipa::path(
    delete,
    path = "/v1/timetable/subjects/{id}",
    tag = "timetable",
    params(("id" = String, Path, description = "The subject")),
    responses(
        (status = 200, body = TimetableRemoved),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Papers were drawn from its question bank", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::timetable) async fn remove(
    State(state): State<AppState>,
    access: Permitted<TimetableDelete>,
    Path(id): Path<String>,
) -> Result<Json<TimetableRemoved>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let current = model::subject(conn, &access.workspace_id, &id).await?;
    let drawn: i64 = sqlx::query_scalar(
        "select count(*) from paper_draw d join paper_blueprint b on b.id = d.blueprint_id where b.subject_id = $1",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    if drawn > 0 {
        return Err(ApiError::conflict(
            "subject-in-papers",
            "Papers have been drawn from this {subject}'s question bank, and those are kept, so it cannot be removed.",
        )
        .into());
    }
    sqlx::query("delete from subject where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(&access.workspace_id)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(TimetableRemoved {
        removed_lessons: current.lessons,
    }))
}
