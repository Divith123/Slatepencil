//! Who reads and decides which requests: the people who already own that part of the institution.
//! A leave goes to those who keep attendance, a fee query to those who keep the accounts, a
//! complaint to the people who run the institution. There is no queue everyone reads.

use domain_operations::requests::TYPES;

use crate::extract::access::Access;

/// Whether a role decides requests of a type.
pub(in crate::requests) fn decides(role: &str, type_id: &str) -> bool {
    domain_operations::requests::type_info(type_id)
        .is_some_and(|info| authz::roles::can(role, info.decided_by))
}

/// The types a role decides.
fn types_decided_by(role: &str) -> Vec<String> {
    TYPES
        .iter()
        .filter(|info| authz::roles::can(role, info.decided_by))
        .map(|info| info.id.to_owned())
        .collect()
}

/// Those who see every request, escalated ones included: the people who may remove them.
pub(in crate::requests) fn oversees(role: &str) -> bool {
    authz::roles::can(role, "requests.delete")
}

/// What a member of staff may read and what waits on them, as the values the queries bind in
/// this order: `$1` the institution, `$2` the types they may read by type, `$3` themselves,
/// `$4` the types they decide, `$5` whether they oversee requests.
///
/// Someone who oversees requests reads them all, but a confidential type is still kept to its own
/// deciders, the person who raised it and the person handling it.
#[derive(Debug)]
pub(in crate::requests) struct Scope {
    pub(in crate::requests) workspace: String,
    pub(in crate::requests) readable: Vec<String>,
    pub(in crate::requests) member: String,
    pub(in crate::requests) decided: Vec<String>,
    pub(in crate::requests) oversees: bool,
}

impl Scope {
    /// The scope of a caller.
    pub(in crate::requests) fn of(access: &Access) -> Self {
        let decided = types_decided_by(&access.role);
        let oversees = oversees(&access.role);
        let readable = if oversees {
            TYPES
                .iter()
                .filter(|info| !info.confidential || decided.iter().any(|d| d == info.id))
                .map(|info| info.id.to_owned())
                .collect()
        } else {
            decided.clone()
        };
        Self {
            workspace: access.workspace_id.clone(),
            readable,
            member: access.member_id.clone(),
            decided,
            oversees,
        }
    }
}

/// The requests a member of staff may read: those of the types they decide, those they raised, and
/// those handed to them.
pub(in crate::requests) const VISIBLE: &str =
    "(service_request.workspace_id = $1 and (service_request.type = any($2)
    or service_request.raised_by_member_id = $3 or service_request.assignee_id = $3))";

/// Requests waiting on this person: of a type they decide or handed to them, not closed.
pub(in crate::requests) const WAITING_ON: &str =
    "((service_request.type = any($4) or service_request.assignee_id = $3
    or ($5 and service_request.escalated_at is not null))
    and service_request.status in ('open', 'in-progress'))";

/// Not raised by the caller.
pub(in crate::requests) const NOT_MINE: &str =
    "(service_request.raised_by_member_id is null or service_request.raised_by_member_id <> $3)";

/// What a member of staff may do with one request they can see.
#[derive(Debug, Clone, Copy, serde::Serialize, utoipa::ToSchema)]
#[allow(clippy::struct_excessive_bools)] // the legacy's wire shape
pub struct Abilities {
    /// Decide it, hand it over, reopen it.
    pub handle: bool,
    /// Raise it to those who oversee requests.
    pub escalate: bool,
    /// Withdraw it.
    pub withdraw: bool,
    /// Remove it.
    pub remove: bool,
}

/// What the caller may do with a request of this type and state.
pub(in crate::requests) fn abilities_of(
    access: &Access,
    type_id: &str,
    status: &str,
    assignee_id: Option<&str>,
    raised_by_member_id: Option<&str>,
) -> Abilities {
    let open = domain_operations::requests::is_open(status);
    let handle = decides(&access.role, type_id) || assignee_id == Some(access.member_id.as_str());
    let raised = raised_by_member_id == Some(access.member_id.as_str());
    Abilities {
        handle,
        escalate: open && (handle || raised),
        withdraw: open && raised,
        remove: oversees(&access.role),
    }
}
