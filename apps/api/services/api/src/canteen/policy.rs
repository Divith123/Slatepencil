//! The permissions the canteen's routes ask for.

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
    /// `canteen.view`: reading the counter, the orders, the wallets and the ledger.
    CanteenView,
    "canteen.view"
);
permission!(
    /// `canteen.edit`: taking orders, topping up wallets and signing students up for plans.
    CanteenEdit,
    "canteen.edit"
);
permission!(
    /// `menus.view`: reading the dishes and meal plans.
    MenusView,
    "menus.view"
);
permission!(
    /// `menus.edit`: changing the dishes and meal plans.
    MenusEdit,
    "menus.edit"
);
permission!(
    /// `wallets.view`: reading the books and the canteen's log.
    WalletsView,
    "wallets.view"
);
permission!(
    /// `wallets.edit`: refunds, corrections, limits and ending meal plans.
    WalletsEdit,
    "wallets.edit"
);
permission!(
    /// `diets.view`: reading what students must not eat.
    DietsView,
    "diets.view"
);
permission!(
    /// `diets.edit`: setting what a student must not eat.
    DietsEdit,
    "diets.edit"
);
