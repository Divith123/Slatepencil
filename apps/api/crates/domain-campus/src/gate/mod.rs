//! The gate: who may collect a child, the one decision a handover rests on, and the passes visitors
//! bring.

mod grants;
mod limits;
mod pass;
mod permission;
mod release;
#[cfg(test)]
mod tests;

pub use grants::{
    Claimant, PICKUP_EFFECTS, PickupEffect, PickupGrant, authorised_now, bars_now, name_key,
    same_person,
};
pub use limits::{GATE_LIMITS, GateLimits};
pub use pass::{
    APPOINTMENT_STATUSES, GATE_EVENT_KINDS, HOLD_RESOLUTIONS, RELEASE_OUTCOMES, format_pass,
    new_pass, overstayed, pass_hash, pass_problem, pass_tail, read_pass,
};
pub use permission::{PermissionDraft, permission_problems};
pub use release::{
    HOLD_REASONS, HoldReason, ReleaseAsk, ReleaseDecision, decide_release, hold_message,
};
