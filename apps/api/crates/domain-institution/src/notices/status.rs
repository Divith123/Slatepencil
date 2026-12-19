//! Whether a notice is on show and where a reader stands on it.

/// The longest title a notice keeps, in UTF-16 units.
pub const TITLE_MAX: usize = 120;
/// The longest message a notice keeps, in UTF-16 units.
pub const BODY_MAX: usize = 5000;
/// The most classes one notice may name.
pub const CLASSES_MAX: usize = 100;
/// Who a notice may be for.
pub const AUDIENCES: [&str; 3] = ["staff", "guardians", "all"];

/// Whether a notice is a draft, on show, or past the day it was meant to end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeStatus {
    /// Not published.
    Draft,
    /// On show.
    Published,
    /// Published, and past its last day.
    Expired,
}

impl NoticeStatus {
    /// The word the wire uses.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
            Self::Expired => "expired",
        }
    }
}

/// Whether a notice is a draft, on show, or expired on `today` (`YYYY-MM-DD`).
///
/// ```
/// use domain_institution::notices::{NoticeStatus, status_of};
///
/// assert_eq!(status_of(false, Some("2026-01-01"), "2026-10-10"), NoticeStatus::Draft);
/// assert_eq!(status_of(true, Some("2026-10-10"), "2026-10-10"), NoticeStatus::Published);
/// assert_eq!(status_of(true, Some("2026-10-09"), "2026-10-10"), NoticeStatus::Expired);
/// ```
#[must_use]
pub fn status_of(published: bool, expires_on: Option<&str>, today: &str) -> NoticeStatus {
    if !published {
        return NoticeStatus::Draft;
    }
    match expires_on {
        Some(day) if day < today => NoticeStatus::Expired,
        _ => NoticeStatus::Published,
    }
}

/// Where one person stands on a notice that may ask for confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptState {
    /// Has not opened it.
    Waiting,
    /// Opened it.
    Read,
    /// Confirmed the words as they are now.
    Acknowledged,
    /// Confirmed an earlier version.
    Earlier,
}

impl ReceiptState {
    /// The word the wire uses.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Read => "read",
            Self::Acknowledged => "acknowledged",
            Self::Earlier => "earlier",
        }
    }

    /// Where it sorts in the list of who has read a notice: those who have not acted first.
    #[must_use]
    pub const fn order(self) -> u8 {
        match self {
            Self::Waiting => 0,
            Self::Earlier => 1,
            Self::Read => 2,
            Self::Acknowledged => 3,
        }
    }
}

/// What is kept of one person's reading of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceiptFacts {
    /// Whether they opened it.
    pub opened: bool,
    /// Whether they confirmed it.
    pub confirmed: bool,
    /// The revision they confirmed.
    pub acknowledged_revision: Option<i32>,
}

/// Where a person stands. Confirming counts only for the words as they are now: someone who
/// confirmed an earlier version is `Earlier`, and is asked again. A notice that does not ask for
/// confirmation has only waiting and read.
///
/// ```
/// use domain_institution::notices::{ReceiptFacts, ReceiptState, receipt_state};
///
/// assert_eq!(receipt_state(None, 1, true), ReceiptState::Waiting);
/// let read = ReceiptFacts { opened: true, confirmed: false, acknowledged_revision: None };
/// assert_eq!(receipt_state(Some(read), 1, true), ReceiptState::Read);
/// let old = ReceiptFacts { opened: true, confirmed: true, acknowledged_revision: Some(1) };
/// assert_eq!(receipt_state(Some(old), 2, true), ReceiptState::Earlier);
/// assert_eq!(receipt_state(Some(old), 1, true), ReceiptState::Acknowledged);
/// assert_eq!(receipt_state(Some(old), 2, false), ReceiptState::Read);
/// ```
#[must_use]
pub fn receipt_state(
    receipt: Option<ReceiptFacts>,
    revision: i32,
    requires_acknowledgement: bool,
) -> ReceiptState {
    let Some(facts) = receipt.filter(|r| r.opened || r.confirmed) else {
        return ReceiptState::Waiting;
    };
    if !requires_acknowledgement {
        return ReceiptState::Read;
    }
    if facts.confirmed {
        return if facts.acknowledged_revision.unwrap_or(0) >= revision {
            ReceiptState::Acknowledged
        } else {
            ReceiptState::Earlier
        };
    }
    ReceiptState::Read
}
