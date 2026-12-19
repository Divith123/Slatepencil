//! The permissions the cards' routes ask for.

use crate::extract::access::Policy;

macro_rules! permission {
    ($(#[$doc:meta])* $name:ident, $permission:literal) => {
        $(#[$doc])*
        pub(super) struct $name;
        impl Policy for $name {
            const ANY_OF: &'static [&'static str] = &[$permission];
        }
    };
}

permission!(
    /// `cards.view`: reading the cards, their holders, templates, zones and log.
    CardsView,
    "cards.view"
);
permission!(
    /// `cards.edit`: issuing, replacing, withdrawing and printing cards, and setting them up.
    CardsEdit,
    "cards.edit"
);
permission!(
    /// `scans.view`: reading what was scanned.
    ScansView,
    "scans.view"
);
permission!(
    /// `scans.edit`: scanning a card at a door.
    ScansEdit,
    "scans.edit"
);
