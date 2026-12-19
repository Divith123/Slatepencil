//! What an ID card is: who holds it, how long it is good for, and why one is withdrawn.
//!
//! A card is a credential of its own, apart from the holder's login and role: what a card opens is
//! decided by the zones given to it, and a login never opens a door.

use domain_core::calendar::{add_days, is_day};

/// The limits cards keep to.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The longest a template's or zone's name may be.
    pub name_max: usize,
    /// The longest the line at the foot of a card may be.
    pub footer_max: usize,
    /// The longest a note may be.
    pub note_max: usize,
    /// The most zones one card can open.
    pub zones_max: usize,
    /// The most months a card can be issued for.
    pub max_months: i64,
    /// The fewest letters a search for a holder may start from, so the register cannot be browsed.
    pub lookup_min: usize,
    /// The most holders a search answers with.
    pub lookup_max: i64,
}

/// The limits cards keep to.
pub const CARD_LIMITS: Limits = Limits {
    name_max: 80,
    footer_max: 120,
    note_max: 200,
    zones_max: 40,
    max_months: 60,
    lookup_min: 2,
    lookup_max: 8,
};

/// Whose a card is. Students and staff carry cards; a visitor has a pass at the gate instead.
pub const HOLDER_KINDS: [&str; 2] = ["student", "staff"];

/// Why a card was withdrawn. Every one but `other` says enough on its own.
pub const REVOKE_REASONS: [&str; 6] = ["lost", "stolen", "damaged", "left", "replaced", "other"];

/// The colours a card template may take, so a student's card and a staff card tell apart at a
/// glance.
pub const CARD_ACCENTS: [&str; 7] = ["sky", "green", "amber", "orange", "pink", "purple", "gray"];

/// The kinds of line the cards' log can hold.
pub const CARD_EVENT_KINDS: [&str; 9] = [
    "card.issued",
    "card.replaced",
    "card.revoked",
    "card.access",
    "card.printed",
    "template.saved",
    "template.retired",
    "zone.saved",
    "zone.retired",
];

/// The number printed on a card: `ID-000042`.
///
/// ```
/// use domain_campus::cards::card_label;
///
/// assert_eq!(card_label(42), "ID-000042");
/// assert_eq!(card_label(1_234_567), "ID-1234567");
/// ```
#[must_use]
pub fn card_label(number: i64) -> String {
    format!("ID-{number:06}")
}

/// `(year, month, day)` of a real day.
fn parts(day: &str) -> Option<(i64, i64, i64)> {
    if !is_day(day) {
        return None;
    }
    let mut it = day.split('-').map(|p| p.parse::<i64>().ok());
    Some((it.next()??, it.next()??, it.next()??))
}

/// How many days a month has, counted the way `Date.UTC` does: years 0 to 99 mean 1900 to 1999.
fn days_in_month_js(year: i64, month: i64) -> i64 {
    let year = if (0..=99).contains(&year) {
        1900 + year
    } else {
        year
    };
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The day a number of months after another, held to the last day of a shorter month: 31 Jan + 1
/// is 28 Feb. `None` when `day` is not a real day or the result is past year 9999.
///
/// ```
/// use domain_campus::cards::add_months;
///
/// assert_eq!(add_months("2026-01-31", 1).as_deref(), Some("2026-02-28"));
/// assert_eq!(add_months("2028-01-31", 1).as_deref(), Some("2028-02-29"));
/// assert_eq!(add_months("2026-11-05", 12).as_deref(), Some("2027-11-05"));
/// assert_eq!(add_months("9999-12-05", 1), None);
/// ```
#[must_use]
pub fn add_months(day: &str, months: i64) -> Option<String> {
    let (year, month, date) = parts(day)?;
    let index = year * 12 + (month - 1) + months;
    let target_year = index.div_euclid(12);
    let target_month = index.rem_euclid(12) + 1;
    if !(0..=9999).contains(&target_year) {
        return None;
    }
    let last = days_in_month_js(target_year, target_month);
    Some(format!(
        "{target_year:04}-{target_month:02}-{:02}",
        date.min(last)
    ))
}

/// The last day a card issued from a day for a number of months is good: one month from the 5th
/// ends on the 4th. `None` when the result would pass year 9999.
///
/// # Differs from the legacy
///
/// Past year 9999 the legacy threw a `RangeError` (a 500 from the issue route). Here that is `None`.
///
/// ```
/// use domain_campus::cards::last_day_of_card;
///
/// assert_eq!(last_day_of_card("2026-11-05", 1).as_deref(), Some("2026-12-04"));
/// assert_eq!(last_day_of_card("2026-01-01", 12).as_deref(), Some("2026-12-31"));
/// ```
#[must_use]
pub fn last_day_of_card(from: &str, months: i64) -> Option<String> {
    add_days(&add_months(from, months)?, -1)
}

/// Why a card cannot be issued for these dates, or `None`.
///
/// ```
/// use domain_campus::cards::validity_problem;
///
/// assert_eq!(validity_problem("2026-13-01", 12).as_deref(), Some("Choose the first day of the card."));
/// assert_eq!(validity_problem("2026-11-05", 61).as_deref(), Some("A card is good for between 1 and 60 months."));
/// assert_eq!(validity_problem("2026-11-05", 12), None);
/// ```
#[must_use]
pub fn validity_problem(from: &str, months: i64) -> Option<String> {
    if !is_day(from) {
        return Some("Choose the first day of the card.".to_owned());
    }
    if !(1..=CARD_LIMITS.max_months).contains(&months) {
        return Some(format!(
            "A card is good for between 1 and {} months.",
            CARD_LIMITS.max_months
        ));
    }
    None
}

/// Where a card stands on a day, for a list: still to start, good, past its last day, or withdrawn.
///
/// ```
/// use domain_campus::cards::card_state;
///
/// assert_eq!(card_state("active", "2026-11-01", "2026-11-30", "2026-10-31"), "upcoming");
/// assert_eq!(card_state("active", "2026-11-01", "2026-11-30", "2026-11-30"), "active");
/// assert_eq!(card_state("active", "2026-11-01", "2026-11-30", "2026-12-01"), "expired");
/// assert_eq!(card_state("revoked", "2026-11-01", "2026-11-30", "2026-11-05"), "revoked");
/// ```
#[must_use]
pub fn card_state(status: &str, valid_from: &str, valid_until: &str, today: &str) -> &'static str {
    if status == "revoked" {
        "revoked"
    } else if today < valid_from {
        "upcoming"
    } else if today > valid_until {
        "expired"
    } else {
        "active"
    }
}
