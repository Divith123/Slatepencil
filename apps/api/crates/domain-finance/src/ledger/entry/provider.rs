//! Evidence from a payment provider, and what makes a replay of it the same event.
//!
//! A gateway tells the server about a payment with a signed webhook. Webhooks are delivered at
//! least once, so the same event arrives again. The ledger records each provider event id once;
//! the event's fingerprint tells a replay (same facts) from a different event wearing a used id.

use std::ops::Deref;

use domain_core::idempotency::payload_hash;
use serde_json::{Value, json};

use crate::ledger::{LedgerError, primitives::text};

/// The longest provider name or status.
pub const MAX_PROVIDER: usize = 32;
/// The longest provider event id or payment reference.
pub const MAX_EVENT_REF: usize = 128;

/// A provider event as the verified webhook describes it, not yet checked.
#[derive(Clone, Debug, PartialEq)]
pub struct ProviderEventDraft {
    /// Which provider (`razorpay`, `stripe`).
    pub provider: String,
    /// The provider's own id for the event. Unique per provider.
    pub external_id: String,
    /// The reference the institution can trace the payment by: an order id, a receipt number.
    /// It is the independent identifier the event is matched on, never the browser's say-so.
    pub reference: String,
    /// What the provider says happened (`captured`, `settled`).
    pub status: String,
    /// The facts the posting relies on (amount, currency, payer), as the provider sent them.
    /// Only their fingerprint is stored.
    pub evidence: Value,
}

/// A provider event that passed its rules. Derefs to the draft for reading.
#[derive(Clone, Debug, PartialEq)]
pub struct ProviderEvent {
    draft: ProviderEventDraft,
    content_hash: String,
}

impl Deref for ProviderEvent {
    type Target = ProviderEventDraft;

    fn deref(&self) -> &ProviderEventDraft {
        &self.draft
    }
}

impl ProviderEventDraft {
    /// Checks the text fields and fingerprints the event.
    ///
    /// ```
    /// use domain_finance::ledger::ProviderEventDraft;
    /// use serde_json::json;
    ///
    /// let draft = |status: &str| ProviderEventDraft {
    ///     provider: "stripe".to_owned(),
    ///     external_id: "evt_1Nx".to_owned(),
    ///     reference: "order_77".to_owned(),
    ///     status: status.to_owned(),
    ///     evidence: json!({ "amount": 150_000, "currency": "USD" }),
    /// };
    /// let event = draft("captured").validate().unwrap();
    /// assert_eq!(event.content_hash().len(), 64);
    /// assert_eq!(draft("captured").validate().unwrap().content_hash(), event.content_hash());
    /// assert_ne!(draft("refunded").validate().unwrap().content_hash(), event.content_hash());
    ///
    /// let mut blank = draft("captured");
    /// blank.external_id = String::new();
    /// assert!(blank.validate().is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`LedgerError`] naming the field that is empty, too long or holds a forbidden character.
    pub fn validate(self) -> Result<ProviderEvent, LedgerError> {
        text::token("provider", &self.provider, MAX_PROVIDER)?;
        text::graphic("provider event id", &self.external_id, MAX_EVENT_REF)?;
        text::graphic("payment reference", &self.reference, MAX_EVENT_REF)?;
        text::token("provider status", &self.status, MAX_PROVIDER)?;
        let content_hash = payload_hash(&json!({
            "v": 1,
            "provider": self.provider,
            "externalId": self.external_id,
            "reference": self.reference,
            "status": self.status,
            "evidence": self.evidence,
        }));
        Ok(ProviderEvent {
            draft: self,
            content_hash,
        })
    }
}

impl ProviderEvent {
    /// The fingerprint of the event's facts: the same webhook delivered twice has the same one.
    ///
    /// ```
    /// use domain_finance::ledger::ProviderEventDraft;
    /// use serde_json::json;
    ///
    /// let event = ProviderEventDraft {
    ///     provider: "stripe".to_owned(),
    ///     external_id: "evt_1".to_owned(),
    ///     reference: "order_1".to_owned(),
    ///     status: "captured".to_owned(),
    ///     evidence: json!({}),
    /// }
    /// .validate()
    /// .unwrap();
    /// assert_eq!(event.content_hash().len(), 64);
    /// ```
    #[must_use]
    pub fn content_hash(&self) -> &str {
        &self.content_hash
    }
}
