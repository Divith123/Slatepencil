//! Writing the plan: the draft is saved whole, published to become the plan in force, or thrown
//! away. Every change locks the syllabus first, so two people publishing at once cannot both win
//! and a draft is never saved over one that was just published.

use std::collections::HashSet;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_academic::curriculum::plan_problems;
use domain_core::text::is_js_space;
use persistence::tenant::TenantTx;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::curriculum::{
    input,
    model::{SyllabusEnvelope, find, may_plan},
    policy::CurriculumEdit,
    syllabus::read::detail,
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    state::AppState,
    timetable::staffing::teaching::teaching_of,
};

/// Checks the person may plan this syllabus in an open year, then locks it. Returns the number of
/// the version in force, if any.
async fn planned(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
) -> Result<Option<i32>, AppError> {
    let ws = &access.workspace_id;
    let read = find(conn, ws, id).await?;
    read.year().editable()?;
    let teaching = teaching_of(conn, ws, &read.class_id, &read.subject_id).await?;
    if !may_plan(access, &teaching) {
        return Err(ApiError::Forbidden(
            "The plan is written by those who teach it, by the timetable, or who oversee teaching."
                .to_owned(),
        )
        .into());
    }
    let row: Option<Option<i32>> = sqlx::query_scalar(
        "select published_version from syllabus where id = $1 and workspace_id = $2 for update",
    )
    .bind(id)
    .bind(ws)
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(crate::curriculum::model::syllabus_missing)
}

async fn touch(conn: &mut PgConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("update syllabus set updated_at = now() at time zone 'utc' where id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The draft's id; with none, a new one as the next version (its topics are about to be written).
async fn draft_of(conn: &mut PgConnection, access: &Access, id: &str) -> Result<String, AppError> {
    let versions: Vec<(String, i32, String)> =
        sqlx::query_as("select id, version, status from syllabus_version where syllabus_id = $1")
            .bind(id)
            .fetch_all(&mut *conn)
            .await?;
    if let Some((draft, _, _)) = versions.iter().find(|(_, _, status)| status == "draft") {
        return Ok(draft.clone());
    }
    let next = versions.iter().map(|(_, v, _)| *v).max().unwrap_or(0) + 1;
    let created = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into syllabus_version (id, workspace_id, syllabus_id, version, created_by_name) values ($1, $2, $3, $4, $5)",
    )
    .bind(&created)
    .bind(&access.workspace_id)
    .bind(id)
    .bind(next)
    .bind(&access.user.name)
    .execute(conn)
    .await?;
    Ok(created)
}

fn trimmed(text: &str) -> String {
    text.trim_matches(is_js_space).to_owned()
}

/// Replace the draft's topics with these, in order. With no draft, one is started as the next
/// version. A topic keeps its lineage only if the syllabus has had it before; anything else is new.
#[utoipa::path(
    put,
    path = "/v1/curriculum/{id}/draft",
    tag = "curriculum",
    params(("id" = String, Path, description = "The syllabus")),
    request_body(content = Value, description = "units [{title, topics [{lineage?, title, outcomes, plannedBy|null, lessons}]}]; note?"),
    responses(
        (status = 200, body = SyllabusEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn save_draft(
    State(state): State<AppState>,
    access: Permitted<CurriculumEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<SyllabusEnvelope>, AppError> {
    record_id(&id)?;
    let kept = input::draft(&body)?;
    let units = input::units(&kept);
    let problems = plan_problems(&units);
    if !problems.is_empty() {
        return Err(ApiError::invalid(problems.join(" ")).into());
    }
    let ws = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, ws).await?;
    let conn = tx.conn();
    planned(conn, &access, &id).await?;
    let draft = draft_of(conn, &access, &id).await?;
    let known: HashSet<String> = sqlx::query_scalar(
        "select distinct t.lineage from syllabus_topic t join syllabus_version v on v.id = t.version_id
          where v.syllabus_id = $1",
    )
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    sqlx::query("delete from syllabus_topic where version_id = $1")
        .bind(&draft)
        .execute(&mut *conn)
        .await?;
    let mut position = 0_i32;
    for unit in &units {
        for topic in &unit.topics {
            let lineage = topic
                .lineage
                .as_deref()
                .filter(|l| !l.is_empty() && known.contains(*l))
                .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned);
            sqlx::query(
                "insert into syllabus_topic (id, workspace_id, version_id, lineage, unit, position, title, outcomes,
                        planned_by, lessons)
                 values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(ws)
            .bind(&draft)
            .bind(&lineage)
            .bind(trimmed(&unit.title))
            .bind(position)
            .bind(trimmed(&topic.title))
            .bind(trimmed(&topic.outcomes))
            .bind(&topic.planned_by)
            .bind(i32::try_from(topic.lessons).unwrap_or(0))
            .execute(&mut *conn)
            .await?;
            position += 1;
        }
    }
    sqlx::query("update syllabus_version set note = $2, updated_at = now() at time zone 'utc' where id = $1")
        .bind(&draft)
        .bind(trimmed(kept.text("note").unwrap_or_default()))
        .execute(&mut *conn)
        .await?;
    touch(conn, &id).await?;
    let syllabus = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SyllabusEnvelope { syllabus }))
}

/// Make the draft the plan in force; the plan before it is kept, superseded.
#[utoipa::path(
    post,
    path = "/v1/curriculum/{id}/publish",
    tag = "curriculum",
    params(("id" = String, Path, description = "The syllabus")),
    responses(
        (status = 200, body = SyllabusEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is no draft, or the year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn publish(
    State(state): State<AppState>,
    access: Permitted<CurriculumEdit>,
    Path(id): Path<String>,
) -> Result<Json<SyllabusEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    planned(conn, &access, &id).await?;
    let draft: Option<(String, i32)> = sqlx::query_as(
        "select id, version from syllabus_version where syllabus_id = $1 and status = 'draft'",
    )
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?;
    let (draft_id, number) =
        draft.ok_or_else(|| ApiError::conflict("no-draft", "There is no draft to publish."))?;
    let has_topic: bool =
        sqlx::query_scalar("select exists (select 1 from syllabus_topic where version_id = $1)")
            .bind(&draft_id)
            .fetch_one(&mut *conn)
            .await?;
    if !has_topic {
        return Err(ApiError::invalid("Add at least one topic before publishing.").into());
    }
    sqlx::query(
        "update syllabus_version set status = 'superseded', updated_at = now() at time zone 'utc'
          where syllabus_id = $1 and status = 'published'",
    )
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "update syllabus_version set status = 'published', published_at = now() at time zone 'utc',
                published_by_name = $2, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&draft_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await?;
    sqlx::query("update syllabus set published_version = $2 where id = $1")
        .bind(&id)
        .bind(number)
        .execute(&mut *conn)
        .await?;
    touch(conn, &id).await?;
    let syllabus = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SyllabusEnvelope { syllabus }))
}

/// Throw the draft away; the plan in force stays as it is. The first draft is kept, emptied.
#[utoipa::path(
    delete,
    path = "/v1/curriculum/{id}/draft",
    tag = "curriculum",
    params(("id" = String, Path, description = "The syllabus")),
    responses(
        (status = 200, body = SyllabusEnvelope),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is no draft, or the year is closed", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::curriculum) async fn discard_draft(
    State(state): State<AppState>,
    access: Permitted<CurriculumEdit>,
    Path(id): Path<String>,
) -> Result<Json<SyllabusEnvelope>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let published = planned(conn, &access, &id).await?;
    let draft: Option<String> = sqlx::query_scalar(
        "select id from syllabus_version where syllabus_id = $1 and status = 'draft'",
    )
    .bind(&id)
    .fetch_optional(&mut *conn)
    .await?;
    let draft =
        draft.ok_or_else(|| ApiError::conflict("no-draft", "There is no draft to discard."))?;
    if published.is_none() {
        sqlx::query("delete from syllabus_topic where version_id = $1")
            .bind(&draft)
            .execute(&mut *conn)
            .await?;
        sqlx::query("update syllabus_version set note = '', updated_at = now() at time zone 'utc' where id = $1")
            .bind(&draft)
            .execute(&mut *conn)
            .await?;
    } else {
        sqlx::query("delete from syllabus_version where id = $1")
            .bind(&draft)
            .execute(&mut *conn)
            .await?;
    }
    touch(conn, &id).await?;
    let syllabus = detail(conn, &access, &id).await?;
    tx.commit().await?;
    Ok(Json(SyllabusEnvelope { syllabus }))
}
