//! How a ledger failure is answered.
//!
//! The ledger's own words never reach a caller. A key that was already used for different content is
//! the one failure that is the caller's to fix; every other one is a bug or an outage, logged with
//! its cause and answered with the fixed 500.

use api_contract::ApiError;
use domain_finance::ledger::LedgerError;
use persistence::ledger::PostError;

use crate::error::AppError;

impl From<PostError> for AppError {
    fn from(error: PostError) -> Self {
        match error {
            PostError::KeyReused { journal_id } => {
                tracing::error!(%journal_id, "ledger key reused for different content");
                Self(ApiError::conflict(
                    "idempotency-key-reused",
                    "That request was already posted to the books with different figures.",
                ))
            }
            PostError::ProviderEventChanged { journal_id } => {
                tracing::error!(%journal_id, "provider event changed");
                Self(ApiError::conflict(
                    "provider-event-changed",
                    "That payment event was already recorded with different facts.",
                ))
            }
            PostError::Database(error) => error.into(),
            other => {
                tracing::error!(error = %other, "ledger failure");
                Self(ApiError::Internal)
            }
        }
    }
}

impl From<LedgerError> for AppError {
    fn from(error: LedgerError) -> Self {
        tracing::error!(%error, code = error.code(), "ledger rule broken by a computed entry");
        Self(ApiError::Internal)
    }
}
