//! Raising an application: it takes no money off anything until someone else approves it.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_core::text::is_js_space;
use persistence::tenant::TenantTx;
use serde_json::json;
use uuid::Uuid;

use crate::scholarships::{
    awarding::outcome::units,
    awards::{AwardEnvelope, read_award},
    input,
    model::find_scheme,
    policy::ScholarshipsEdit,
};
use crate::{
    error::{AppError, is_unique_violation},
    extract::access::Permitted,
    http::JsonBody,
    shared::activity::{self, Entry, esc},
    state::AppState,
};

const REASON_MIN: usize = 3;

/// Apply for a scholarship for one student. It takes no money off anything until it is approved.
#[utoipa::path(
    post,
    path = "/v1/scholarships/awards",
    tag = "scholarships",
    request_body(content = Value, description = "schemeId, studentId, statement"),
    responses(
        (status = 201, body = AwardEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, description = "No such scheme or student here", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "The scheme is closed, the student has left, or they already have a live application", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::scholarships) async fn raise(
    State(state): State<AppState>,
    access: Permitted<ScholarshipsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<AwardEnvelope>), AppError> {
    let kept = input::award_body(&body)?;
    let scheme_id = kept.text("schemeId").unwrap_or_default();
    let student_id = kept.text("studentId").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let scheme = find_scheme(conn, &access.workspace_id, scheme_id, false).await?;
    if scheme.status != "open" {
        return Err(ApiError::conflict(
            "scheme-closed",
            "This scholarship takes no new applications.",
        )
        .into());
    }
    let found: Option<(String, String)> =
        sqlx::query_as("select id, status from student where id = $1 and workspace_id = $2")
            .bind(student_id)
            .bind(&access.workspace_id)
            .fetch_optional(&mut *conn)
            .await?;
    let (student, status) =
        found.ok_or_else(|| ApiError::not_found("That {person} was not found."))?;
    if status != "active" {
        return Err(ApiError::conflict(
            "student-left",
            "A former {person} cannot apply for a scholarship.",
        )
        .into());
    }
    let statement = kept
        .text("statement")
        .unwrap_or_default()
        .trim_matches(is_js_space);
    if units(statement) < REASON_MIN {
        return Err(ApiError::invalid("Say why they qualify.").into());
    }
    let id = Uuid::new_v4().to_string();
    let written = sqlx::query(
        "insert into scholarship_award (id, workspace_id, scheme_id, student_id, statement, raised_by_id, raised_by_name,
                created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(&id)
    .bind(&access.workspace_id)
    .bind(&scheme.id)
    .bind(&student)
    .bind(statement)
    .bind(&access.member_id)
    .bind(&access.user.name)
    .execute(&mut *conn)
    .await;
    if let Err(error) = written {
        return Err(if is_unique_violation(&error) {
            ApiError::conflict(
                "application-exists",
                "This {person} already has an application or an award under that scholarship.",
            )
            .into()
        } else {
            error.into()
        });
    }
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "student",
            target_id: &student,
            kind: "fee.scholarship.requested",
            summary: format!("applied for the scholarship {}", esc(&scheme.name)),
            details: json!({"awardId": id, "schemeId": scheme.id}),
        },
    )
    .await?;
    let award = read_award(conn, &access, &id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(AwardEnvelope { award })))
}
