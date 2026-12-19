//! Raising a request: at the desk, from a call or an e-mail, or from the portal.

use api_contract::ApiError;
use axum::{Json, extract::State, http::StatusCode};
use domain_core::{calendar::add_days, text::escape_braces};
use domain_operations::requests::{TypeInfo, parse_iso_date, service_days_of, type_info};
use persistence::tenant::TenantTx;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::requests::{
    input::{self, RequestPatch},
    model::{self, RequestEnvelope},
    policy::RequestsEdit,
};
use crate::{
    error::AppError, extract::access::Permitted, http::JsonBody, shared::workspace_now,
    state::AppState,
};

const LEAVE_DAYS_MAX: i64 = 62;

/// The person who raised a request and how.
pub(in crate::requests) struct Raiser<'a> {
    /// `staff` or `guardian`.
    pub(in crate::requests) kind: &'static str,
    /// Their membership, for staff.
    pub(in crate::requests) member_id: Option<&'a str>,
    /// Their account.
    pub(in crate::requests) user_id: &'a str,
    /// The name the timeline keeps.
    pub(in crate::requests) name: &'a str,
    /// `desk`, `portal`, `phone` or `email`.
    pub(in crate::requests) channel: &'a str,
    /// For a parent: the students they may raise a request about.
    pub(in crate::requests) own_students: Option<Vec<String>>,
}

/// Who a request is about, found fit to keep.
fn check_who(
    patch: &RequestPatch,
    raiser: &Raiser<'_>,
) -> Result<(&'static TypeInfo, Option<String>), ApiError> {
    let info = type_info(&patch.kind)
        .ok_or_else(|| ApiError::invalid("Choose what the request is about."))?;
    if patch.subject.is_empty() {
        return Err(ApiError::invalid("Say in a few words what it is about."));
    }
    let student_id = patch.student_id.clone();
    if info.needs_student && student_id.is_none() {
        return Err(ApiError::invalid("Choose the {person} it is about."));
    }
    if let (Some(student), Some(own)) = (&student_id, &raiser.own_students)
        && !own.contains(student)
    {
        return Err(ApiError::invalid("Choose one of your children."));
    }
    Ok((info, student_id))
}

/// The days of a leave, found fit to keep; none for a type that has no days.
fn check_days(patch: &RequestPatch, info: &TypeInfo) -> Result<Option<(String, String)>, ApiError> {
    if !info.needs_dates {
        return Ok(None);
    }
    let from = patch.from_date.as_deref().and_then(parse_iso_date);
    let to = patch
        .to_date
        .as_deref()
        .or(patch.from_date.as_deref())
        .and_then(parse_iso_date);
    let (Some(from), Some(to)) = (from, to) else {
        return Err(ApiError::invalid("Choose the days of the leave."));
    };
    if to < from {
        return Err(ApiError::invalid("The leave cannot end before it starts."));
    }
    if add_days(from, LEAVE_DAYS_MAX).is_some_and(|limit| limit.as_str() < to) {
        return Err(ApiError::invalid(format!(
            "A leave can cover at most {LEAVE_DAYS_MAX} days."
        )));
    }
    Ok(Some((from.to_owned(), to.to_owned())))
}

/// Writes a line on a student's timeline for a request, as the person who acted, with no member
/// when a parent did.
pub(in crate::requests) async fn timeline(
    conn: &mut PgConnection,
    workspace: &str,
    student: &str,
    kind: &str,
    summary: String,
    request: &str,
    actor: (Option<&str>, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into record_activity (id, workspace_id, target_type, target_id, kind, summary, details, actor_id, actor_name)
         values ($1, $2, 'student', $3, $4, $5, $6, $7, $8)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(student)
    .bind(kind)
    .bind(summary)
    .bind(sqlx::types::Json(json!({"requestId": request})))
    .bind(actor.0)
    .bind(actor.1)
    .execute(conn)
    .await?;
    Ok(())
}

/// What a request is written with.
struct Writing<'a> {
    id: &'a str,
    number: i32,
    info: &'static TypeInfo,
    patch: &'a RequestPatch,
    student_id: Option<&'a str>,
    dates: Option<&'a (String, String)>,
    priority: &'a str,
    due: &'a str,
}

/// The request, and the first line of its timeline.
async fn insert_request(
    conn: &mut PgConnection,
    workspace: &str,
    raiser: &Raiser<'_>,
    w: &Writing<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into service_request (id, workspace_id, number, type, subject, details, priority,
            channel, student_id, from_date, to_date, raised_by_kind, raised_by_member_id,
            raised_by_user_id, raised_by_name, due_on, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::date, $11::date, $12, $13, $14, $15, $16::date,
            now() at time zone 'utc', now() at time zone 'utc')",
    )
    .bind(w.id)
    .bind(workspace)
    .bind(w.number)
    .bind(w.info.id)
    .bind(&w.patch.subject)
    .bind(w.patch.details.as_deref().unwrap_or_default())
    .bind(w.priority)
    .bind(raiser.channel)
    .bind(w.student_id)
    .bind(w.dates.map(|d| d.0.as_str()))
    .bind(w.dates.map(|d| d.1.as_str()))
    .bind(raiser.kind)
    .bind(raiser.member_id)
    .bind(raiser.user_id)
    .bind(raiser.name)
    .bind(w.due)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "insert into service_request_update (id, workspace_id, request_id, kind, body, author_name, author_kind, created_at)
         values ($1, $2, $3, 'raised', '', $4, $5, now() at time zone 'utc')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(workspace)
    .bind(w.id)
    .bind(raiser.name)
    .bind(raiser.kind)
    .execute(conn)
    .await?;
    Ok(())
}

/// Raises a request. Each type says what it needs (a student, the days of a leave); the number is
/// the institution's next, and the due day is today plus the type's service time. Returns its id.
pub(in crate::requests) async fn raise(
    conn: &mut PgConnection,
    workspace: &str,
    raiser: &Raiser<'_>,
    patch: &RequestPatch,
) -> Result<String, AppError> {
    let (info, student_id) = check_who(patch, raiser)?;
    if let Some(student) = &student_id {
        let found: Option<String> =
            sqlx::query_scalar("select id from student where id = $1 and workspace_id = $2")
                .bind(student)
                .bind(workspace)
                .fetch_optional(&mut *conn)
                .await?;
        if found.is_none() {
            return Err(ApiError::invalid("That {person} was not found.").into());
        }
    }
    let dates = check_days(patch, info)?;
    let subject = &patch.subject;
    let today = workspace_now::today(conn, workspace).await?;
    let priority = patch.priority.as_deref().unwrap_or("normal");
    let due = add_days(&today, service_days_of(info, priority)).unwrap_or(today);
    let id = Uuid::new_v4().to_string();
    let number: i32 = sqlx::query_scalar(
        "insert into service_request_counter (workspace_id, last) values ($1, 1)
         on conflict (workspace_id) do update set last = service_request_counter.last + 1
         returning last",
    )
    .bind(workspace)
    .fetch_one(&mut *conn)
    .await?;
    let who = Writing {
        id: &id,
        number,
        info,
        patch,
        student_id: student_id.as_deref(),
        dates: dates.as_ref(),
        priority,
        due: &due,
    };
    insert_request(conn, workspace, raiser, &who).await?;
    if let (Some(student), false) = (&student_id, info.confidential) {
        timeline(
            conn,
            workspace,
            student,
            "request.raised",
            format!(
                "raised a {} request: {}",
                info.label.to_lowercase(),
                escape_braces(subject)
            ),
            &id,
            (raiser.member_id, raiser.name),
        )
        .await?;
    }
    Ok(id)
}

/// Raise a request at the desk, from a call or an e-mail.
#[utoipa::path(
    post,
    path = "/v1/requests",
    tag = "requests",
    request_body(content = Value, description = "type, subject; details?, studentId?, fromDate?, toDate?, priority?, channel?"),
    responses(
        (status = 201, body = RequestEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::requests) async fn create(
    State(state): State<AppState>,
    access: Permitted<RequestsEdit>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<RequestEnvelope>), AppError> {
    let patch = input::request_body(&body)?;
    let channel = match patch.channel.as_deref() {
        Some("portal") | None => "desk",
        Some(other) => other,
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let id = raise(
        conn,
        &access.workspace_id,
        &Raiser {
            kind: "staff",
            member_id: Some(&access.member_id),
            user_id: &access.user.id,
            name: &access.user.name,
            channel,
            own_students: None,
        },
        &patch,
    )
    .await?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let request = model::detail(conn, &access, &id, &today).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(RequestEnvelope { request })))
}
