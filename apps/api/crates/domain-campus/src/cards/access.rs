//! Whether a card opens a door, decided in one place for the scanner and for the tests.
//!
//! A card that has been withdrawn opens nothing, whatever is printed on it and however many times
//! its code has been seen before: the answer is worked out afresh on every scan from the card as it
//! is now.

use domain_core::calendar::{Moment, TimeWindow, covers_moment};

/// Why a card did not open a door, in the order they are looked at.
pub const DENIAL_REASONS: [&str; 8] = [
    "unknown",
    "revoked",
    "holder_gone",
    "not_yet_valid",
    "expired",
    "zone_closed",
    "no_access",
    "outside_hours",
];

/// What to tell the person at the door when a card opens it.
pub const GRANTED_MESSAGE: &str = "Welcome.";

/// What the card is, as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFacts {
    /// `active` or `revoked`.
    pub revoked: bool,
    /// First day it is good.
    pub valid_from: String,
    /// Last day it is good.
    pub valid_until: String,
    /// Whether the person it belongs to is still at the institution.
    pub holder_active: bool,
}

/// Whether a card opens a door: `None` when it does, else why not.
///
/// `card` is `None` when the code is not one of ours or names no card. `zone_open` is `None` when
/// the zone is not there, and `Some(false)` when it has been closed to cards. `window` is `None`
/// when the card has not been given this zone; an empty limit within it does not limit.
///
/// ```
/// use domain_campus::cards::{decide_access, CardFacts};
/// use domain_core::calendar::{Moment, TimeWindow};
///
/// let card = CardFacts { revoked: false, valid_from: "2026-01-01".into(), valid_until: "2026-12-31".into(), holder_active: true };
/// let now = Moment::new("2026-11-06", "09:00");
/// assert_eq!(decide_access(Some(&card), Some(true), Some(&TimeWindow::default()), &now), None);
/// assert_eq!(decide_access(None, Some(true), None, &now), Some("unknown"));
/// assert_eq!(decide_access(Some(&card), Some(true), None, &now), Some("no_access"));
/// ```
#[must_use]
pub fn decide_access(
    card: Option<&CardFacts>,
    zone_open: Option<bool>,
    window: Option<&TimeWindow>,
    now: &Moment,
) -> Option<&'static str> {
    let Some(card) = card else {
        return Some("unknown");
    };
    if card.revoked {
        return Some("revoked");
    }
    if !card.holder_active {
        return Some("holder_gone");
    }
    if now.day < card.valid_from {
        return Some("not_yet_valid");
    }
    if now.day > card.valid_until {
        return Some("expired");
    }
    if zone_open != Some(true) {
        return Some("zone_closed");
    }
    let Some(window) = window else {
        return Some("no_access");
    };
    if !covers_moment(window, now) {
        return Some("outside_hours");
    }
    None
}

/// What to tell the person at the door, in a sentence. `revoked` is the reason a withdrawn card was
/// withdrawn, if known.
///
/// ```
/// use domain_campus::cards::denial_message;
///
/// assert_eq!(denial_message("expired", None), "This card has expired.");
/// assert_eq!(denial_message("revoked", Some("lost")), "This card was reported lost.");
/// assert_eq!(denial_message("revoked", None), "This card was withdrawn.");
/// ```
#[must_use]
pub fn denial_message(reason: &str, revoked: Option<&str>) -> &'static str {
    match reason {
        "revoked" => match revoked.unwrap_or("other") {
            "lost" => "This card was reported lost.",
            "stolen" => "This card was reported stolen.",
            "damaged" => "This card was withdrawn after it was damaged.",
            "left" => "This card was withdrawn when they left.",
            "replaced" => "A newer card has replaced this one.",
            _ => "This card was withdrawn.",
        },
        "holder_gone" => "They are no longer here, so the card opens nothing.",
        "not_yet_valid" => "This card is not valid yet.",
        "expired" => "This card has expired.",
        "zone_closed" => "This door is closed to cards.",
        "no_access" => "This card does not open this door.",
        "outside_hours" => "This card does not open this door at this time.",
        _ => "This is not one of our cards.",
    }
}
