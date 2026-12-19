//! Adding, changing and removing lines of the fee structure.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::fees::{
    FeesDelete, FeesEdit,
    request::fields::{read_amount, read_due_date, read_name},
    request::kit::Kept,
    structure::items::{FeeItem, FeeItemEnvelope, read_item},
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::{Done, JsonBody, record_id},
    state::AppState,
};

const CLASS_BATCH_MAX: usize = 50;

/// The lines a new fee made, one per class.
#[derive(Debug, Serialize, ToSchema)]
pub struct FeeItems {
    /// In the order the classes were named.
    pub items: Vec<FeeItem>,
}

fn already_exists(class_names: &[Option<String>]) -> AppError {
    let where_ = class_names
        .iter()
        .map(|name| {
            name.as_ref()
                .map_or_else(|| "every {person}".to_owned(), |n| escape_braces(n))
        })
        .collect::<Vec<_>>()
        .join(", ");
    ApiError::conflict(
        "fee-exists",
        if where_.is_empty() {
            "That fee already exists for that {group}.".to_owned()
        } else {
            format!("That fee already exists for: {where_}.")
        },
    )
    .into()
}

/// The classes a request names: each one of this institution's, or `[None]` for every student.
/// `list` is whether the body named `classIds`, in which case it may not be empty.
async fn read_class_ids(
    conn: &mut PgConnection,
    workspace_id: &str,
    wanted: Vec<String>,
    list: bool,
) -> Result<Vec<Option<String>>, AppError> {
    if list && wanted.is_empty() {
        return Err(ApiError::invalid("Choose at least one {group}.").into());
    }
    if wanted.is_empty() {
        return Ok(vec![None]);
    }
    if wanted.len() > CLASS_BATCH_MAX {
        return Err(ApiError::invalid("Choose {group.many} from the list.").into());
    }
    let found: i64 = sqlx::query_scalar(
        "select count(*) from school_class where workspace_id = $1 and id = any($2)",
    )
    .bind(workspace_id)
    .bind(&wanted)
    .fetch_one(conn)
    .await?;
    if usize::try_from(found).ok() != Some(wanted.len()) {
        return Err(ApiError::not_found("That {group} was not found.").into());
    }
    Ok(wanted.into_iter().map(Some).collect())
}

/// The classes a body names, each once, in the order it named them.
fn named_classes(kept: &Kept) -> (Vec<String>, bool) {
    let list = kept.get("classIds").and_then(Value::as_array);
    let raw: Vec<&str> = match list {
        Some(items) => items.iter().filter_map(Value::as_str).collect(),
        None => kept.text("classId").into_iter().collect(),
    };
    let mut wanted: Vec<String> = Vec::new();
    for id in raw.into_iter().filter(|id| !id.is_empty()) {
        if !wanted.iter().any(|seen| seen == id) {
            wanted.push(id.to_owned());
        }
    }
    (wanted, list.is_some())
}

/// Add a line to the fee structure, for one class, several, or everyone. All the lines are added or
/// none are.
#[utoipa::path(
    post,
    path = "/v1/fees/items",
    tag = "fees",
    request_body(content = Value, description = "name, amount (minor units), dueDate, classId? or classIds? (none: every student)"),
    responses(
        (status = 201, body = FeeItems),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "One of the classes is not here", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The fee exists for one of the classes", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn create(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<FeeItems>), AppError> {
    let kept = crate::fees::request::dto::fee_item_body(&body)?;
    let name = read_name(kept.get("name"), "fee")?;
    let amount = read_amount(kept.get("amount"))?;
    let due_date = read_due_date(kept.get("dueDate"))?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let (wanted, list) = named_classes(&kept);
    let classes = read_class_ids(conn, workspace, wanted, list).await?;
    let ids: Vec<Option<String>> = classes
        .iter()
        .map(|_| Some(Uuid::new_v4().to_string()))
        .collect();

    let in_classes: Vec<&str> = classes.iter().filter_map(|c| c.as_deref()).collect();
    let existing: Vec<Option<String>> = sqlx::query_scalar(
        "select c.name from fee_item i left join school_class c on c.id = i.class_id
          where i.workspace_id = $1 and lower(i.name) = lower($2)
            and (($3 and i.class_id is null) or (not $3 and i.class_id = any($4)))",
    )
    .bind(workspace)
    .bind(&name)
    .bind(classes.iter().any(Option::is_none))
    .bind(&in_classes)
    .fetch_all(&mut *conn)
    .await?;
    if !existing.is_empty() {
        return Err(already_exists(&existing));
    }
    for (id, class) in ids.iter().zip(&classes) {
        let written = sqlx::query(
            "insert into fee_item (id, workspace_id, class_id, name, amount, due_date, created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6::date, now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(id)
        .bind(workspace)
        .bind(class)
        .bind(&name)
        .bind(amount)
        .bind(&due_date)
        .execute(&mut *conn)
        .await;
        if let Err(error) = written {
            return Err(if is_unique_violation(&error) {
                already_exists(&[])
            } else {
                error.into()
            });
        }
    }
    let mut items = Vec::with_capacity(ids.len());
    for id in ids.iter().flatten() {
        items.push(read_item(conn, workspace, id).await?);
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(FeeItems { items })))
}

/// Change a line of the fee structure. Charges already raised from it keep what they were raised at.
#[utoipa::path(
    patch,
    path = "/v1/fees/items/{id}",
    tag = "fees",
    params(("id" = String, Path, description = "The line")),
    request_body(content = Value, description = "name?, amount?, dueDate?, classId? (null: every student)"),
    responses(
        (status = 200, body = FeeItemEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The fee exists for that class", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn update(
    State(state): State<AppState>,
    access: Permitted<FeesEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<FeeItemEnvelope>, AppError> {
    record_id(&id)?;
    let kept = crate::fees::request::dto::fee_item_changes(&body)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    read_item(conn, workspace, &id).await?;
    let sent = |name: &str| kept.get(name).is_some();
    let name = sent("name")
        .then(|| read_name(kept.get("name"), "fee"))
        .transpose()?;
    let amount = sent("amount")
        .then(|| read_amount(kept.get("amount")))
        .transpose()?;
    let due_date = sent("dueDate")
        .then(|| read_due_date(kept.get("dueDate")))
        .transpose()?;
    let class = if sent("classId") {
        let wanted: Vec<String> = kept
            .text("classId")
            .map(str::to_owned)
            .into_iter()
            .collect();
        Some(
            read_class_ids(conn, workspace, wanted, false)
                .await?
                .into_iter()
                .next()
                .flatten(),
        )
    } else {
        None
    };
    if name.is_some() || amount.is_some() || due_date.is_some() || class.is_some() {
        let written = sqlx::query(
            "update fee_item set name = coalesce($2, name), amount = coalesce($3, amount),
                    due_date = coalesce($4::date, due_date),
                    class_id = case when $5 then $6 else class_id end,
                    updated_at = now() at time zone 'utc'
              where id = $1",
        )
        .bind(&id)
        .bind(&name)
        .bind(amount)
        .bind(&due_date)
        .bind(class.is_some())
        .bind(class.flatten())
        .execute(&mut *conn)
        .await;
        if let Err(error) = written {
            return Err(if is_unique_violation(&error) {
                already_exists(&[])
            } else {
                error.into()
            });
        }
    }
    let item = read_item(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok(Json(FeeItemEnvelope { item }))
}

/// Remove a line; charges already raised stay, because they are what was billed.
#[utoipa::path(
    delete,
    path = "/v1/fees/items/{id}",
    tag = "fees",
    params(("id" = String, Path, description = "The line")),
    responses(
        (status = 200, body = Done),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::fees) async fn remove(
    State(state): State<AppState>,
    access: Permitted<FeesDelete>,
    Path(id): Path<String>,
) -> Result<Json<Done>, AppError> {
    record_id(&id)?;
    let workspace = access.workspace_id.as_str();
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    read_item(conn, workspace, &id).await?;
    sqlx::query("delete from fee_item where id = $1 and workspace_id = $2")
        .bind(&id)
        .bind(workspace)
        .execute(&mut *conn)
        .await?;
    tx.commit().await?;
    Ok(Json(Done::ok()))
}
