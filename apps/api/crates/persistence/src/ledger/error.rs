//! Why posting to the ledger failed.

use domain_finance::ledger::LedgerError;

/// What went wrong while writing to, or reading from, the ledger.
///
/// The variants a caller turns into an answer are [`KeyReused`](Self::KeyReused) (409,
/// `idempotency-key-reused`) and [`ProviderEventChanged`](Self::ProviderEventChanged) (409,
/// `provider-event-changed`). The rest are bugs or outages: a 500 and a log line.
#[derive(Debug, thiserror::Error)]
pub enum PostError {
    /// A stored or supplied value broke a ledger rule.
    #[error("ledger rule: {0}")]
    Rule(#[from] LedgerError),
    /// The entry names another workspace than the transaction is bound to. The entry's workspace
    /// must come from the verified session, the same as the transaction's, so this is a bug.
    #[error("the entry belongs to another workspace than this transaction")]
    WrongWorkspace,
    /// The idempotency key was used before for different content.
    #[error("that request id was already used for a different entry ({journal_id})")]
    KeyReused {
        /// The entry the key stands for.
        journal_id: String,
    },
    /// The provider event id was recorded before with different facts.
    #[error("that provider event id was already recorded with different facts ({journal_id})")]
    ProviderEventChanged {
        /// The entry the first delivery produced.
        journal_id: String,
    },
    /// A stored entry no longer matches the fingerprint it was posted with: its rows were altered
    /// outside the ledger's rules (or damaged), and the books cannot be trusted until looked at.
    #[error("entry {journal_id} does not match its stored fingerprint")]
    Corrupt {
        /// The entry.
        journal_id: String,
    },
    /// The database refused or failed a statement. The transaction is unusable; roll it back.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl PostError {
    /// The stable code of the problem the API answers with, for the variants that are the
    /// caller's to fix; `None` for the ones that are ours.
    ///
    /// ```
    /// use persistence::ledger::PostError;
    ///
    /// let reused = PostError::KeyReused { journal_id: "j-1".to_owned() };
    /// assert_eq!(reused.conflict_code(), Some("idempotency-key-reused"));
    /// assert_eq!(PostError::WrongWorkspace.conflict_code(), None);
    /// ```
    #[must_use]
    pub const fn conflict_code(&self) -> Option<&'static str> {
        match self {
            Self::KeyReused { .. } => Some("idempotency-key-reused"),
            Self::ProviderEventChanged { .. } => Some("provider-event-changed"),
            _ => None,
        }
    }
}
