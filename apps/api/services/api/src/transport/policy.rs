//! The permissions the transport routes ask for.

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
    /// `transport.view`: reading the fleet, the routes, the seats and the rosters.
    TransportView,
    "transport.view"
);
permission!(
    /// `transport.edit`: setting up vehicles and routes, seating riders and marking the trip.
    TransportEdit,
    "transport.edit"
);
permission!(
    /// `transport.delete`: taking a vehicle or a route away.
    TransportDelete,
    "transport.delete"
);
