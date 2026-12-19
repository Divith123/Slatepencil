//! Recording an enquiry, changing an applicant and removing several.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admissions::{
    applicant::changes::describe,
    applicant::values::{self, Values},
    input,
    model::{self, ApplicantEnvelope},
    policy::{AdmissionsDelete, AdmissionsEdit},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, ids_of, record_id},
    shared::activity::{self, Entry},
    state::AppState,
    students::forget_records,
};

/// How many applicants were deleted.
#[derive(Debug, Serialize, ToSchema)]
pub struct Deleted {
    /// The number removed.
    pub deleted: usize,
}

/// The year, for the date readers' upper bound.
async fn this_year(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("select extract(year from now() at time zone 'utc')::bigint")
        .fetch_one(conn)
        .await
}

/// The member an enquiry is handed to: someone on this institution's team, never a parent.
async fn owner(
    conn: &mut PgConnection,
    workspace: &str,
    member: &str,
) -> Result<(String, String), AppError> {
    let found: Option<(String, String)> = sqlx::query_as(
        r#"select m.id, u.name from workspace_member m join "user" u on u.id = m.user_id
            where m.id = $1 and m.workspace_id = $2 and m.role <> $3"#,
    )
    .bind(member)
    .bind(workspace)
    .bind(authz::roles::PORTAL_ROLE)
    .fetch_optional(conn)
    .await?;
    found.ok_or_else(|| ApiError::not_found("That person is not on your team.").into())
}

/// What a body said about the owner of an enquiry.
enum Owner {
    /// Not mentioned.
    Keep,
    /// Cleared.
    Clear,
    /// Handed to this member (id and name).
    Set(String, String),
}

/// What a body asked for, with the owner and the group it names looked up.
struct Resolved {
    values: Values,
    owner: Owner,
}

async fn resolve(
    conn: &mut PgConnection,
    workspace: &str,
    mut values: Values,
) -> Result<Resolved, AppError> {
    let owner_found = match values.owner_id.take() {
        None => Owner::Keep,
        Some(None) => Owner::Clear,
        Some(Some(member)) => {
            let (id, name) = owner(conn, workspace, &member).await?;
            Owner::Set(id, name)
        }
    };
    if let Some(Some(class)) = values.class_id.clone() {
        let found: Option<String> =
            sqlx::query_scalar("select id from school_class where id = $1 and workspace_id = $2")
                .bind(&class)
                .bind(workspace)
                .fetch_optional(&mut *conn)
                .await?;
        if found.is_none() {
            return Err(ApiError::invalid("Choose one of the groups you have set up.").into());
        }
    }
    Ok(Resolved {
        values,
        owner: owner_found,
    })
}

/// Record an enquiry.
#[utoipa::path(
    post,
    path = "/v1/admissions",
    tag = "admissions",
    request_body(content = Value, description = "firstName; lastName?, gender?, dateOfBirth?, guardianName?, guardianRelation?, phone?, email?, address?, classId?, source?, campaign?, ownerId?"),
    responses(
        (status = 201, body = ApplicantEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "The owner is not on the team", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn create(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<ApplicantEnvelope>), AppError> {
    let checked = input::applicant_body(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let year = this_year(conn).await?;
    let read = values::read(&checked, year)?;
    if read.first_name.as_deref().is_none_or(str::is_empty) {
        return Err(ApiError::invalid("Enter the applicant's name.").into());
    }
    let Resolved { values, owner } = resolve(conn, &access.workspace_id, read).await?;
    let id = Uuid::new_v4().to_string();
    let (owner_id, owner_name) = match owner {
        Owner::Set(id, name) => (Some(id), name),
        Owner::Keep | Owner::Clear => (None, String::new()),
    };
    sqlx::query(
        "insert into applicant (id, workspace_id, first_name, last_name, gender, date_of_birth,
            guardian_name, guardian_relation, phone, email, address, class_id, source, campaign,
            owner_id, owner_name, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6::date, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
            now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(values.first_name.unwrap_or_default())
    .bind(values.last_name.unwrap_or_default())
    .bind(values.gender.flatten())
    .bind(values.date_of_birth.flatten())
    .bind(values.guardian_name.unwrap_or_default())
    .bind(values.guardian_relation.unwrap_or("guardian"))
    .bind(values.phone.unwrap_or_default())
    .bind(values.email.unwrap_or_default())
    .bind(values.address.unwrap_or_default())
    .bind(values.class_id.flatten())
    .bind(values.source.unwrap_or("walk-in"))
    .bind(values.campaign.unwrap_or_default())
    .bind(owner_id)
    .bind(owner_name)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "applicant",
            target_id: &id,
            kind: "applicant.created",
            summary: "recorded the enquiry".to_owned(),
            details: json!({}),
        },
    )
    .await?;
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ApplicantEnvelope { applicant })))
}

async fn write_values(
    conn: &mut PgConnection,
    id: &str,
    resolved: Resolved,
) -> Result<(), sqlx::Error> {
    let Resolved { values: v, owner } = resolved;
    let keeps_owner = matches!(owner, Owner::Keep);
    let (owner_id, owner_name) = match owner {
        Owner::Set(id, name) => (Some(id), name),
        Owner::Keep | Owner::Clear => (None, String::new()),
    };
    sqlx::query(
        "update applicant set
            first_name = coalesce($2, first_name),
            last_name = coalesce($3, last_name),
            guardian_name = coalesce($4, guardian_name),
            address = coalesce($5, address),
            gender = case when $6 then $7 else gender end,
            date_of_birth = case when $8 then $9::date else date_of_birth end,
            phone = coalesce($10, phone),
            email = coalesce($11, email),
            guardian_relation = coalesce($12, guardian_relation),
            source = coalesce($13, source),
            campaign = coalesce($14, campaign),
            owner_id = case when $15 then $16 else owner_id end,
            owner_name = case when $15 then $17 else owner_name end,
            class_id = case when $18 then $19 else class_id end,
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(v.first_name)
    .bind(v.last_name)
    .bind(v.guardian_name)
    .bind(v.address)
    .bind(v.gender.is_some())
    .bind(v.gender.flatten())
    .bind(v.date_of_birth.is_some())
    .bind(v.date_of_birth.flatten())
    .bind(v.phone)
    .bind(v.email)
    .bind(v.guardian_relation)
    .bind(v.source)
    .bind(v.campaign)
    .bind(!keeps_owner)
    .bind(owner_id)
    .bind(owner_name)
    .bind(v.class_id.is_some())
    .bind(v.class_id.flatten())
    .execute(conn)
    .await?;
    Ok(())
}

/// Change an applicant's details.
#[utoipa::path(
    patch,
    path = "/v1/admissions/{id}",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    request_body(content = Value, description = "Any of the fields of a new enquiry"),
    responses(
        (status = 200, body = ApplicantEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "They are enrolled, or an offer stands for the group they applied for", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn update(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ApplicantEnvelope>, AppError> {
    record_id(&id)?;
    let checked = input::applicant_changes(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::lock(conn, &access.workspace_id, &id).await?;
    let before = model::find(conn, &access.workspace_id, &id).await?;
    if before.stage == "enrolled" {
        return Err(ApiError::conflict(
            "enrolled",
            "They are enrolled; change their details on the {person}.",
        )
        .into());
    }
    let year = this_year(conn).await?;
    let read = values::read(&checked, year)?;
    if read.first_name.as_deref() == Some("") {
        return Err(ApiError::invalid("The applicant needs a name.").into());
    }
    let resolved = resolve(conn, &access.workspace_id, read).await?;
    if let Some(class) = &resolved.values.class_id
        && class != &before.class_id
        && before.offer_section_id.is_some()
    {
        return Err(ApiError::conflict(
            "offer-standing",
            "An offer has been made for the group they applied for. Take the offer back first.",
        )
        .into());
    }
    let anything = !matches!(resolved.owner, Owner::Keep) || !resolved.values.is_empty();
    if anything {
        write_values(conn, &id, resolved).await?;
    }
    let after = model::find(conn, &access.workspace_id, &id).await?;
    if let Some((summary, details)) = describe(&before, &after) {
        activity::log(
            conn,
            &access,
            &Entry {
                target_type: "applicant",
                target_id: &id,
                kind: "applicant.updated",
                summary,
                details,
            },
        )
        .await?;
    }
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ApplicantEnvelope { applicant }))
}

/// Delete several applicants at once.
#[utoipa::path(
    post,
    path = "/v1/admissions/delete",
    tag = "admissions",
    request_body(content = Value, description = "ids: the applicants to remove"),
    responses(
        (status = 200, body = Deleted),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn remove_many(
    State(state): State<AppState>,
    access: Permitted<AdmissionsDelete>,
    JsonBody(body): JsonBody,
) -> Result<Json<Deleted>, AppError> {
    let ids = ids_of(&body)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let removed: Vec<String> = sqlx::query_scalar(
        "delete from applicant where workspace_id = $1 and id = any($2) returning id",
    )
    .bind(&access.workspace_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    forget_records(conn, &access.workspace_id, "applicant", &removed).await?;
    tx.commit().await?;
    Ok(Json(Deleted {
        deleted: removed.len(),
    }))
}
