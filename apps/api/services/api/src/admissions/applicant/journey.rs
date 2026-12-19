//! An applicant's road: the seats left, and moving between stages.

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::text::{clean_text, escape_braces};
use domain_institution::admissions::{
    ApplicantFacts, default_checklist, effects_of, has_seat, is_stage, why_not,
};
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admissions::{
    input,
    model::{self, ApplicantEnvelope, ApplicantRow, Seat},
    policy::{AdmissionsEdit, AdmissionsView},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{JsonBody, record_id},
    shared::activity::{self, Entry},
    shared::workspace_now,
    state::AppState,
};

/// The sections an offer could be made in.
#[derive(Debug, Serialize, ToSchema)]
pub struct Seats {
    /// One for each section of the group applied for, A to Z.
    pub seats: Vec<Seat>,
}

/// The sections an offer could be made in, and the places each has left.
#[utoipa::path(
    get,
    path = "/v1/admissions/{id}/seats",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    responses(
        (status = 200, body = Seats),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn seats(
    State(state): State<AppState>,
    access: Permitted<AdmissionsView>,
    Path(id): Path<String>,
) -> Result<Json<Seats>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = model::find(conn, &access.workspace_id, &id).await?;
    let Some(class) = row.class_id else {
        return Ok(Json(Seats { seats: Vec::new() }));
    };
    let sections: Vec<(String, String, Option<i32>)> = sqlx::query_as(
        "select s.id, s.name, s.capacity from class_section s
           join school_class c on c.id = s.class_id
          where s.class_id = $1 and c.workspace_id = $2 order by s.name asc, s.id asc",
    )
    .bind(&class)
    .bind(&access.workspace_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut found = Vec::with_capacity(sections.len());
    for (section, name, capacity) in sections {
        found.push(
            model::seats_in(conn, &access.workspace_id, &section, &name, capacity, &id).await?,
        );
    }
    Ok(Json(Seats { seats: found }))
}

/// The words of each stage on the timeline.
fn stage_word(stage: &str) -> &'static str {
    match stage {
        "enquiry" => "Enquiry",
        "applied" => "Applied",
        "offered" => "Offered",
        "accepted" => "Accepted",
        "enrolled" => "Enrolled",
        "declined" => "Declined",
        _ => "Withdrawn",
    }
}

/// The section of an offer, held for this transaction, and its name.
async fn hold_section(
    conn: &mut PgConnection,
    workspace: &str,
    section: &str,
    class: Option<&str>,
    applicant: &str,
) -> Result<String, AppError> {
    let found: Option<(String, String, Option<i32>)> = sqlx::query_as(
        "select s.class_id, s.name, s.capacity from class_section s
           join school_class c on c.id = s.class_id
          where s.id = $1 and c.workspace_id = $2 for update of s",
    )
    .bind(section)
    .bind(workspace)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((_, name, capacity)) = found.filter(|f| Some(f.0.as_str()) == class) else {
        return Err(
            ApiError::invalid("Choose {a section} of the {group} they applied for.").into(),
        );
    };
    let seat = model::seats_in(conn, workspace, section, &name, capacity, applicant).await?;
    if !has_seat(seat.capacity.map(i64::from), seat.students, seat.offers) {
        return Err(ApiError::conflict(
            "section-full",
            format!(
                "{{Section}} {} is full: {} of {} places are taken.",
                escape_braces(&name),
                seat.students + seat.offers,
                seat.capacity.unwrap_or_default()
            ),
        )
        .into());
    }
    Ok(name)
}

/// What a move writes: the stage and its effects, the checklist that starts with the application,
/// and the line on the timeline.
async fn write_move(
    conn: &mut PgConnection,
    access: &Access,
    row: &ApplicantRow,
    to: &str,
    (reason, section_id, section_name): (&str, Option<String>, Option<String>),
    today: &str,
) -> Result<(), AppError> {
    let effects = effects_of(&row.stage, to, today);
    let ends = to == "declined" || to == "withdrawn";
    let new_section: Option<Option<String>> = if to == "offered" {
        Some(section_id)
    } else if ends || effects.clear_offer_section {
        Some(None)
    } else {
        None
    };
    let closed_reason: Option<&str> = if ends {
        Some(reason)
    } else if effects.clear_closed_reason {
        Some("")
    } else {
        None
    };
    sqlx::query(
        "update applicant set stage = $2,
            applied_on = case when $3 then $4::date else applied_on end,
            offered_on = case when $5 then $6::date else offered_on end,
            offer_section_id = case when $7 then $8 else offer_section_id end,
            closed_reason = coalesce($9, closed_reason),
            updated_at = now() at time zone 'utc'
          where id = $1",
    )
    .bind(&row.id)
    .bind(to)
    .bind(effects.applied_on.is_some())
    .bind(effects.applied_on.flatten())
    .bind(effects.offered_on.is_some())
    .bind(effects.offered_on.flatten())
    .bind(new_section.is_some())
    .bind(new_section.flatten())
    .bind(closed_reason)
    .execute(&mut *conn)
    .await?;
    if to == "applied" && row.stage == "enquiry" && row.paper_total == 0 {
        start_checklist(conn, &access.workspace_id, &row.id).await?;
    }
    let place =
        section_name.map_or_default(|name| format!(" ({{section}} {})", escape_braces(&name)));
    let why = if reason.is_empty() {
        String::new()
    } else {
        format!(": {}", escape_braces(reason))
    };
    activity::log(
        conn,
        access,
        &Entry {
            target_type: "applicant",
            target_id: &row.id,
            kind: "applicant.moved",
            summary: format!(
                "moved them from {} to {}{place}{why}",
                stage_word(&row.stage),
                stage_word(to)
            ),
            details: json!({"from": row.stage, "to": to}),
        },
    )
    .await?;
    Ok(())
}

/// The papers an institution of this type usually asks for.
async fn start_checklist(
    conn: &mut PgConnection,
    workspace: &str,
    applicant: &str,
) -> Result<(), AppError> {
    let kind: String = sqlx::query_scalar("select type from workspace where id = $1")
        .bind(workspace)
        .fetch_one(&mut *conn)
        .await?;
    for name in default_checklist(&kind) {
        sqlx::query(
            "insert into applicant_document (id, applicant_id, name, created_at, updated_at)
             values ($1, $2, $3, now() at time zone 'utc', now() at time zone 'utc')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(applicant)
        .bind(*name)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Move an application to another stage, if the rules allow. An offer names a section and holds
/// one of its places; the section is locked while that is counted, so two offers made at once
/// cannot both take the last place.
#[utoipa::path(
    post,
    path = "/v1/admissions/{id}/move",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    request_body(content = Value, description = "to; reason?, sectionId?"),
    responses(
        (status = 200, body = ApplicantEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The rules do not allow it, or the section is full", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::admissions) async fn move_to(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ApplicantEnvelope>, AppError> {
    record_id(&id)?;
    let checked = input::move_body(&body)?;
    let to = checked.text("to").unwrap_or_default();
    if !is_stage(to) {
        return Err(ApiError::invalid("Choose a stage to move to.").into());
    }
    let reason = clean_text(checked.text("reason").unwrap_or_default(), 300);
    let requested = checked.text("sectionId").filter(|s| !s.is_empty());
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    model::lock(conn, &access.workspace_id, &id).await?;
    let row = model::find(conn, &access.workspace_id, &id).await?;
    let section_id: Option<String> = if to == "offered" {
        requested
            .map(str::to_owned)
            .or_else(|| row.offer_section_id.clone())
    } else {
        row.offer_section_id.clone()
    };
    let papers: Vec<String> =
        sqlx::query_scalar("select status from applicant_document where applicant_id = $1")
            .bind(&id)
            .fetch_all(&mut *conn)
            .await?;
    let facts = ApplicantFacts {
        phone: row.phone.clone(),
        email: row.email.clone(),
        has_class: row.class_id.is_some(),
        has_offer_section: section_id.is_some(),
        total_documents: i64::try_from(papers.len()).unwrap_or(i64::MAX),
        unverified_documents: i64::try_from(papers.iter().filter(|s| *s != "verified").count())
            .unwrap_or(i64::MAX),
    };
    if let Some(refused) = why_not(&row.stage, to, &facts, &reason) {
        return Err(ApiError::conflict("move-refused", refused).into());
    }
    let section_name = match (&section_id, to == "offered") {
        (Some(section), true) => Some(
            hold_section(
                conn,
                &access.workspace_id,
                section,
                row.class_id.as_deref(),
                &id,
            )
            .await?,
        ),
        _ => None,
    };
    write_move(
        conn,
        &access,
        &row,
        to,
        (&reason, section_id, section_name),
        &today,
    )
    .await?;
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ApplicantEnvelope { applicant }))
}
