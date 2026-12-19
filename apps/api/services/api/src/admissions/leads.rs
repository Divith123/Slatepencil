//! The admission leads inbox: the enquiry pipeline with its owner queues, follow-ups and
//! duplicates.

use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{names::full_name, text::escape_braces};
use domain_institution::admissions::read_sort;
use persistence::tenant::TenantTx;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{FromRow, types::Json as SqlJson};
use std::collections::BTreeMap;
use utoipa::ToSchema;

use super::{
    input,
    lists::filter::{NEXT_ACTION, Want, applicant_order, lead_filter, match_filter},
    lists::list::{count, rows, stage_counts},
    model::{self, Applicant, ApplicantEnvelope, ApplicantRow},
    policy::{AdmissionsEdit, AdmissionsView},
};
use crate::{
    error::AppError,
    extract::access::Permitted,
    http::{JsonBody, Page, PageBounds, Params, record_id},
    shared::activity::{self, Entry},
    shared::workspace_now,
    state::AppState,
};

/// How many possible duplicates one enquiry is shown before the rest are noise.
const MATCHES_LIMIT: i64 = 5;

/// The open follow-up nearest its due day.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NextAction {
    /// The task.
    pub id: String,
    /// What it says.
    pub title: String,
    /// The day it is due.
    pub due_on: Option<String>,
    /// Open and past its due day, on the institution's calendar.
    pub overdue: bool,
}

/// One row of the inbox: an applicant with the follow-up that is next due.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Lead {
    /// The applicant.
    #[serde(flatten)]
    pub applicant: Applicant,
    /// The next follow-up, if any is open.
    pub next_action: Option<NextAction>,
}

/// A page of leads.
#[derive(Debug, Serialize, ToSchema)]
pub struct LeadList {
    /// The leads on this page.
    pub leads: Vec<Lead>,
    /// How many match in all.
    pub total: i64,
    /// How many applicants sit at every stage of the road.
    pub counts: BTreeMap<String, i64>,
}

#[derive(FromRow)]
struct LeadRow {
    #[sqlx(flatten)]
    row: ApplicantRow,
    next_action: Option<SqlJson<Value>>,
}

fn next_action(found: Option<SqlJson<Value>>, today: &str) -> Option<NextAction> {
    let value = found?.0;
    let due_on = value
        .get("dueOn")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Some(NextAction {
        id: value.get("id")?.as_str()?.to_owned(),
        title: value.get("title")?.as_str()?.to_owned(),
        overdue: due_on.as_deref().is_some_and(|due| due < today),
        due_on,
    })
}

/// The admission leads inbox, with owner queues and next follow-ups.
#[utoipa::path(
    get,
    path = "/v1/leads",
    tag = "admissions",
    params(
        ("q" = Option<String>, Query, description = "Part of a name, a contact person, a phone number or an email (at most 80 characters)"),
        ("stage" = Option<String>, Query, description = "Stages to keep, comma-separated"),
        ("classId" = Option<String>, Query, description = "The group applied for"),
        ("owner" = Option<String>, Query, description = "mine, unassigned, or one member's id"),
        ("source" = Option<String>, Query, description = "Sources to keep, comma-separated"),
        ("overdue" = Option<String>, Query, description = "true keeps only the leads whose next follow-up is past its day"),
        ("sort" = Option<String>, Query, description = "As the applicants list; newest enquiry first by default"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = LeadList),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn list(
    State(state): State<AppState>,
    access: Permitted<AdmissionsView>,
    params: Params,
) -> Result<Json<LeadList>, AppError> {
    let query = input::query(&params, input::leads_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let filter = lead_filter(
        &access.workspace_id,
        &Want {
            q: query.text("q"),
            stage: query.text("stage"),
            class_id: query.text("classId"),
            source: query.text("source"),
            owner: query.text("owner"),
            overdue: query.text("overdue") == Some("true"),
        },
        &access.member_id,
        &today,
    );
    let order = applicant_order(read_sort(Some(query.text("sort").unwrap_or("-enquired"))));
    let extra = format!(", {NEXT_ACTION} as next_action");
    let found: Vec<LeadRow> =
        rows(conn, &filter, &order, &extra, (page.limit, page.offset)).await?;
    let total = count(conn, &filter).await?;
    let counts = stage_counts(conn, &access.workspace_id).await?;
    let leads = found
        .into_iter()
        .map(|lead| Lead {
            next_action: next_action(lead.next_action, &today),
            applicant: lead.row.into_applicant(),
        })
        .collect();
    Ok(Json(LeadList {
        leads,
        total,
        counts,
    }))
}

/// A possible duplicate of a new enquiry, found within this institution only.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LeadMatch {
    /// The applicant.
    pub id: String,
    /// Their name.
    pub name: String,
    /// The contact person.
    pub guardian_name: String,
    /// Where the application stands.
    pub stage: String,
    /// The day of the enquiry.
    pub enquired_on: String,
    /// The group applied for.
    pub class_name: Option<String>,
    /// Their phone.
    pub phone: String,
    /// Their email.
    pub email: String,
}

/// Possible duplicates.
#[derive(Debug, Serialize, ToSchema)]
pub struct Matches {
    /// At most five, newest first.
    pub matches: Vec<LeadMatch>,
}

/// Possible duplicates of a new enquiry, within this institution.
#[utoipa::path(
    get,
    path = "/v1/leads/matches",
    tag = "admissions",
    params(
        ("phone" = Option<String>, Query, description = "The phone number typed (at least seven digits to match)"),
        ("email" = Option<String>, Query, description = "The address typed"),
    ),
    responses(
        (status = 200, body = Matches),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn matches(
    State(state): State<AppState>,
    access: Permitted<AdmissionsView>,
    params: Params,
) -> Result<Json<Matches>, AppError> {
    let query = input::query(&params, input::matches_query)?;
    let Some(filter) = match_filter(
        &access.workspace_id,
        query.text("phone"),
        query.text("email"),
    ) else {
        return Ok(Json(Matches {
            matches: Vec::new(),
        }));
    };
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let found: Vec<ApplicantRow> = rows(
        tx.conn(),
        &filter,
        "applicant.created_at desc",
        "",
        (MATCHES_LIMIT, 0),
    )
    .await?;
    Ok(Json(Matches {
        matches: found
            .into_iter()
            .map(|row| LeadMatch {
                name: full_name(&row.first_name, Some(&row.last_name)),
                id: row.id,
                guardian_name: row.guardian_name,
                stage: row.stage,
                enquired_on: row.enquired_on,
                class_name: row.class_name,
                phone: row.phone,
                email: row.email,
            })
            .collect(),
    }))
}

/// What each channel reads on the timeline, as one sentence without the doer.
fn channel_words(channel: &str) -> &'static str {
    match channel {
        "phone" => "called the family",
        "email" => "emailed the family",
        "whatsapp" => "sent the family a WhatsApp message",
        "visit" => "visited the family",
        _ => "contacted the family",
    }
}

/// Log one contact with a family, counted as the first response once.
#[utoipa::path(
    post,
    path = "/v1/leads/{id}/contact",
    tag = "admissions",
    params(("id" = String, Path, description = "The applicant")),
    request_body(content = Value, description = "channel: phone, email, whatsapp, visit or other; note?"),
    responses(
        (status = 200, body = ApplicantEnvelope),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn contact(
    State(state): State<AppState>,
    access: Permitted<AdmissionsEdit>,
    Path(id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<ApplicantEnvelope>, AppError> {
    record_id(&id)?;
    let checked = input::contact_body(&body)?;
    let channel = checked.text("channel").unwrap_or_default();
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    model::lock(conn, &access.workspace_id, &id).await?;
    let row = model::find(conn, &access.workspace_id, &id).await?;
    let today = workspace_now::today(conn, &access.workspace_id).await?;
    let contacted_on = row.contacted_on.clone().unwrap_or_else(|| today.clone());
    if row.contacted_on.is_none() {
        sqlx::query(
            "update applicant set contacted_on = $3::date, updated_at = now() at time zone 'utc'
              where id = $1 and workspace_id = $2",
        )
        .bind(&id)
        .bind(&access.workspace_id)
        .bind(&today)
        .execute(&mut *conn)
        .await?;
    }
    let phrase = channel_words(channel);
    let summary = match checked.text("note").filter(|n| !n.is_empty()) {
        Some(note) => format!("{phrase}: {}", escape_braces(note)),
        None => phrase.to_owned(),
    };
    activity::log(
        conn,
        &access,
        &Entry {
            target_type: "applicant",
            target_id: &id,
            kind: "applicant.contacted",
            summary,
            details: json!({"channel": channel, "contactedOn": contacted_on}),
        },
    )
    .await?;
    let applicant = model::get(conn, &access.workspace_id, &id).await?;
    tx.commit().await?;
    Ok(Json(ApplicantEnvelope { applicant }))
}
