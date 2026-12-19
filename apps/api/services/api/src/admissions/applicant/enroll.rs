//! Making an applicant who accepted a place a student.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::text::{clean_text, escape_braces};
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admissions::{
    input,
    model::{self, ApplicantDetail, ApplicantRow},
    policy::AdmissionsEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    shared::workspace_now,
    state::AppState,
};

/// The student, and the contact person as their primary guardian.
async fn insert_student(
    conn: &mut PgConnection,
    access: &Access,
    found: &ApplicantRow,
    student_id: &str,
    number: Option<&str>,
    today: &str,
) -> Result<(), AppError> {
    let (Some(class), Some(section)) = (&found.class_id, &found.offer_section_id) else {
        return Err(ApiError::conflict(
            "no-place",
            "The offer has no {group} and {section} to enrol them in.",
        )
        .into());
    };
    let inserted = sqlx::query(
        "insert into student (id, workspace_id, admission_number, first_name, last_name, gender,
            date_of_birth, admission_date, address, class_id, section_id, created_at, updated_at)
         select $1, $2, $3, a.first_name, a.last_name, a.gender, a.date_of_birth, $4::date,
                a.address, $5, $6, now() at time zone 'utc', now() at time zone 'utc'
           from applicant a where a.id = $7",
    )
    .bind(student_id)
    .bind(&access.workspace_id)
    .bind(number)
    .bind(today)
    .bind(class)
    .bind(section)
    .bind(&found.id)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return Err(if is_unique_violation(&error) {
            number_taken(number)
        } else {
            error.into()
        });
    }
    if !found.guardian_name.is_empty() {
        sqlx::query(
            "insert into guardian (id, student_id, name, relation, phone, email, is_primary, created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6, true, now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(student_id)
        .bind(&found.guardian_name)
        .bind(&found.guardian_relation)
        .bind(&found.phone)
        .bind(&found.email)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Closes the application, writes both timelines and queues `student.created`.
async fn record_enrolment(
    conn: &mut PgConnection,
    access: &Access,
    id: &str,
    student_id: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "update applicant set stage = 'enrolled', student_id = $2, updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(id)
    .bind(student_id)
    .execute(&mut *conn)
    .await?;
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "applicant",
            target_id: id,
            kind: "applicant.enrolled",
            summary: "enrolled them as {a person}".to_owned(),
            details: json!({"studentId": student_id}),
        },
    )
    .await?;
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "student",
            target_id: student_id,
            kind: "student.created",
            summary: "added the {person}, enrolled from admissions".to_owned(),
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
            aggregate_id: student_id,
            payload: &json!({"sourcedId": student_id}),
        },
    )
    .await?;
    Ok(())
}

/// An applicant who is now a student.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Enrolled {
    /// The applicant, now enrolled.
    pub applicant: ApplicantDetail,
    /// The student they became.
    pub student_id: String,
}

fn number_taken(number: Option<&str>) -> AppError {
    ApiError::conflict(
        "number-taken",
        format!(
            "{{IdNumber}} {} is already in use.",
            escape_braces(number.unwrap_or(""))
        ),
    )
    .into()
}

/// Make an applicant who accepted a place a student: one transaction creates the student in the
/// section that was offered, adds the contact person as their guardian, closes the application,
/// writes the timelines and queues `student.created`, so either all of it happens or none of it
/// does. Only an accepted offer can be enrolled, and enrolling adds a student, so it takes the
/// right to add students as well as to admit.
#[utoipa::path(
    post,
    path = "/v1/admissions/{id}/enroll",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    request_body(content = Value, description = "admissionNumber?"),
    responses(
        (status = 200, body = Enrolled),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "Not an accepted offer, already enrolled, or the number is taken", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "The role may not add students", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn enroll(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<Enrolled>, AppError> {
    record_id(&id)?;
    let checked = input::enroll_body(&body)?;
    if !authz::roles::can(&access.role, "students.edit") {
        return Err(ApiError::Forbidden(
            "Your role cannot add {person.many}, so it cannot enrol them.".to_owned(),
        )
        .into());
    }
    let number = Some(clean_text(
        checked.text("admissionNumber").unwrap_or_default(),
        40,
    ))
    .filter(|n| !n.is_empty());
    let student_id = Uuid::new_v4().to_string();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    model::lock(conn, &access.workspace_id, &id).await?;
    let found = model::find(conn, &access.workspace_id, &id).await?;
    if found.stage == "enrolled" {
        return Err(ApiError::conflict("already-enrolled", "They are already enrolled.").into());
    }
    if found.stage != "accepted" {
        return Err(ApiError::conflict(
            "not-accepted",
            "Only an applicant who has accepted a place can be enrolled.",
        )
        .into());
    }
    insert_student(
        conn,
        &access,
        &found,
        &student_id,
        number.as_deref(),
        &today,
    )
    .await?;
    record_enrolment(conn, &access, &id, &student_id).await?;
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(Enrolled {
        applicant,
        student_id,
    }))
}
