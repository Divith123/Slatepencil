//! What an order costs once meal plans are taken into account, and the rules for a meal plan's dates.
//!
//! A plan covers one portion of one meal slot a day, so a student who has paid for lunch is not
//! charged for it again at the counter, and cannot be handed a second free one.

use domain_core::calendar::{days_between, is_day, on_weekdays};

use super::ledger::CANTEEN_LIMITS;

/// One dish on an order, priced at the moment it was sold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderLine {
    /// The dish.
    pub item_id: String,
    /// Its name now.
    pub name: String,
    /// The meal it is served at.
    pub slot: String,
    /// Its price now, in minor units.
    pub unit_price: i64,
    /// How many portions.
    pub qty: i64,
    /// Whether a meal plan can cover this dish.
    pub plan_meal: bool,
}

/// A plan that is running for a student on a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    /// The student's enrolment in the plan.
    pub enrolment_id: String,
    /// The meal it covers.
    pub slot: String,
    /// First day it holds.
    pub from_day: String,
    /// Last day it holds.
    pub to_day: String,
    /// The weekdays it holds on; none means every day.
    pub weekdays: Option<i64>,
}

/// An order line with what the plan paid for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricedLine {
    /// The line as ordered.
    pub line: OrderLine,
    /// Portions the plan paid for: none, or one.
    pub covered_qty: i64,
    /// The enrolment that paid for the portion.
    pub enrolment_id: Option<String>,
    /// What the line costs after the plan: the unit price of every portion it did not cover.
    pub line_total: i64,
}

/// A priced order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricedOrder {
    /// The lines in the order given.
    pub lines: Vec<PricedLine>,
    /// What the wallet is charged.
    pub total: i64,
    /// The slots a plan covered in this order, so they can be marked as used for the day.
    pub covered_slots: Vec<String>,
}

/// Whether a plan is in force on a day.
///
/// ```
/// use domain_campus::canteen::{covers_day, Cover};
///
/// let cover = Cover {
///     enrolment_id: "e".into(), slot: "lunch".into(),
///     from_day: "2026-11-01".into(), to_day: "2026-11-30".into(), weekdays: Some(1 << 5),
/// };
/// assert!(covers_day(&cover, "2026-11-06")); // a Friday
/// assert!(!covers_day(&cover, "2026-11-07"));
/// ```
#[must_use]
pub fn covers_day(cover: &Cover, day: &str) -> bool {
    day >= cover.from_day.as_str()
        && day <= cover.to_day.as_str()
        && on_weekdays(cover.weekdays, day)
}

/// Why an order cannot be taken at all, or `None`. A dish appears once, with a quantity, so the
/// same dish cannot be split over two lines to be covered twice. Each line is a dish and a quantity.
///
/// ```
/// use domain_campus::canteen::order_problem;
///
/// assert_eq!(order_problem(&[]), Some("Add something to the order.".to_owned()));
/// assert_eq!(order_problem(&[("a", 1), ("a", 2)]).as_deref(), Some("Each dish goes on the order once; change its quantity instead."));
/// assert_eq!(order_problem(&[("a", 21)]).as_deref(), Some("Order between 1 and 20 of a dish."));
/// assert_eq!(order_problem(&[("a", 2), ("b", 1)]), None);
/// ```
#[must_use]
pub fn order_problem(lines: &[(&str, i64)]) -> Option<String> {
    if lines.is_empty() {
        return Some("Add something to the order.".to_owned());
    }
    if lines.len() > CANTEEN_LIMITS.max_lines {
        return Some(format!(
            "An order holds at most {} different dishes.",
            CANTEEN_LIMITS.max_lines
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for (item_id, qty) in lines {
        if *qty < 1 || *qty > CANTEEN_LIMITS.max_qty {
            return Some(format!(
                "Order between 1 and {} of a dish.",
                CANTEEN_LIMITS.max_qty
            ));
        }
        if !seen.insert(*item_id) {
            return Some(
                "Each dish goes on the order once; change its quantity instead.".to_owned(),
            );
        }
    }
    None
}

/// Prices an order. For each slot a plan covers on this day, and which has not been used yet today,
/// the first plan dish in the order in that slot has one portion paid for. `used_slots` are the
/// slots an earlier order today already used.
///
/// ```
/// use domain_campus::canteen::{price_lines, Cover, OrderLine};
///
/// let dal = OrderLine {
///     item_id: "d".into(), name: "Dal".into(), slot: "lunch".into(),
///     unit_price: 800, qty: 2, plan_meal: true,
/// };
/// let plan = Cover {
///     enrolment_id: "e".into(), slot: "lunch".into(),
///     from_day: "2026-11-01".into(), to_day: "2026-11-30".into(), weekdays: None,
/// };
/// let priced = price_lines(&[dal.clone()], &[plan.clone()], "2026-11-06", &[]);
/// assert_eq!((priced.total, priced.covered_slots.len()), (800, 1));
/// let again = price_lines(&[dal], &[plan], "2026-11-06", &["lunch".to_owned()]);
/// assert_eq!(again.total, 1_600);
/// ```
#[must_use]
pub fn price_lines(
    lines: &[OrderLine],
    covers: &[Cover],
    day: &str,
    used_slots: &[String],
) -> PricedOrder {
    let mut taken: Vec<&str> = used_slots.iter().map(String::as_str).collect();
    let mut covered_slots = Vec::new();
    let priced: Vec<PricedLine> = lines
        .iter()
        .map(|line| {
            let cover = covers
                .iter()
                .find(|one| one.slot == line.slot && covers_day(one, day));
            let uses = line.plan_meal && cover.is_some() && !taken.contains(&line.slot.as_str());
            if uses {
                taken.push(line.slot.as_str());
                covered_slots.push(line.slot.clone());
            }
            let covered_qty = i64::from(uses);
            PricedLine {
                line: line.clone(),
                covered_qty,
                enrolment_id: cover.filter(|_| uses).map(|c| c.enrolment_id.clone()),
                line_total: line
                    .unit_price
                    .saturating_mul(line.qty.saturating_sub(covered_qty)),
            }
        })
        .collect();
    PricedOrder {
        total: priced
            .iter()
            .fold(0_i64, |sum, l| sum.saturating_add(l.line_total)),
        lines: priced,
        covered_slots,
    }
}

/// The days a plan runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    /// First day.
    pub from_day: String,
    /// Last day.
    pub to_day: String,
}

/// Whether two periods share a day.
///
/// ```
/// use domain_campus::canteen::{periods_overlap, Period};
///
/// let p = |a: &str, b: &str| Period { from_day: a.into(), to_day: b.into() };
/// assert!(periods_overlap(&p("2026-11-01", "2026-11-10"), &p("2026-11-10", "2026-11-20")));
/// assert!(!periods_overlap(&p("2026-11-01", "2026-11-09"), &p("2026-11-10", "2026-11-20")));
/// ```
#[must_use]
pub fn periods_overlap(a: &Period, b: &Period) -> bool {
    a.from_day <= b.to_day && b.from_day <= a.to_day
}

/// Whole days from one day to another, both included. Days that are not real count as none.
///
/// ```
/// use domain_campus::canteen::{days_in, Period};
///
/// assert_eq!(days_in(&Period { from_day: "2026-11-01".into(), to_day: "2026-11-30".into() }), 30);
/// ```
#[must_use]
pub fn days_in(period: &Period) -> i64 {
    days_between(&period.from_day, &period.to_day).map_or(0, |d| d + 1)
}

/// Why a student cannot start a meal plan for these dates, or `None`. It cannot start in the past,
/// so no one is charged for days already gone, and it cannot overlap another plan for the same
/// slot, so no one pays twice for one meal.
///
/// ```
/// use domain_campus::canteen::{enrolment_problem, Period};
///
/// let p = |a: &str, b: &str| Period { from_day: a.into(), to_day: b.into() };
/// assert_eq!(enrolment_problem(&p("2026-11-01", "2026-11-30"), "2026-11-06", &[]).as_deref(),
///     Some("A plan cannot start on a day that has passed."));
/// assert_eq!(enrolment_problem(&p("2026-11-06", "2026-11-30"), "2026-11-06", &[]), None);
/// ```
#[must_use]
pub fn enrolment_problem(period: &Period, today: &str, same_slot: &[Period]) -> Option<String> {
    if !is_day(&period.from_day) || !is_day(&period.to_day) {
        return Some("Give the first and last day of the plan.".to_owned());
    }
    if period.from_day.as_str() < today {
        return Some("A plan cannot start on a day that has passed.".to_owned());
    }
    if period.to_day < period.from_day {
        return Some("The plan cannot end before it starts.".to_owned());
    }
    if days_in(period) > CANTEEN_LIMITS.plan_days_max {
        return Some(format!(
            "A plan runs for at most {} days.",
            CANTEEN_LIMITS.plan_days_max
        ));
    }
    if same_slot.iter().any(|other| periods_overlap(period, other)) {
        return Some("They already have a plan for that meal on some of those days.".to_owned());
    }
    None
}

/// Where a meal plan stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnrolmentState {
    /// Still to start.
    Upcoming,
    /// Running today.
    Running,
    /// Past its last day.
    Ended,
    /// Cancelled.
    Cancelled,
}

impl EnrolmentState {
    /// The word the screens use.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Upcoming => "upcoming",
            Self::Running => "running",
            Self::Ended => "ended",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Where an enrolment stands on `today`; `cancelled` is whether its status says so.
///
/// ```
/// use domain_campus::canteen::{enrolment_state, EnrolmentState, Period};
///
/// let p = Period { from_day: "2026-11-10".into(), to_day: "2026-11-20".into() };
/// assert_eq!(enrolment_state(&p, false, "2026-11-06"), EnrolmentState::Upcoming);
/// assert_eq!(enrolment_state(&p, false, "2026-11-20"), EnrolmentState::Running);
/// assert_eq!(enrolment_state(&p, false, "2026-11-21"), EnrolmentState::Ended);
/// assert_eq!(enrolment_state(&p, true, "2026-11-12"), EnrolmentState::Cancelled);
/// ```
#[must_use]
pub fn enrolment_state(period: &Period, cancelled: bool, today: &str) -> EnrolmentState {
    if cancelled {
        EnrolmentState::Cancelled
    } else if today < period.from_day.as_str() {
        EnrolmentState::Upcoming
    } else if today > period.to_day.as_str() {
        EnrolmentState::Ended
    } else {
        EnrolmentState::Running
    }
}
