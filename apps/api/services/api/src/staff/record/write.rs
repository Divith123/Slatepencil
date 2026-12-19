//! Adding and changing staff, with the timeline entry that says what happened.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain_campus::staff::{StaffView as Timeline, describe_changes, staff_changes};
use domain_core::text::escape_braces;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::staff::{
    input::{self, Values},
    joining::invites::{invite_in, read_invite},
    model::{StaffEnvelope, StaffMember, StaffRecord, find_row, get},
    policy::StaffEdit,
    record::offboard::{Ending, end_access},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    state::AppState,
};

/// What adding a staff member did.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StaffCreated {
    /// The new member.
    pub staff: StaffMember,
    /// Whether an invitation went out with it.
    pub invited: bool,
    /// Why the invitation did not go out, when one was asked for and could not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_error: Option<String>,
}

async fn this_year(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
        .fetch_one(conn)
        .await
}

/// A unique index the write ran into, in words a person can act on.
fn conflict(error: sqlx::Error, email: Option<&str>, employee_id: Option<&str>) -> AppError {
    let Some(db) = error
        .as_database_error()
        .filter(|e| e.code().as_deref() == Some("23505"))
    else {
        return error.into();
    };
    if db.constraint().unwrap_or_default().contains("email") {
        ApiError::conflict(
            "email-taken",
            format!(
                "The email address {} is already used by another staff member.",
                escape_braces(email.unwrap_or_default())
            ),
        )
        .into()
    } else {
        ApiError::conflict(
            "employee-id-taken",
            format!(
                "Employee ID {} is already in use.",
                escape_braces(employee_id.unwrap_or_default())
            ),
        )
        .into()
    }
}

fn view(record: &StaffRecord) -> Timeline {
    Timeline {
        first_name: record.first_name.clone(),
        last_name: record.last_name.clone(),
        employee_id: record.employee_id.clone(),
        category: record.category.clone(),
        designation: record.designation.clone(),
        department: record.department.clone(),
        status: record.status.clone(),
        gender: record.gender.clone(),
        date_of_birth: record.date_of_birth.clone(),
        joined_on: record.joined_on.clone(),
        phone: record.phone.clone(),
        email: record.email.clone(),
        address: record.address.clone(),
        qualification: record.qualification.clone(),
    }
}

/// Writes a new staff record from the fields a request carried.
async fn insert_member(
    conn: &mut PgConnection,
    workspace: &str,
    id: &str,
    first_name: &str,
    values: &Values,
) -> Result<(), AppError> {
    let employee_id = values.employee_id.clone().unwrap_or(None);
    let inserted = sqlx::query(
        "insert into staff_member (id, workspace_id, first_name, last_name, employee_id, category, designation,
                department, gender, date_of_birth, joined_on, phone, email, address, qualification, status,
                created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::date, $11::date, $12, $13, $14, $15, $16,
                 now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(id)
    .bind(workspace)
    .bind(first_name)
    .bind(values.last_name.clone().unwrap_or_default())
    .bind(&employee_id)
    .bind(values.category.unwrap_or("teaching"))
    .bind(values.designation.clone().unwrap_or_default())
    .bind(values.department.clone().unwrap_or_default())
    .bind(values.gender.unwrap_or(None))
    .bind(values.date_of_birth.clone().unwrap_or(None))
    .bind(values.joined_on.clone().unwrap_or(None))
    .bind(values.phone.clone().unwrap_or_default())
    .bind(values.email.clone().unwrap_or_default())
    .bind(values.address.clone().unwrap_or_default())
    .bind(values.qualification.clone().unwrap_or_default())
    .bind(values.status.unwrap_or("active"))
    .execute(&mut *conn)
    .await;
    inserted
        .map(drop)
        .map_err(|error| conflict(error, values.email.as_deref(), employee_id.as_deref()))
}

/// Add one staff member, optionally inviting them to sign in. The person is kept even when the
/// invitation cannot be issued, and the reply says so.
#[utoipa::path(
    post,
    path = "/v1/staff",
    tag = "staff",
    request_body(content = Value, description = "firstName; lastName?, employeeId?, category?, designation?, department?, gender?, dateOfBirth?, joinedOn?, phone?, email?, address?, qualification?, status?, invite?: { role }"),
    responses(
        (status = 201, body = StaffCreated),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The caller's role may not invite people", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The employee ID or the email is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::staff) async fn create(
    State(state): State<AppState>,
    access: Permitted<StaffEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<StaffCreated>), AppError> {
    let body = input::staff_body(&body, true)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    let values = input::read_values(body.checked(), true, this_year(conn).await?)?;
    let first_name = values.first_name.clone().unwrap_or_default();
    if first_name.is_empty() {
        return Err(ApiError::invalid("Enter the staff member's name.").into());
    }
    let invite_role = read_invite(&access, body.invite(), values.email.as_deref())?;
    let id = Uuid::new_v4().to_string();
    insert_member(conn, workspace, &id, &first_name, &values).await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "staff",
            target_id: &id,
            kind: "staff.created",
            summary: "added the staff member".to_owned(),
            details: json!({}),
        },
    )
    .await?;
    tx.commit().await?;

    // The invitation is its own step: the person stays whatever happens to it.
    let outcome = match &invite_role {
        None => Ok(()),
        Some(role) => {
            let mut tx = TenantTx::begin(&state.pool, workspace).await?;
            let done = invite_in(tx.conn(), &access, &state.auth_secret, &id, Some(role)).await;
            if done.is_ok() {
                tx.commit().await?;
            }
            done
        }
    };
    let (invited, invite_error) = match outcome {
        Ok(()) => (invite_role.is_some(), None),
        Err(AppError(
            error @ (ApiError::Invalid { .. }
            | ApiError::Forbidden(_)
            | ApiError::Conflict { .. }
            | ApiError::NotFound(_)),
        )) => (false, Some(error.to_string())),
        Err(_) => (false, Some("The invitation could not be sent.".to_owned())),
    };
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let staff = get(tx.conn(), workspace, &id).await?;
    Ok((
        StatusCode::CREATED,
        Json(StaffCreated {
            staff,
            invited,
            invite_error,
        }),
    ))
}

/// Writes the fields a request changed.
async fn write_changes(
    conn: &mut PgConnection,
    id: &str,
    values: &Values,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update staff_member set
            first_name = coalesce($2, first_name), last_name = coalesce($3, last_name),
            employee_id = case when $4 then $5 else employee_id end,
            category = coalesce($6, category), designation = coalesce($7, designation),
            department = coalesce($8, department),
            gender = case when $9 then $10 else gender end,
            date_of_birth = case when $11 then $12::date else date_of_birth end,
            joined_on = case when $13 then $14::date else joined_on end,
            phone = coalesce($15, phone), email = coalesce($16, email), address = coalesce($17, address),
            qualification = coalesce($18, qualification), status = coalesce($19, status),
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(&values.first_name)
    .bind(&values.last_name)
    .bind(values.employee_id.is_some())
    .bind(values.employee_id.clone().unwrap_or(None))
    .bind(values.category)
    .bind(&values.designation)
    .bind(&values.department)
    .bind(values.gender.is_some())
    .bind(values.gender.unwrap_or(None))
    .bind(values.date_of_birth.is_some())
    .bind(values.date_of_birth.clone().unwrap_or(None))
    .bind(values.joined_on.is_some())
    .bind(values.joined_on.clone().unwrap_or(None))
    .bind(&values.phone)
    .bind(&values.email)
    .bind(&values.address)
    .bind(&values.qualification)
    .bind(values.status)
    .execute(conn)
    .await?;
    Ok(())
}

/// Change a staff member's details. Marking someone as left ends their sign-in in the same step.
#[utoipa::path(
    patch,
    path = "/v1/staff/{id}",
    tag = "staff",
    params(("id" = String, Path, description = "The staff member")),
    request_body(content = Value, description = "Any of the fields of a new staff member"),
    responses(
        (status = 200, body = StaffEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Leaving would end the owner's or the caller's own sign-in, or the caller's role may not end sign-ins", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The employee ID or the email is taken", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::staff) async fn update(
    State(state): State<AppState>,
    access: Permitted<StaffEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<StaffEnvelope>, AppError> {
    record_id(&id)?;
    let body = input::staff_body(&body, false)?;
    let workspace = &access.workspace_id;
    let mut tx = TenantTx::begin(&state.pool, workspace).await?;
    let conn = tx.conn();
    // Held while the change is made, so two changes to one record cannot interleave.
    sqlx::query("select 1 from staff_member where id = $1 and workspace_id = $2 for update")
        .bind(&id)
        .bind(workspace)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiError::not_found("That staff member was not found."))?;
    let before = find_row(conn, workspace, &id).await?;
    let values = input::read_values(body.checked(), false, this_year(conn).await?)?;
    if values.first_name.as_deref() == Some("") {
        return Err(ApiError::invalid("The staff member needs a name.").into());
    }
    let leaving = values.status == Some("left") && before.status != "left";
    if !values.is_empty() {
        write_changes(conn, &id, &values).await.map_err(|error| {
            conflict(
                error,
                values.email.as_deref(),
                values.employee_id.as_ref().and_then(Option::as_deref),
            )
        })?;
    }
    // By the address they had before this change, which is the one they sign in with.
    let ended = if leaving {
        end_access(conn, &access, (&id, &before.email), Ending::Left).await?
    } else {
        Vec::new()
    };
    let after = find_row(conn, workspace, &id).await?;
    let changes = staff_changes(&view(&before), &view(&after));
    if !changes.is_empty() {
        activity::log(
            conn,
            &access,
            &Entry {
                target_type: "staff",
                target_id: &id,
                kind: "staff.updated",
                summary: describe_changes(&changes),
                details: json!({"changes": changes}),
            },
        )
        .await?;
    }
    if !ended.is_empty() {
        activity::log(
            conn,
            &access,
            &Entry {
                target_type: "staff",
                target_id: &id,
                kind: "staff.access-ended",
                summary: "ended their sign-in".to_owned(),
                details: json!({}),
            },
        )
        .await?;
    }
    let staff = get(conn, workspace, &id).await?;
    tx.commit().await?;
    Ok(Json(StaffEnvelope { staff }))
}
