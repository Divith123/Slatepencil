//! Scholarships and aid: what an award takes off a student's charges, and what makes a scheme fit
//! to save.
//!
//! The legacy rules are `legacy/src/scholarships/plan.ts` and `packages/shared/src/scholarships`;
//! `parity/gen/finance-scholarships.ts` replays them. What the screen says a scheme gives
//! (`describeValue`) is presentation and stays in the web app.

mod plan;
mod scheme;

pub use plan::{
    Kind, Plan, PlanCharge, PlanLimits, PlanScheme, PlannedAdjustment, SkippedCharge,
    may_decide_award, plan_adjustments,
};
pub use scheme::{SchemeInput, limits, normalize_charge_names, scheme_problems};
