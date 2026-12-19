//! What the integrations routes return, and the reads they share.

use serde::Serialize;
use sqlx::{FromRow, types::Json};
use utoipa::ToSchema;

use crate::error::AppError;

pub use super::endpoints::model_hooks::{
    Attempt, Delivery, DeliveryEnvelope, DeliveryList, IssuedSecret, Webhook, WebhookEnvelope,
    WebhookList,
};
pub(super) use super::endpoints::model_hooks::{
    DeliveryRow, Stats, WebhookRow, delivery_select, stats_by_webhook, webhook_select,
};

/// A moment as `Date.prototype.toISOString` writes it, for a timestamp stored in UTC.
pub(super) const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

/// A member of the team, named.
#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
pub struct PersonRef {
    /// The membership.
    pub id: String,
    /// Their name.
    pub name: String,
}

/// An API key. Its secret is never kept: only its start and its hash exist.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    /// The key.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is for.
    pub description: String,
    /// What it may read.
    pub scopes: Vec<String>,
    /// The last day it works, `YYYY-MM-DD`.
    pub expires_on: Option<String>,
    /// `active`, `revoked` or `expired`.
    pub status: &'static str,
    /// The start of the key, enough to recognise it by.
    pub key_prefix: String,
    /// Who owns it.
    pub owner: Option<PersonRef>,
    /// When it was last used.
    pub last_used_at: Option<String>,
    /// Set while the key a rotation replaced still works beside the new one.
    pub previous_key_until: Option<String>,
    /// When it was last replaced.
    pub rotated_at: Option<String>,
    /// When it was revoked.
    pub revoked_at: Option<String>,
    /// Who made it.
    pub created_by_name: String,
    /// When it was made.
    pub created_at: String,
}

/// A new or replaced key, with the one chance to read it.
#[derive(Debug, Serialize, ToSchema)]
pub struct IssuedKey {
    /// The key's record.
    pub client: Client,
    /// The key itself. Shown once; never stored.
    pub key: String,
}

/// The keys.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClientList {
    /// The keys, those in use first.
    pub clients: Vec<Client>,
}

/// One key.
#[derive(Debug, Serialize, ToSchema)]
pub struct ClientEnvelope {
    /// The key's record.
    pub client: Client,
}

#[derive(FromRow)]
pub(super) struct ClientRow {
    id: String,
    name: String,
    description: String,
    scopes: Json<Vec<String>>,
    expires_on: Option<String>,
    key_prefix: String,
    owner_id: Option<String>,
    owner_name: Option<String>,
    last_used_at: Option<String>,
    previous_key_until: Option<String>,
    rotated_at: Option<String>,
    revoked_at: Option<String>,
    created_by_name: String,
    created_at: String,
}

/// The columns of a key as a list shows it; the key joined to the team member who owns it.
pub(super) fn client_select() -> String {
    format!(
        "select c.id, c.name, c.description, c.scopes, c.expires_on::text as expires_on, c.key_prefix,
                m.id as owner_id, u.name as owner_name,
                to_char(c.last_used_at, {ISO}) as last_used_at,
                case when c.previous_key_until > (now() at time zone 'utc') then to_char(c.previous_key_until, {ISO}) end as previous_key_until,
                to_char(c.rotated_at, {ISO}) as rotated_at, to_char(c.revoked_at, {ISO}) as revoked_at,
                c.created_by_name, to_char(c.created_at, {ISO}) as created_at
           from integration_client c
           left join workspace_member m on m.id = c.owner_id and m.workspace_id = c.workspace_id and m.role <> 'guardian'
           left join \"user\" u on u.id = m.user_id"
    )
}

impl ClientRow {
    /// The key as the screens read it on `today`.
    pub(super) fn into_client(self, today: &str) -> Client {
        let status = if self.revoked_at.is_some() {
            "revoked"
        } else if self.expires_on.as_deref().is_some_and(|d| d < today) {
            "expired"
        } else {
            "active"
        };
        let owner = self
            .owner_id
            .zip(self.owner_name)
            .map(|(id, name)| PersonRef { id, name });
        Client {
            id: self.id,
            name: self.name,
            description: self.description,
            scopes: self.scopes.0,
            expires_on: self.expires_on,
            status,
            key_prefix: self.key_prefix,
            owner,
            last_used_at: self.last_used_at,
            previous_key_until: self.previous_key_until,
            rotated_at: self.rotated_at,
            revoked_at: self.revoked_at,
            created_by_name: self.created_by_name,
            created_at: self.created_at,
        }
    }
}

/// One thing done to a key or a webhook, and by whom.
#[derive(Debug, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Audit {
    /// The entry.
    pub id: String,
    /// `key` or `webhook`.
    pub subject: String,
    /// What the key or webhook was called then.
    pub subject_name: String,
    /// What was done: `key.created`, `webhook.paused`, ...
    pub action: String,
    /// Who did it.
    pub actor_name: String,
    /// More about it.
    pub detail: String,
    /// When.
    pub at: String,
}

/// What was done to keys and webhooks.
#[derive(Debug, Serialize, ToSchema)]
pub struct AuditList {
    /// The latest entries, newest first.
    pub entries: Vec<Audit>,
}

/// Counts, how much of what was sent got through, and where the API is.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    /// Where the API lives, for the examples on the page.
    pub api_base: String,
    /// Whether a plain-http address may be used for a webhook.
    pub allow_insecure: bool,
    /// Keys.
    pub clients: i64,
    /// Keys that work today.
    pub active_clients: i64,
    /// Webhooks.
    pub endpoints: i64,
    /// Webhooks that were stopped and need a look.
    pub need_attention: i64,
    /// Deliveries that got through in the last week.
    pub delivered7d: i64,
    /// Deliveries that did not.
    pub failed7d: i64,
    /// The share that got through, as a percent.
    pub success_rate: Option<i64>,
}

pub(super) fn webhook_missing() -> AppError {
    api_contract::ApiError::not_found("That webhook was not found.").into()
}

pub(super) fn key_missing() -> AppError {
    api_contract::ApiError::not_found("That key was not found.").into()
}
