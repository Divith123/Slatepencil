//! The institution itself: what kind it is, what it is registered as, what the set-up wizard may
//! send, and who may be invited.
//!
//! The rules of the legacy `@repo/shared/institution` (`kinds.ts`, `registration.ts`) and of
//! `onboarding/workspace-payload.ts` and `workspace/invitations/invitation-token.ts`;
//! `tests/accounts/workspace.rs` holds them to the legacy on seeded input.

mod invitees;
mod kinds;
mod payload;
mod registration;

pub use invitees::{Invitees, parse_emails};
pub use kinds::{
    INSTITUTION_TYPES, default_kind, is_institution_type, is_kind_of, kind_or, read_kind,
};
pub use payload::{
    PLAN_IDS, PROMO_MAX, WORKSPACE_MAX_BYTES, is_subdomain, str_of, subdomain_of, validate,
};
pub use registration::{Registration, registration_problems, sanitize_registration};
