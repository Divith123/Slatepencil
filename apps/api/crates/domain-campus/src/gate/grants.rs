//! Who may collect a child: what a permission says, who is the same person as whom, and who is
//! barred or authorised at a moment.

use std::sync::LazyLock;

use domain_core::{
    calendar::{Moment, TimeWindow, covers_moment},
    text::collapse_spaces,
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

/// The two effects a pickup permission can have.
pub const PICKUP_EFFECTS: [&str; 2] = ["allow", "deny"];

/// What a pickup permission says: this person may collect the child, or must not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PickupEffect {
    /// The person may collect the child.
    Allow,
    /// The person is barred from collecting the child.
    Deny,
}

impl PickupEffect {
    /// The word stored and sent.
    ///
    /// ```
    /// use domain_campus::gate::PickupEffect;
    ///
    /// assert_eq!(PickupEffect::Deny.as_str(), "deny");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }

    /// Reads the stored word.
    ///
    /// ```
    /// use domain_campus::gate::PickupEffect;
    ///
    /// assert_eq!(PickupEffect::parse("allow"), Some(PickupEffect::Allow));
    /// assert_eq!(PickupEffect::parse("maybe"), None);
    /// ```
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "allow" => Some(Self::Allow),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

/// A pickup permission as the release rule reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickupGrant {
    /// The permission.
    pub id: String,
    /// Whether it allows or bars.
    pub effect: PickupEffect,
    /// The person it names.
    pub person_name: String,
    /// The guardian record the person was picked from, when they were.
    pub guardian_id: Option<String>,
    /// Withdrawn by someone with the authority; a withdrawn permission counts for nothing.
    pub revoked: bool,
    /// When it holds.
    #[serde(flatten)]
    pub window: TimeWindow,
}

/// Who is at the gate: a name, and the guardian record when it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Claimant<'a> {
    /// The name.
    pub name: &'a str,
    /// The guardian record, if the person was picked from the child's guardians.
    pub guardian_id: Option<&'a str>,
}

/// Every character a name keeps: letters, numbers and the spaces JavaScript calls `\s`.
static NOT_NAME: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"[^\p{L}\p{N}\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}",
        r"\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]"
    ))
    .ok()
});

/// A name as it is compared: letters and numbers only, in their lower case, one space between
/// words.
///
/// # Differs from the legacy
///
/// Nothing is meant to. Unicode data comes from this crate's tables and the Unicode version of the
/// regular-expression library, which may be newer or older than the JavaScript runtime's for
/// characters assigned in the last release.
///
/// ```
/// use domain_campus::gate::name_key;
///
/// assert_eq!(name_key("  Meena   O'NAIR! "), "meena onair");
/// assert_eq!(name_key("ＭＥＥＮＡ"), "meena");
/// ```
#[must_use]
pub fn name_key(name: &str) -> String {
    let folded: String = name.nfkc().collect::<String>().to_lowercase();
    let kept = match NOT_NAME.as_ref() {
        Some(unwanted) => unwanted.replace_all(&folded, "").into_owned(),
        None => folded,
    };
    collapse_spaces(&kept)
}

/// Whether two records name the same person: the same guardian record, or the same name.
///
/// ```
/// use domain_campus::gate::{Claimant, same_person};
///
/// let a = Claimant { name: "Meena Nair", guardian_id: Some("g1") };
/// let b = Claimant { name: "Someone Else", guardian_id: Some("g1") };
/// let c = Claimant { name: "meena  NAIR", guardian_id: None };
/// assert!(same_person(&a, &b));
/// assert!(same_person(&a, &c));
/// assert!(!same_person(&b, &c));
/// ```
#[must_use]
pub fn same_person(a: &Claimant<'_>, b: &Claimant<'_>) -> bool {
    if let (Some(left), Some(right)) = (a.guardian_id, b.guardian_id)
        && left == right
    {
        return true;
    }
    let left = name_key(a.name);
    !left.is_empty() && left == name_key(b.name)
}

pub(super) fn person_of(grant: &PickupGrant) -> Claimant<'_> {
    Claimant {
        name: &grant.person_name,
        guardian_id: grant.guardian_id.as_deref(),
    }
}

pub(super) const fn live(grant: &PickupGrant) -> bool {
    !grant.revoked
}

/// The permissions that bar someone at this moment.
///
/// ```
/// use domain_campus::gate::{PickupEffect, PickupGrant, bars_now};
/// use domain_core::calendar::{Moment, TimeWindow};
///
/// let bar = PickupGrant {
///     id: "b".into(), effect: PickupEffect::Deny, person_name: "X".into(),
///     guardian_id: None, revoked: false, window: TimeWindow::default(),
/// };
/// let now = Moment::new("2026-11-06", "10:00");
/// assert_eq!(bars_now(&[bar.clone()], &now).len(), 1);
/// let lifted = PickupGrant { revoked: true, ..bar };
/// assert!(bars_now(&[lifted], &now).is_empty());
/// ```
#[must_use]
pub fn bars_now<'a>(grants: &'a [PickupGrant], now: &Moment) -> Vec<&'a PickupGrant> {
    grants
        .iter()
        .filter(|g| live(g) && g.effect == PickupEffect::Deny && covers_moment(&g.window, now))
        .collect()
}

/// Who may collect the child at this moment: the people with a permission that holds now, less
/// anyone a bar holds against now. Barring someone wins over every permission they hold.
///
/// ```
/// use domain_campus::gate::{PickupEffect, PickupGrant, authorised_now};
/// use domain_core::calendar::{Moment, TimeWindow};
///
/// let grant = |id: &str, effect, name: &str| PickupGrant {
///     id: id.into(), effect, person_name: name.into(), guardian_id: None, revoked: false,
///     window: TimeWindow::default(),
/// };
/// let grants = [grant("a", PickupEffect::Allow, "Meena"), grant("b", PickupEffect::Deny, "meena")];
/// assert!(authorised_now(&grants, &Moment::new("2026-11-06", "10:00")).is_empty());
/// ```
#[must_use]
pub fn authorised_now<'a>(grants: &'a [PickupGrant], now: &Moment) -> Vec<&'a PickupGrant> {
    let bars = bars_now(grants, now);
    grants
        .iter()
        .filter(|g| {
            live(g)
                && g.effect == PickupEffect::Allow
                && covers_moment(&g.window, now)
                && !bars
                    .iter()
                    .any(|bar| same_person(&person_of(bar), &person_of(g)))
        })
        .collect()
}
