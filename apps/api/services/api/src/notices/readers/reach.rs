//! Who a notice was addressed to, who has opened and confirmed it, and reminding those who have not.

use std::collections::HashMap;

use api_contract::ApiError;
use axum::{
    Json,
    extract::{Path, State},
};
use domain_core::{names::compare_names, text::is_js_space};
use domain_institution::notices::ReceiptState;
use persistence::{
    outbox::{self, NewEvent},
    tenant::TenantTx,
};
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::notices::{
    input,
    model::{self, GONE, Receipt, Row, may_manage_all, receipts_of, state_of},
    policy::{CommunicationEdit, CommunicationView},
    readers::audience::{Audience, Person, audience_of},
};
use crate::{
    error::AppError,
    extract::access::{Access, Permitted},
    http::{Page, PageBounds, Params, record_id},
    state::AppState,
};

/// How many of a group were addressed, have opened the notice, and have confirmed it.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct ReachTally {
    /// Addressed.
    pub target: usize,
    /// Opened it.
    pub read: usize,
    /// Confirmed it.
    pub acknowledged: usize,
}

/// One person's standing on a notice.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReachPerson {
    /// Their account.
    pub user_id: String,
    /// Their name.
    pub name: String,
    /// `staff` or `family`.
    pub kind: String,
    /// `waiting`, `read`, `acknowledged` or `earlier`.
    pub state: &'static str,
    /// When they first opened it (UTC, ISO 8601).
    pub read_at: Option<String>,
    /// When they confirmed it.
    pub acknowledged_at: Option<String>,
}

/// Who a notice was addressed to, and who has opened and confirmed it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NoticeReach {
    /// Whether the notice asks to be confirmed.
    pub require_acknowledgement: bool,
    /// The revision of its words.
    pub revision: i32,
    /// The team.
    pub staff: ReachTally,
    /// The families.
    pub families: ReachTally,
    /// Guardians addressed who have no account in the portal, so cannot read it at all.
    pub without_account: usize,
    /// The last time the people who had not confirmed were reminded.
    pub reminded_at: Option<String>,
    /// The people on this page: those who have not acted first.
    pub people: Vec<ReachPerson>,
    /// How many match in all.
    pub total: usize,
}

/// How many were queued for a reminder.
#[derive(Debug, Serialize, ToSchema)]
pub struct Reminded {
    /// Reminders handed to the mailer.
    pub sent: usize,
    /// Reminders that could not be handed over; the mail goes out after the request, so this is
    /// always 0.
    pub failed: usize,
}

/// The notice, if the caller may see who has read it: its author, or someone who may delete
/// notices. A draft that is not theirs does not exist for them.
async fn managed(conn: &mut PgConnection, access: &Access, id: &str) -> Result<Row, AppError> {
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {} from notice n where n.id = $1 and n.workspace_id = $2",
        model::columns("'UTC'")
    )))
    .bind(id)
    .bind(&access.workspace_id)
    .fetch_optional(conn)
    .await?;
    let mine = |row: &Row| row.created_by_id.as_deref() == Some(&access.member_id);
    let may_all = may_manage_all(access);
    let row = row
        .filter(|row| row.published_at.is_some() || mine(row) || may_all)
        .ok_or_else(|| ApiError::not_found(GONE))?;
    if !mine(&row) && !may_all {
        return Err(ApiError::Forbidden(
            "Only its author or an administrator can see who has read this {notice}.".to_owned(),
        )
        .into());
    }
    Ok(row)
}

fn person(one: &Person, kind: &str, receipts: &HashMap<&str, &Receipt>, row: &Row) -> ReachPerson {
    let receipt = receipts.get(one.user_id.as_str()).copied();
    ReachPerson {
        user_id: one.user_id.clone(),
        name: one.name.clone(),
        kind: kind.to_owned(),
        state: state_of(receipt, row.revision, row.require_acknowledgement).as_str(),
        read_at: receipt.and_then(|r| r.read_at.clone()),
        acknowledged_at: receipt.and_then(|r| r.acknowledged_at.clone()),
    }
}

fn tally(people: &[ReachPerson]) -> ReachTally {
    ReachTally {
        target: people.len(),
        read: people.iter().filter(|p| p.state != "waiting").count(),
        acknowledged: people.iter().filter(|p| p.state == "acknowledged").count(),
    }
}

/// Where each addressed person stands, the team and the families; and those who opened it and have
/// since stopped being addressed, who are still part of the record.
fn standings(
    audience: &Audience,
    receipts: &[Receipt],
    row: &Row,
) -> (Vec<ReachPerson>, Vec<ReachPerson>, Vec<ReachPerson>) {
    let by_user: HashMap<&str, &Receipt> =
        receipts.iter().map(|r| (r.user_id.as_str(), r)).collect();
    let staff = audience
        .staff
        .iter()
        .map(|p| person(p, "staff", &by_user, row))
        .collect();
    let families = audience
        .families
        .iter()
        .map(|p| person(p, "family", &by_user, row))
        .collect();
    let strays = receipts
        .iter()
        .filter(|r| {
            !audience
                .staff
                .iter()
                .chain(&audience.families)
                .any(|p| p.user_id == r.user_id)
        })
        .map(|r| {
            let one = Person {
                user_id: r.user_id.clone(),
                name: r.user_name.clone(),
            };
            person(&one, &r.kind, &by_user, row)
        })
        .collect();
    (staff, families, strays)
}

fn rank(state: &str) -> u8 {
    match state {
        "waiting" => ReceiptState::Waiting,
        "earlier" => ReceiptState::Earlier,
        "read" => ReceiptState::Read,
        _ => ReceiptState::Acknowledged,
    }
    .order()
}

/// Who a notice was addressed to, and who has opened it and confirmed it. Only its author and those
/// who may delete notices see it.
#[utoipa::path(
    get,
    path = "/v1/notices/{id}/reach",
    tag = "notices",
    params(
        ("id" = String, Path, description = "The notice"),
        ("state" = Option<String>, Query, description = "waiting, read, acknowledged or earlier"),
        ("q" = Option<String>, Query, description = "Part of a name (at most 80 characters)"),
        ("limit" = Option<i64>, Query, description = "1 to 200, default 100"),
        ("offset" = Option<i64>, Query, description = "Rows to skip"),
    ),
    responses(
        (status = 200, body = NoticeReach),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, description = "Not its author or an administrator", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn reach(
    State(state): State<AppState>,
    access: Permitted<CommunicationView>,
    Path(id): Path<String>,
    params: Params,
) -> Result<Json<NoticeReach>, AppError> {
    record_id(&id)?;
    let query = input::query(&params, input::reach_query)?;
    let page = Page::read(
        params.get("limit"),
        params.get("offset"),
        PageBounds::default(),
    );
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let row = managed(conn, &access, &id).await?;
    let audience = audience_of(
        conn,
        &access.workspace_id,
        &id,
        &row.audience,
        row.all_classes,
    )
    .await?;
    let receipts = receipts_of(conn, &id).await?;
    let (staff, families, strays) = standings(&audience, &receipts, &row);
    let (staff_tally, family_tally) = (tally(&staff), tally(&families));
    let words = query
        .text("q")
        .unwrap_or_default()
        .trim_matches(is_js_space)
        .to_lowercase();
    let wanted = query.text("state");
    let mut everyone: Vec<ReachPerson> = staff
        .into_iter()
        .chain(families)
        .chain(strays)
        .filter(|p| wanted.is_none_or(|w| p.state == w))
        .filter(|p| words.is_empty() || p.name.to_lowercase().contains(&words))
        .collect();
    everyone.sort_by(|a, b| {
        rank(a.state)
            .cmp(&rank(b.state))
            .then_with(|| compare_names(&a.name, &b.name))
    });
    let total = everyone.len();
    let skip = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let take = usize::try_from(page.limit).unwrap_or(usize::MAX);
    Ok(Json(NoticeReach {
        require_acknowledgement: row.require_acknowledgement,
        revision: row.revision,
        staff: staff_tally,
        families: family_tally,
        without_account: audience.without_account,
        reminded_at: row.reminded_at,
        people: everyone.into_iter().skip(skip).take(take).collect(),
        total,
    }))
}

/// Everyone addressed who has not confirmed the current words, with whether they are staff or a
/// family.
async fn waiting_for(
    conn: &mut PgConnection,
    access: &Access,
    row: &Row,
) -> Result<Vec<(String, &'static str)>, AppError> {
    let audience: Audience = audience_of(
        conn,
        &access.workspace_id,
        &row.id,
        &row.audience,
        row.all_classes,
    )
    .await?;
    let receipts = receipts_of(conn, &row.id).await?;
    let by_user: HashMap<&str, &Receipt> =
        receipts.iter().map(|r| (r.user_id.as_str(), r)).collect();
    let waiting = |people: &[Person], kind: &'static str| -> Vec<(String, &'static str)> {
        people
            .iter()
            .filter(|p| {
                state_of(by_user.get(p.user_id.as_str()).copied(), row.revision, true)
                    != ReceiptState::Acknowledged
            })
            .map(|p| (p.user_id.clone(), kind))
            .collect()
    };
    let mut everyone = waiting(&audience.staff, "staff");
    everyone.extend(waiting(&audience.families, "family"));
    Ok(everyone)
}

/// Ask the mailer to remind everyone addressed who has not confirmed the current words, once a day
/// at most. The mail names the notice and links to it; the words stay behind the sign-in.
#[utoipa::path(
    post,
    path = "/v1/notices/{id}/remind",
    tag = "notices",
    params(("id" = String, Path, description = "The notice")),
    responses(
        (status = 200, body = Reminded),
        (status = 403, description = "Not its author or an administrator", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 409, description = "A draft, one that does not ask to be confirmed, reminded in the last day, or confirmed by everyone", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::notices) async fn remind(
    State(state): State<AppState>,
    access: Permitted<CommunicationEdit>,
    Path(id): Path<String>,
) -> Result<Json<Reminded>, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    // Held so two requests at once cannot both pass the once-a-day rule.
    sqlx::query("select 1 from notice where id = $1 and workspace_id = $2 for update")
        .bind(&id)
        .bind(&access.workspace_id)
        .fetch_optional(&mut *conn)
        .await?;
    let row = managed(conn, &access, &id).await?;
    if row.published_at.is_none() {
        return Err(ApiError::conflict("not-published", "Publish it first.").into());
    }
    if !row.require_acknowledgement {
        return Err(
            ApiError::conflict("does-not-ask", "It does not ask anyone to confirm it.").into(),
        );
    }
    let recently: bool = sqlx::query_scalar(
        "select coalesce(reminded_at > (now() at time zone 'utc') - interval '24 hours', false)
           from notice where id = $1",
    )
    .bind(&id)
    .fetch_one(&mut *conn)
    .await?;
    if recently {
        return Err(ApiError::conflict(
            "reminded-today",
            "Everyone was reminded in the last day. Try again tomorrow.",
        )
        .into());
    }
    let everyone = waiting_for(conn, &access, &row).await?;
    if everyone.is_empty() {
        return Err(ApiError::conflict("all-confirmed", "Everyone has confirmed it.").into());
    }
    sqlx::query("update notice set reminded_at = now() at time zone 'utc' where id = $1")
        .bind(&id)
        .execute(&mut *conn)
        .await?;
    let recipients: Vec<_> = everyone
        .iter()
        .map(|(user, kind)| json!({"userId": user, "kind": kind}))
        .collect();
    outbox::enqueue(
        conn,
        &NewEvent {
            workspace_id: &access.workspace_id,
            topic: "notice.reminded",
            aggregate_type: "notice",
            aggregate_id: &id,
            payload: &json!({"noticeId": id, "title": row.title, "recipients": recipients}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Reminded {
        sent: everyone.len(),
        failed: 0,
    }))
}
