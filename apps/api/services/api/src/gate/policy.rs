//! The permissions the gate's and the pickups' routes ask for.

use crate::extract::access::Policy;

macro_rules! permission {
    ($(#[$doc:meta])* $name:ident, $permission:literal) => {
        $(#[$doc])*
        pub(super) struct $name;
        impl Policy for $name {
            const ANY_OF: &'static [&'static str] = &[$permission];
        }
    };
}

permission!(
    /// `gate.view`: reading who is inside, the passes, the holds and the log.
    GateView,
    "gate.view"
);
permission!(
    /// `gate.edit`: signing visitors in and out, passes, and handing children over.
    GateEdit,
    "gate.edit"
);
permission!(
    /// `pickups.view`: reading who may collect each child.
    PickupsView,
    "pickups.view"
);
permission!(
    /// `pickups.edit`: saying who may collect a child, and deciding a hold.
    PickupsEdit,
    "pickups.edit"
);
