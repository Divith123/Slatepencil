//! Saving the wizard's answers: the first institution an account sets up, a change to the one it
//! founded, or one more.

use api_contract::ApiError;
use authz::roles::OWNER_ROLE;
use domain_institution::workspace::{WORKSPACE_MAX_BYTES, validate};
use serde_json::Value;
use sqlx::{PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use super::{
    input,
    read::staff_json,
    values::{Column, Values, values},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::SessionUser,
    state::AppState,
    storage::{Failure, Objects},
};

fn taken() -> AppError {
    ApiError::conflict("address-taken", "That workspace address is already taken.").into()
}

/// Appends `column = value` pairs, or the matching halves of an insert.
fn push_value(builder: &mut QueryBuilder<Postgres>, value: &Column) {
    match value {
        Column::Text(text) => builder.push_bind(text.clone()),
        Column::Flag(flag) => builder.push_bind(*flag),
        Column::MaybeFlag(flag) => builder.push_bind(*flag),
        Column::Json(json) => builder.push_bind(sqlx::types::Json(json.clone())),
    };
}

/// `update workspace set user_id = …, <column> = …, updated_at = … where id = … returning id`.
fn update_query(builder: &mut QueryBuilder<Postgres>, user_id: &str, id: &str, wanted: &Values) {
    builder
        .push("update workspace set user_id = ")
        .push_bind(user_id.to_owned());
    for (name, value) in &wanted.columns {
        builder.push(", ").push(*name).push(" = ");
        push_value(builder, value);
    }
    builder
        .push(", updated_at = now() at time zone 'utc' where id = ")
        .push_bind(id.to_owned())
        .push(" returning id");
}

/// `insert into workspace (id, user_id, …) values (…) returning id`.
fn insert_query(builder: &mut QueryBuilder<Postgres>, user_id: &str, wanted: &Values) {
    builder.push("insert into workspace (id, user_id, created_at, updated_at");
    for (name, _) in &wanted.columns {
        builder.push(", ").push(*name);
    }
    builder
        .push(") values (")
        .push_bind(Uuid::new_v4().to_string())
        .push(", ")
        .push_bind(user_id.to_owned())
        .push(", now() at time zone 'utc', now() at time zone 'utc'");
    for (_, value) in &wanted.columns {
        builder.push(", ");
        push_value(builder, value);
    }
    builder.push(") returning id");
}

/// Inserts the institution and makes its founder the owner, or updates `existing`.
async fn save(
    conn: &mut PgConnection,
    user_id: &str,
    existing: Option<&str>,
    wanted: &Values,
) -> Result<String, AppError> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new("");
    if let Some(id) = existing {
        update_query(&mut builder, user_id, id, wanted);
    } else {
        insert_query(&mut builder, user_id, wanted);
    }
    let saved: Option<String> = builder
        .build_query_scalar()
        .fetch_optional(&mut *conn)
        .await?;
    let saved = saved.ok_or_else(|| ApiError::not_found("That workspace was not found."))?;
    if existing.is_none() {
        sqlx::query(
            "insert into workspace_member (id, workspace_id, user_id, role, last_active_at, created_at, updated_at)
             values ($1, $2, $3, $4, now() at time zone 'utc', now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&saved)
        .bind(user_id)
        .bind(OWNER_ROLE)
        .execute(&mut *conn)
        .await?;
    }
    Ok(saved)
}

/// Saves the answers for `user`: `existing` is the institution they are working in and own, or
/// none when this is a new one. Whoever sets an institution up is its owner, and the next thing
/// they open is it: the institution and its owner row land together.
///
/// # Errors
///
/// 400 for answers that are not valid, 409 when the address is taken, 413 for an answer too large.
pub(super) async fn write(
    state: &AppState,
    objects: &Objects,
    user: &SessionUser,
    body: &Value,
    existing: Option<&str>,
) -> Result<Value, Failure> {
    let payload = input::workspace_body(body)?.into_value();
    let sections = payload.as_object().cloned().unwrap_or_default();
    if serde_json::to_string(&payload)
        .unwrap_or_default()
        .encode_utf16()
        .count()
        > WORKSPACE_MAX_BYTES
    {
        return Err(Failure::too_large("Workspace payload is too large."));
    }
    let problems = validate(&sections);
    if !problems.is_empty() {
        return Err(ApiError::invalid(problems.join(" ")).into());
    }
    let wanted = values(objects, &user.id, &sections).await?;
    let written = persist(state, user, existing, &wanted).await;
    if written.is_err() {
        objects.delete(&wanted.stored).await;
    }
    written.map_err(Failure::from)
}

async fn persist(
    state: &AppState,
    user: &SessionUser,
    existing: Option<&str>,
    wanted: &Values,
) -> Result<Value, AppError> {
    let mut tx = state.pool.begin().await?;
    if !wanted.subdomain.is_empty() {
        let clash: bool = sqlx::query_scalar(
            "select exists (select 1 from workspace where subdomain = $1 and ($2::text is null or id <> $2))",
        )
        .bind(&wanted.subdomain)
        .bind(existing)
        .fetch_one(&mut *tx)
        .await?;
        if clash {
            return Err(taken());
        }
    }
    let id = save(&mut tx, &user.id, existing, wanted)
        .await
        .map_err(|error| match error {
            AppError(ApiError::Conflict {
                code: "already-exists",
                ..
            }) => taken(),
            other => other,
        })?;
    let saved = staff_json(&mut tx, &id)
        .await?
        .ok_or_else(|| AppError(ApiError::not_found("That workspace was not found.")))?;
    tx.commit().await.map_err(|error| {
        if is_unique_violation(&error) {
            taken()
        } else {
            AppError::from(error)
        }
    })?;
    Ok(saved)
}

/// Sets up one more institution for an account and moves them into it.
///
/// # Errors
///
/// As [`write`].
pub async fn create(
    state: &AppState,
    user: &SessionUser,
    objects: &Objects,
    body: &Value,
) -> Result<Value, Failure> {
    write(state, objects, user, body, None).await
}
