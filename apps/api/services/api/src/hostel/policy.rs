//! The permissions the hostel's routes ask for.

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
    /// `hostel.view`: reading the buildings, stays, roll and leaves.
    HostelView,
    "hostel.view"
);
permission!(
    /// `hostel.edit`: setting the hostel up, giving beds, the roll and leaves.
    HostelEdit,
    "hostel.edit"
);
permission!(
    /// `hostel.delete`: removing a building, a room or a bed that never housed anyone.
    HostelDelete,
    "hostel.delete"
);
