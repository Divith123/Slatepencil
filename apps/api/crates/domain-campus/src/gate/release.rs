//! The one decision a handover rests on: whether to hand a child over. A person who is barred is
//! never handed a child; anything not clearly in order is held for a supervisor, and the decision
//! is made here and nowhere else so the screens and the server cannot disagree.

use domain_core::{
    calendar::{Moment, covers_moment},
    text::is_js_space,
};
use serde::{Deserialize, Serialize};

use super::grants::{Claimant, PickupEffect, PickupGrant, bars_now, live, person_of, same_person};

/// The reasons a release is held for a supervisor.
pub const HOLD_REASONS: [&str; 7] = [
    "not_registered",
    "barred",
    "already_out",
    "pending_hold",
    "not_authorised",
    "outside_window",
    "id_not_checked",
];

/// Why a release was held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldReason {
    /// The child is no longer on the register.
    NotRegistered,
    /// The person is barred.
    Barred,
    /// The child was handed over already and has not come back.
    AlreadyOut,
    /// Another release for the child waits for a decision.
    PendingHold,
    /// Nobody authorised the person.
    NotAuthorised,
    /// The person is authorised, but not now.
    OutsideWindow,
    /// The officer did not check who they are.
    IdNotChecked,
}

impl HoldReason {
    /// The word stored and sent.
    ///
    /// ```
    /// use domain_campus::gate::HoldReason;
    ///
    /// assert_eq!(HoldReason::IdNotChecked.as_str(), "id_not_checked");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotRegistered => "not_registered",
            Self::Barred => "barred",
            Self::AlreadyOut => "already_out",
            Self::PendingHold => "pending_hold",
            Self::NotAuthorised => "not_authorised",
            Self::OutsideWindow => "outside_window",
            Self::IdNotChecked => "id_not_checked",
        }
    }

    /// Reads the stored word.
    ///
    /// ```
    /// use domain_campus::gate::HoldReason;
    ///
    /// assert_eq!(HoldReason::parse("barred"), Some(HoldReason::Barred));
    /// assert_eq!(HoldReason::parse("nope"), None);
    /// ```
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "not_registered" => Some(Self::NotRegistered),
            "barred" => Some(Self::Barred),
            "already_out" => Some(Self::AlreadyOut),
            "pending_hold" => Some(Self::PendingHold),
            "not_authorised" => Some(Self::NotAuthorised),
            "outside_window" => Some(Self::OutsideWindow),
            "id_not_checked" => Some(Self::IdNotChecked),
            _ => None,
        }
    }
}

/// What the officer is told, and what the supervisor reads, for each reason a release was held.
///
/// ```
/// use domain_campus::gate::{HoldReason, hold_message};
///
/// assert_eq!(
///     hold_message(HoldReason::Barred, "Ravi"),
///     "Ravi is not allowed to collect them."
/// );
/// ```
#[must_use]
pub fn hold_message(reason: HoldReason, who: &str) -> String {
    match reason {
        HoldReason::NotRegistered => "They are not on the register any more.".to_owned(),
        HoldReason::Barred => format!("{who} is not allowed to collect them."),
        HoldReason::AlreadyOut => {
            "They have already been released and have not come back.".to_owned()
        }
        HoldReason::PendingHold => {
            "Another release for them is already waiting for a decision.".to_owned()
        }
        HoldReason::NotAuthorised => format!("Nobody has authorised {who} to collect them."),
        HoldReason::OutsideWindow => format!("{who} is authorised, but not at this time."),
        HoldReason::IdNotChecked => format!("{who}'s identity was not checked."),
    }
}

/// What the officer asked for at the gate, and what is known about the child.
#[allow(clippy::struct_excessive_bools)] // four facts the rule reads, named as the legacy named them
#[derive(Debug, Clone, Copy)]
pub struct ReleaseAsk<'a> {
    /// Every permission of the child, withdrawn ones included.
    pub grants: &'a [PickupGrant],
    /// The permission the officer picked from the list of who may collect, or none for someone
    /// else.
    pub grant_id: Option<&'a str>,
    /// The name given when no permission was picked.
    pub name: &'a str,
    /// Whether the officer checked who is collecting.
    pub id_checked: bool,
    /// The child is still on the register.
    pub registered: bool,
    /// The child was released today and has not come back.
    pub already_out: bool,
    /// Another release for the child is waiting for a supervisor.
    pub hold_open: bool,
    /// When.
    pub now: &'a Moment,
}

/// What the rule decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseDecision {
    /// Hand the child over, under this permission, to this person.
    Release {
        /// The permission that holds.
        grant_id: String,
        /// Who collects.
        who: String,
    },
    /// Do not hand the child over; a supervisor decides.
    Hold {
        /// Why.
        reason: HoldReason,
        /// Who asked.
        who: String,
    },
}

/// Decides a release at the gate. A child is only handed over when every check passes, and a
/// person who is barred is never released to, whatever else is true. Anything that is not clearly
/// in order is a hold for a supervisor to decide: never a release, and never a quiet refusal.
///
/// Who is collecting is settled first. A permission picked from the list stands for its own person
/// and the name typed beside it is not read, so one person's permission cannot be used for someone
/// else; a name typed with no permission is matched against the permissions by name. Then the
/// question is whether any permission that person holds applies at this moment, since someone may
/// hold one for weekdays and another for a single Saturday.
///
/// ```
/// use domain_campus::gate::{HoldReason, ReleaseAsk, ReleaseDecision, decide_release};
/// use domain_core::calendar::Moment;
///
/// let now = Moment::new("2026-11-06", "10:00");
/// let ask = ReleaseAsk {
///     grants: &[], grant_id: None, name: "Stranger", id_checked: true, registered: true,
///     already_out: false, hold_open: false, now: &now,
/// };
/// assert_eq!(
///     decide_release(&ask),
///     ReleaseDecision::Hold { reason: HoldReason::NotAuthorised, who: "Stranger".into() }
/// );
/// ```
#[must_use]
pub fn decide_release(ask: &ReleaseAsk<'_>) -> ReleaseDecision {
    let picked = ask
        .grant_id
        .and_then(|id| ask.grants.iter().find(|g| g.id == id));
    let claimant = picked.map_or(
        Claimant {
            name: ask.name,
            guardian_id: None,
        },
        person_of,
    );
    let named = claimant.name.trim_matches(is_js_space);
    let who = if named.is_empty() {
        "That person"
    } else {
        named
    }
    .to_owned();
    let hold = |reason| ReleaseDecision::Hold {
        reason,
        who: who.clone(),
    };

    if !ask.registered {
        return hold(HoldReason::NotRegistered);
    }
    if bars_now(ask.grants, ask.now)
        .iter()
        .any(|bar| same_person(&person_of(bar), &claimant))
    {
        return hold(HoldReason::Barred);
    }
    if ask.already_out {
        return hold(HoldReason::AlreadyOut);
    }
    if ask.hold_open {
        return hold(HoldReason::PendingHold);
    }
    if ask.grant_id.is_some() && picked.is_none_or(|g| !live(g) || g.effect != PickupEffect::Allow)
    {
        return hold(HoldReason::NotAuthorised);
    }
    let theirs: Vec<&PickupGrant> = ask
        .grants
        .iter()
        .filter(|g| {
            live(g) && g.effect == PickupEffect::Allow && same_person(&person_of(g), &claimant)
        })
        .collect();
    let Some(holding) = theirs.iter().find(|g| covers_moment(&g.window, ask.now)) else {
        return hold(if theirs.is_empty() {
            HoldReason::NotAuthorised
        } else {
            HoldReason::OutsideWindow
        });
    };
    if !ask.id_checked {
        return hold(HoldReason::IdNotChecked);
    }
    ReleaseDecision::Release {
        grant_id: holding.id.clone(),
        who,
    }
}
