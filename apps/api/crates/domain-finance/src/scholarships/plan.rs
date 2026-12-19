//! What an award takes off a student's charges, worked out from plain data so the rules can be
//! tested without a database. The invariant: no scholarship or concession applies twice to the same
//! fee line.

use std::cmp::Ordering;

use domain_core::{names::compare_names, text::is_js_space};
use serde::{Deserialize, Serialize};

/// What a scheme gives: a share of each charge or a fixed sum over all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Hundredths of a percent of each charge.
    Percent,
    /// A sum in minor units, spent over the charges in the order they fall due.
    Fixed,
}

/// The terms of a scheme that decide which charges an award touches and by how much.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanScheme {
    /// Share or fixed sum.
    pub kind: Kind,
    /// Hundredths of a percent for a share, minor units for a fixed sum.
    pub value: i64,
    /// Lower case; empty means any charge.
    pub charge_names: Vec<String>,
    /// First day it covers, `YYYY-MM-DD`.
    pub valid_from: String,
    /// Last day it covers, `YYYY-MM-DD`.
    pub valid_to: String,
}

/// A charge as the plan sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanCharge {
    /// The charge.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// `YYYY-MM-DD`.
    pub due_date: String,
    /// Before any discount.
    pub amount: i64,
    /// The concession it already carries.
    pub discount: i64,
    /// What has been paid against it.
    pub paid: i64,
    /// A scholarship already takes money off this charge.
    pub covered: bool,
}

/// Money to take off one charge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedAdjustment {
    /// The charge.
    pub charge_id: String,
    /// Its name.
    pub charge_name: String,
    /// When it falls due.
    pub charge_due_date: String,
    /// Minor units to take off.
    pub amount: i64,
}

/// A charge the award could not touch because it already carries a concession of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedCharge {
    /// The charge.
    pub charge_id: String,
    /// Its name.
    pub charge_name: String,
    /// When it falls due.
    pub charge_due_date: String,
    /// The concession it carries.
    pub concession: i64,
}

/// What is left to give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanLimits {
    /// What a fixed award still has to give; `None` for a share.
    pub allowance: Option<i64>,
    /// What the scheme's budget has left; `None` for no limit.
    pub room: Option<i64>,
}

/// Which charges an award touches and which it leaves alone for a concession.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    /// Money to take off, in the order the charges fall due.
    pub planned: Vec<PlannedAdjustment>,
    /// Charges that carry a concession of their own.
    pub skipped: Vec<SkippedCharge>,
}

/// What a charge still owes: its amount, less its discount, less what has been paid.
const fn balance_of(charge: &PlanCharge) -> i64 {
    charge.amount - charge.discount - charge.paid
}

/// The legacy sorted names with `localeCompare`: case and accents break ties (lower case first),
/// and digits are compared one at a time. [`compare_names`] reads digit runs as numbers, so each
/// digit is followed by a zero-width mark that ends its run.
fn name_order(a: &str, b: &str) -> Ordering {
    fn spaced(text: &str) -> String {
        text.chars()
            .flat_map(|c| {
                let mark = c.is_ascii_digit().then_some('\u{200b}');
                std::iter::once(c).chain(mark)
            })
            .collect()
    }
    compare_names(&spaced(a), &spaced(b)).then_with(|| {
        // Equal ignoring case: the lower-case spelling comes first, as ICU orders them.
        a.chars()
            .zip(b.chars())
            .find(|(x, y)| x != y)
            .map_or(Ordering::Equal, |(x, y)| {
                y.is_lowercase().cmp(&x.is_lowercase())
            })
    })
}

/// Which charges an award touches and by how much. Charges are taken in the order they fall due.
/// A charge outside the days or the names of the scheme is left alone, and so is one that is paid
/// up or that a scholarship already covers. A charge that carries a concession of its own is not
/// touched either, and is reported: whoever holds the award decides which of the two stands. Never
/// more than a charge still owes is taken off, so no payment ever becomes a credit.
///
/// # Differs from the legacy
///
/// A share is `floor(amount * value / 10_000)`. The legacy multiplied in floating point, which loses
/// the last digit once `amount * value` passes 2^53 (an amount above about 9 x 10^11 at a full
/// share); here the product is exact.
///
/// ```
/// use domain_finance::scholarships::{plan_adjustments, Kind, PlanCharge, PlanLimits, PlanScheme};
///
/// let scheme = PlanScheme {
///     kind: Kind::Percent,
///     value: 5_000,
///     charge_names: vec![],
///     valid_from: "2026-01-01".into(),
///     valid_to: "2026-12-31".into(),
/// };
/// let charge = PlanCharge {
///     id: "c1".into(), name: "Tuition".into(), due_date: "2026-04-01".into(),
///     amount: 1_000, discount: 0, paid: 0, covered: false,
/// };
/// let plan = plan_adjustments(&scheme, &[charge], PlanLimits { allowance: None, room: None });
/// assert_eq!(plan.planned[0].amount, 500);
/// ```
#[must_use]
pub fn plan_adjustments(scheme: &PlanScheme, charges: &[PlanCharge], limits: PlanLimits) -> Plan {
    let mut ordered: Vec<&PlanCharge> = charges.iter().collect();
    ordered.sort_by(|a, b| {
        a.due_date
            .cmp(&b.due_date)
            .then_with(|| name_order(&a.name, &b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut plan = Plan {
        planned: Vec::new(),
        skipped: Vec::new(),
    };
    let (mut allowance, mut room) = (limits.allowance, limits.room);
    for charge in ordered {
        if charge.covered
            || charge.due_date < scheme.valid_from
            || charge.due_date > scheme.valid_to
        {
            continue;
        }
        let name = charge.name.trim_matches(is_js_space).to_lowercase();
        if !scheme.charge_names.is_empty() && !scheme.charge_names.contains(&name) {
            continue;
        }
        let balance = balance_of(charge);
        if balance <= 0 {
            continue;
        }
        if charge.discount > 0 {
            plan.skipped.push(SkippedCharge {
                charge_id: charge.id.clone(),
                charge_name: charge.name.clone(),
                charge_due_date: charge.due_date.clone(),
                concession: charge.discount,
            });
            continue;
        }
        let mut amount = match scheme.kind {
            Kind::Percent => share_of(charge.amount, scheme.value),
            Kind::Fixed => allowance.unwrap_or(0),
        };
        amount = amount.min(balance);
        if let Some(left) = room {
            amount = amount.min(left);
        }
        if amount <= 0 {
            continue;
        }
        plan.planned.push(PlannedAdjustment {
            charge_id: charge.id.clone(),
            charge_name: charge.name.clone(),
            charge_due_date: charge.due_date.clone(),
            amount,
        });
        allowance = allowance.map(|left| left - amount);
        room = room.map(|left| left - amount);
    }
    plan
}

/// `floor(amount * basis_points / 10_000)` without losing a digit.
fn share_of(amount: i64, basis_points: i64) -> i64 {
    let product = i128::from(amount) * i128::from(basis_points);
    i64::try_from(product.div_euclid(10_000)).unwrap_or(i64::MAX)
}

/// Whether `decider_id` may approve or decline an application `raised_by_id` made. An application
/// with no named maker, which happens when the member has since left, has nobody to bar.
///
/// ```
/// use domain_finance::scholarships::may_decide_award;
///
/// assert!(!may_decide_award(Some("m1"), "m1"));
/// assert!(may_decide_award(Some("m1"), "m2"));
/// assert!(may_decide_award(None, "m1"));
/// ```
#[must_use]
pub fn may_decide_award(raised_by_id: Option<&str>, decider_id: &str) -> bool {
    raised_by_id != Some(decider_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scheme(kind: Kind, value: i64) -> PlanScheme {
        PlanScheme {
            kind,
            value,
            charge_names: vec![],
            valid_from: "2026-01-01".into(),
            valid_to: "2026-12-31".into(),
        }
    }

    fn charge(id: &str, name: &str, due: &str, amount: i64) -> PlanCharge {
        PlanCharge {
            id: id.into(),
            name: name.into(),
            due_date: due.into(),
            amount,
            discount: 0,
            paid: 0,
            covered: false,
        }
    }

    const FREE: PlanLimits = PlanLimits {
        allowance: None,
        room: None,
    };

    fn amounts(plan: &Plan) -> Vec<(&str, i64)> {
        plan.planned
            .iter()
            .map(|p| (p.charge_id.as_str(), p.amount))
            .collect()
    }

    #[test]
    fn a_share_is_floored_and_never_more_than_is_owed() {
        let mut part_paid = charge("b", "Bus", "2026-05-01", 1_000);
        part_paid.paid = 800;
        let plan = plan_adjustments(
            &scheme(Kind::Percent, 3_333),
            &[charge("a", "Tuition", "2026-04-01", 1_000), part_paid],
            FREE,
        );
        assert_eq!(amounts(&plan), [("a", 333), ("b", 200)]);
    }

    #[test]
    fn a_fixed_sum_is_spent_in_the_order_charges_fall_due() {
        let plan = plan_adjustments(
            &scheme(Kind::Fixed, 1_500),
            &[
                charge("late", "Tuition", "2026-06-01", 1_000),
                charge("early", "Tuition", "2026-02-01", 1_000),
            ],
            PlanLimits {
                allowance: Some(1_500),
                room: None,
            },
        );
        assert_eq!(amounts(&plan), [("early", 1_000), ("late", 500)]);
    }

    #[test]
    fn the_budget_caps_what_is_taken() {
        let plan = plan_adjustments(
            &scheme(Kind::Percent, 10_000),
            &[
                charge("a", "A", "2026-02-01", 1_000),
                charge("b", "B", "2026-03-01", 1_000),
            ],
            PlanLimits {
                allowance: None,
                room: Some(1_200),
            },
        );
        assert_eq!(amounts(&plan), [("a", 1_000), ("b", 200)]);
    }

    #[test]
    fn covered_out_of_window_unnamed_and_paid_charges_are_left_alone() {
        let mut covered = charge("covered", "Tuition", "2026-02-01", 100);
        covered.covered = true;
        let mut paid = charge("paid", "Tuition", "2026-02-01", 100);
        paid.paid = 100;
        let mut named = scheme(Kind::Percent, 10_000);
        named.charge_names = vec!["tuition".into()];
        let plan = plan_adjustments(
            &named,
            &[
                covered,
                paid,
                charge("early", "Tuition", "2025-12-31", 100),
                charge("late", "Tuition", "2027-01-01", 100),
                charge("other", "Bus", "2026-02-01", 100),
                charge("fits", "  TUITION ", "2026-02-01", 100),
            ],
            FREE,
        );
        assert_eq!(amounts(&plan), [("fits", 100)]);
        assert_eq!(plan.skipped, Vec::<SkippedCharge>::new());
    }

    #[test]
    fn a_charge_with_its_own_concession_is_reported_not_touched() {
        let mut conceded = charge("c", "Tuition", "2026-02-01", 1_000);
        conceded.discount = 100;
        let plan = plan_adjustments(&scheme(Kind::Percent, 5_000), &[conceded], FREE);
        assert_eq!(plan.planned, Vec::<PlannedAdjustment>::new());
        assert_eq!(plan.skipped[0].concession, 100);
    }

    #[test]
    fn the_share_is_exact_past_two_to_the_fifty_third() {
        assert_eq!(share_of(1_000_000_000_000, 10_000), 1_000_000_000_000);
        assert_eq!(share_of(999_999_999_999, 9_999), 999_899_999_999);
    }

    #[test]
    fn names_tie_break_like_the_legacy_collation() {
        assert_eq!(name_order("a", "A"), Ordering::Less);
        assert_eq!(name_order("Fee 10", "Fee 2"), Ordering::Less);
        assert_eq!(name_order("Bus", "tuition"), Ordering::Less);
        assert_eq!(name_order("x", "x"), Ordering::Equal);
    }

    #[test]
    fn nobody_decides_their_own_application() {
        assert!(!may_decide_award(Some("m"), "m"));
        assert!(may_decide_award(Some("m"), "n") && may_decide_award(None, "m"));
    }
}
