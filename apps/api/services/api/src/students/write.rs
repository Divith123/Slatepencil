//! Adding, changing and removing students.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_core::text::escape_braces;
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    input::{self, StudentInput},
    list::StudentEnvelope,
    model,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::JsonBody,
    shared::activity::{self, Entry},
    shared::policies::{StudentsDelete, StudentsEdit},
    state::AppState,
};

/// How many students were removed.
#[derive(Debug, Serialize, ToSchema)]
pub struct Removed {
    /// The number deleted.
    pub removed: usize,
}

/// The year, for the date readers' upper bound.
pub(super) async fn this_year(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
        .fetch_one(conn)
        .await
}

/// The class and section a request names, checked to belong here: the class to this institution,
/// the section to that class. Changing the class clears a section that no longer belongs to it.
pub(super) async fn placement(
    conn: &mut PgConnection,
    workspace_id: &str,
    input: &StudentInput,
    current: Option<(Option<String>, Option<String>)>,
) -> Result<Option<(Option<String>, Option<String>)>, AppError> {
    if input.class_id.is_none() && input.section_id.is_none() {
        return Ok(None);
    }
    let class_id = match &input.class_id {
        Some(given) => given.clone(),
        None => current.and_then(|c| c.0),
    };
    let section_id = input.section_id.clone().unwrap_or(None);
    if let Some(class) = &class_id {
        let found: Option<String> =
            sqlx::query_scalar("select id from school_class where id = $1 and workspace_id = $2")
                .bind(class)
                .bind(workspace_id)
                .fetch_optional(&mut *conn)
                .await?;
        if found.is_none() {
            return Err(ApiError::invalid("Choose {a group} from this {institution}.").into());
        }
    }
    if let Some(section) = &section_id {
        let Some(class) = &class_id else {
            return Err(ApiError::invalid("{A section} needs {a group}.").into());
        };
        let found: Option<String> =
            sqlx::query_scalar("select id from class_section where id = $1 and class_id = $2")
                .bind(section)
                .bind(class)
                .fetch_optional(&mut *conn)
                .await?;
        if found.is_none() {
            return Err(ApiError::invalid("That {section} is not in this {group}.").into());
        }
    }
    Ok(Some((class_id, section_id)))
}

pub(super) fn conflict(error: sqlx::Error, number: Option<&str>) -> AppError {
    if is_unique_violation(&error) {
        return ApiError::conflict(
            "number-taken",
            format!(
                "{{IdNumber}} {} is already in use.",
                escape_braces(number.unwrap_or(""))
            ),
        )
        .into();
    }
    error.into()
}

/// Add one student.
#[utoipa::path(
    post,
    path = "/v1/students",
    tag = "students",
    request_body(content = Value, description = "firstName; lastName?, admissionNumber?, gender?, dateOfBirth?, admissionDate?, address?, classId?, sectionId?"),
    responses(
        (status = 201, body = StudentEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The admission number is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn create(
    State(state): State<AppState>,
    access: Permitted<StudentsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<StudentEnvelope>), AppError> {
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let input = input::student(&body, true, this_year(conn).await?)?;
    let place = placement(conn, &access.workspace_id, &input, None)
        .await?
        .unwrap_or((None, None));
    let id = Uuid::new_v4().to_string();
    let number = input.admission_number.clone().unwrap_or(None);
    let inserted = sqlx::query(
        "insert into student (id, workspace_id, first_name, last_name, admission_number, gender, date_of_birth, admission_date, address, class_id, section_id, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7::date, $8::date, $9, $10, $11, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(input.first_name.clone().unwrap_or_default())
    .bind(input.last_name.clone().unwrap_or_default())
    .bind(&number)
    .bind(input.gender.unwrap_or(None))
    .bind(input.date_of_birth.clone().unwrap_or(None))
    .bind(input.admission_date.clone().unwrap_or(None))
    .bind(input.address.clone().unwrap_or_default())
    .bind(&place.0)
    .bind(&place.1)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(conflict(error, number.as_deref()));
    }
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "student",
            target_id: &id,
            kind: "student.created",
            summary: "added the {person}".to_owned(),
            details: json!({}),
        },
    )
    .await?;
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: &access.workspace_id,
            topic: "student.created",
            aggregate_type: "student",
            aggregate_id: &id,
            payload: &json!({"sourcedId": id}),
        },
    )
    .await?;
    let student = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(StudentEnvelope { student })))
}

/// Delete several students at once.
#[utoipa::path(
    post,
    path = "/v1/students/delete",
    tag = "students",
    request_body(content = Value, description = "ids: the students to remove"),
    responses(
        (status = 200, body = Removed),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A student has fee payments on record", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove_many(
    State(state): State<AppState>,
    access: Permitted<StudentsDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<Removed>, AppError> {
    let ids = input::student_ids(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // Money received is a financial record, so a student who paid is kept until it is voided.
    let paid: i64 = sqlx::query_scalar(
        "select count(distinct student_id) from fee_payment where workspace_id = $1 and student_id = any($2) and voided_at is null",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_one(&mut *conn)
    .await?;
    if paid > 0 {
        let message = if paid == 1 {
            "This {person} has fee payments on record, so they cannot be deleted. Void the payments first.".to_owned()
        } else {
            format!(
                "{paid} of these {{person.many}} have fee payments on record, so they cannot be deleted. Void the payments first."
            )
        };
        return Err(ApiError::conflict("has-payments", message).into());
    }
    let leaving = crate::ledger::charges_of_students(conn, &access, &ids).await?;
    let removed: Vec<String> = sqlx::query_scalar(
        "delete from student where workspace_id = $1 and id = any($2) returning id",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    forget_records(conn, &access.workspace_id, "student", &removed).await?;
    for id in &removed {
        outbox::enqueue(
            conn,
            &NewEvent {
                workspace_id: &access.workspace_id,
                topic: "student.deleted",
                aggregate_type: "student",
                aggregate_id: id,
                payload: &json!({"sourcedId": id}),
            },
        )
        .await?;
    }
    crate::ledger::charges_removed(conn, &access, &leaving.charges, &leaving.awards).await?;
    tx.commit().await?;
    Ok(Json(Removed {
        removed: removed.len(),
    }))
}

/// Removes everything attached to records that no longer exist, and announces the stored files
/// that are left without an owner so a worker can delete them from the bucket.
///
/// # Errors
///
/// The database error.
pub async fn forget_records(
    conn: &mut PgConnection,
    workspace_id: &str,
    kind: &str,
    ids: &[String],
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    let keys: Vec<String> = sqlx::query_scalar(
        "delete from record_file where workspace_id = $1 and target_type = $2 and target_id = any($3) returning storage_key",
    )
    .bind(workspace_id)
    .bind(kind)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    for table in [
        "record_note",
        "record_task",
        "record_meeting",
        "record_activity",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!("delete from {table} where workspace_id = $1 and target_type = $2 and target_id = any($3)")))
            .bind(workspace_id)
            .bind(kind)
            .bind(ids)
            .execute(&mut *conn)
            .await?;
    }
    if !keys.is_empty() {
        outbox::enqueue(
            conn,
            &NewEvent {
                workspace_id,
                topic: "storage.objects.delete",
                aggregate_type: kind,
                aggregate_id: ids.first().map_or("", String::as_str),
                payload: &json!({"keys": keys}),
            },
        )
        .await?;
    }
    Ok(())
}
