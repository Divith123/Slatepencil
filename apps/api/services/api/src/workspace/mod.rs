//! The institution, its team and the way in: members and their roles, invitations, the roles of
//! the institution, and moving between the institutions one account belongs to.
//!
//! Every change to who can get in is written to the security log in the transaction that makes it
//! (`security::record`), and the guards of the legacy are kept: the owner's role cannot be changed
//! or removed, and nobody changes or removes themselves.

mod context;
pub mod input;
mod invitations;
mod model;
mod policy;
mod team;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use context::active::{Active, membership_of};
pub use context::switch::{WorkspaceChoice, WorkspaceChoices, WorkspaceCreated};
pub use context::terms::terms_of;
pub use invitations::accept::InvitationJoined;
pub use invitations::invites::{Invitation, InvitationList, InvitationSkipped, Invited};
pub use invitations::lookup::InvitationLookup;
pub use model::TeamMember;
pub use team::members::{TeamList, TeamMemberEnvelope};
pub use team::roles::{CallerAccess, RoleEntry, RoleHolder, RoleList};

use crate::{onboarding::WORKSPACE_BODY_LIMIT, state::AppState};

/// The workspace routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(team::roles::access))
        .routes(routes!(team::members::list))
        .routes(routes!(
            team::members::one,
            team::members::change_role,
            team::members::remove
        ))
        .routes(routes!(team::roles::roles))
        .routes(routes!(
            invitations::invites::list,
            invitations::invites::invite
        ))
        .routes(routes!(invitations::invites::revoke))
        .routes(routes!(invitations::invites::resend))
        .routes(routes!(invitations::lookup::lookup))
        .routes(routes!(invitations::accept::accept))
        .merge(
            OpenApiRouter::new()
                .routes(routes!(context::switch::list, context::switch::create))
                .layer(DefaultBodyLimit::max(WORKSPACE_BODY_LIMIT)),
        )
        .routes(routes!(context::switch::activate))
}
