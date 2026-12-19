//! What the webhook routes return: an endpoint, how its last week went, and its deliveries.

use domain_operations::integrations::rules::{TEST_EVENT, success_rate};
use serde::Serialize;
use serde_json::Value;
use sqlx::{FromRow, PgConnection, types::Json};
use utoipa::ToSchema;

use crate::integrations::model::{ISO, PersonRef};

/// A webhook endpoint. Its signing secret is shown once and kept sealed.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Webhook {
    /// The endpoint.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Where events are sent.
    pub url: String,
    /// What it is told about.
    pub events: Vec<String>,
    /// `active`, `paused` or `attention`.
    pub status: String,
    /// Who owns it.
    pub owner: Option<PersonRef>,
    /// The last characters of the signing secret, to tell two apart.
    pub secret_hint: String,
    /// When the secret was last replaced.
    pub secret_rotated_at: Option<String>,
    /// Failed attempts in a row.
    pub consecutive_failures: i32,
    /// Why it is stopped.
    pub paused_reason: String,
    /// Deliveries that got through in the last week.
    pub delivered7d: i64,
    /// Deliveries that did not, in the last week.
    pub failed7d: i64,
    /// Delivered out of those that finished, in the last week, as a percent.
    pub success_rate: Option<i64>,
    /// When the last delivery was made.
    pub last_delivery_at: Option<String>,
    /// Who made it.
    pub created_by_name: String,
    /// When it was made.
    pub created_at: String,
}

/// A new webhook or a replaced secret, with the one chance to read it.
#[derive(Debug, Serialize, ToSchema)]
pub struct IssuedSecret {
    /// The endpoint's record.
    pub webhook: Webhook,
    /// The signing secret. Shown once; kept sealed.
    pub secret: String,
}

/// The webhooks.
#[derive(Debug, Serialize, ToSchema)]
pub struct WebhookList {
    /// The webhooks, by name.
    pub webhooks: Vec<Webhook>,
}

/// One webhook.
#[derive(Debug, Serialize, ToSchema)]
pub struct WebhookEnvelope {
    /// The endpoint's record.
    pub webhook: Webhook,
}

#[derive(FromRow)]
pub(in crate::integrations) struct WebhookRow {
    id: String,
    name: String,
    url: String,
    events: Json<Vec<String>>,
    status: String,
    owner_id: Option<String>,
    owner_name: Option<String>,
    secret_hint: String,
    secret_rotated_at: Option<String>,
    consecutive_failures: i32,
    paused_reason: String,
    created_by_name: String,
    created_at: String,
}

/// What the last week did to an endpoint.
#[derive(Debug, Default, Clone)]
pub(in crate::integrations) struct Stats {
    delivered: i64,
    failed: i64,
    last: Option<String>,
}

/// The columns of a webhook as a list shows it.
pub(in crate::integrations) fn webhook_select() -> String {
    format!(
        "select w.id, w.name, w.url, w.events, w.status, m.id as owner_id, u.name as owner_name,
                w.secret_hint, to_char(w.secret_rotated_at, {ISO}) as secret_rotated_at,
                w.consecutive_failures, w.paused_reason, w.created_by_name,
                to_char(w.created_at, {ISO}) as created_at
           from integration_webhook w
           left join workspace_member m on m.id = w.owner_id and m.workspace_id = w.workspace_id and m.role <> 'guardian'
           left join \"user\" u on u.id = m.user_id"
    )
}

impl WebhookRow {
    pub(in crate::integrations) fn id(&self) -> &str {
        &self.id
    }

    pub(in crate::integrations) fn into_webhook(self, stats: Stats) -> Webhook {
        Webhook {
            owner: self
                .owner_id
                .zip(self.owner_name)
                .map(|(id, name)| PersonRef { id, name }),
            id: self.id,
            name: self.name,
            url: self.url,
            events: self.events.0,
            status: self.status,
            secret_hint: self.secret_hint,
            secret_rotated_at: self.secret_rotated_at,
            consecutive_failures: self.consecutive_failures,
            paused_reason: self.paused_reason,
            delivered7d: stats.delivered,
            failed7d: stats.failed,
            success_rate: success_rate(stats.delivered, stats.failed),
            last_delivery_at: stats.last,
            created_by_name: self.created_by_name,
            created_at: self.created_at,
        }
    }
}

/// How the last week went for each endpoint of the institution: deliveries that finished (a test
/// does not count), and when the last one was made.
pub(in crate::integrations) async fn stats_by_webhook(
    conn: &mut PgConnection,
    workspace: &str,
) -> Result<std::collections::HashMap<String, Stats>, sqlx::Error> {
    let rows: Vec<(String, i64, i64, Option<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select webhook_id,
                count(*) filter (where status = 'delivered'),
                count(*) filter (where status = 'failed'),
                to_char(max(created_at), {ISO})
           from integration_delivery
          where workspace_id = $1 and created_at > (now() at time zone 'utc') - interval '7 days' and type <> $2
          group by webhook_id"
    )))
    .bind(workspace)
    .bind(TEST_EVENT)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, delivered, failed, last)| {
            (
                id,
                Stats {
                    delivered,
                    failed,
                    last,
                },
            )
        })
        .collect())
}

/// One attempt at a delivery.
#[derive(Debug, Serialize, ToSchema)]
pub struct Attempt {
    /// When.
    pub at: String,
    /// What the receiver answered; null when it could not be reached.
    pub status: Option<i32>,
    /// Milliseconds it took.
    pub ms: i64,
    /// What went wrong, if anything.
    pub error: String,
}

/// One event sent to an endpoint, and how it went.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    /// The delivery.
    pub id: String,
    /// The event's id, which stays the same when it is sent again.
    pub event_id: String,
    /// What happened.
    pub r#type: String,
    /// `pending`, `delivered` or `failed`.
    pub status: String,
    /// Attempts made.
    pub attempts: i32,
    /// The status the receiver answered with on the last attempt.
    pub response_status: Option<i32>,
    /// What went wrong on the last attempt.
    pub error: String,
    /// Each attempt, oldest first.
    #[schema(value_type = Vec<Attempt>)]
    pub log: Value,
    /// When the next attempt is due, for a delivery still being tried.
    pub next_attempt_at: Option<String>,
    /// When it was queued.
    pub created_at: String,
    /// When it got through.
    pub delivered_at: Option<String>,
}

/// One delivery.
#[derive(Debug, Serialize, ToSchema)]
pub struct DeliveryEnvelope {
    /// The delivery.
    pub delivery: Delivery,
}

/// A page of deliveries.
#[derive(Debug, Serialize, ToSchema)]
pub struct DeliveryList {
    /// The deliveries, newest first.
    pub deliveries: Vec<Delivery>,
    /// How many there are in all.
    pub total: i64,
}

#[derive(FromRow)]
pub(in crate::integrations) struct DeliveryRow {
    id: String,
    event_id: String,
    r#type: String,
    status: String,
    attempts: i32,
    response_status: Option<i32>,
    error: String,
    log: Json<Value>,
    next_attempt_at: Option<String>,
    created_at: String,
    delivered_at: Option<String>,
}

pub(in crate::integrations) fn delivery_select() -> String {
    format!(
        "select d.id, d.event_id, d.type, d.status, d.attempts, d.response_status, d.error, d.log,
                case when d.status = 'pending' then to_char(d.next_attempt_at, {ISO}) end as next_attempt_at,
                to_char(d.created_at, {ISO}) as created_at, to_char(d.delivered_at, {ISO}) as delivered_at
           from integration_delivery d"
    )
}

impl From<DeliveryRow> for Delivery {
    fn from(row: DeliveryRow) -> Self {
        Self {
            id: row.id,
            event_id: row.event_id,
            r#type: row.r#type,
            status: row.status,
            attempts: row.attempts,
            response_status: row.response_status,
            error: row.error,
            log: row.log.0,
            next_attempt_at: row.next_attempt_at,
            created_at: row.created_at,
            delivered_at: row.delivered_at,
        }
    }
}
