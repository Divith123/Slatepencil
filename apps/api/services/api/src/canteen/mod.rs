//! The canteen: the menu, meal plans, diet records, the wallet ledger and the counter's orders.
//!
//! A wallet belongs to one student, and its balance is what its ledger adds up to. Every movement
//! of money takes the wallet's lock first, moves the balance by a
//! conditional update, and writes an immutable line in `canteen_ledger`; a mistake is corrected by
//! another line, never by editing one. An order, a top-up or a refund sent twice is applied once.

mod audit;
mod catalogue;
mod diets;
mod model;
mod policy;
pub mod request;
mod till;
mod wallets;

use utoipa_axum::{router::OpenApiRouter, routes};

pub use audit::books::{
    BookProblem, CanteenEvent, CanteenEventList, DayMovement, TopupMethodTotal,
    WalletReconciliation,
};
pub use catalogue::items::MenuItemList;
pub use catalogue::offers::MealPlanList;
pub use catalogue::plans::{MealEnrolment, MealEnrolmentList};
pub use diets::{DietRecord, DietRecordList};
pub use model::{CanteenOrder, MealPlan, MenuItem, OrderedLine, WalletLine};
pub use till::counter::{CanteenToday, MenuToday, Pupil, PupilList};
pub use till::orders::CanteenOrderList;
pub use till::outcome::{CanteenOrderResult, DietRefusal};
pub use wallets::ledger::{StudentWallet, StudentWalletList, WalletLedger};
pub use wallets::topups::WalletTopup;
pub use wallets::wallet_ops::{WalletBalance, WalletLimit};

use crate::state::AppState;

/// The canteen routes: the counter, the menus, the diets and the wallets.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(till::counter::today))
        .routes(routes!(till::counter::pupils))
        .routes(routes!(till::counter::menu))
        .routes(routes!(till::orders::list, till::orders::place))
        .routes(routes!(wallets::ledger::wallets))
        .routes(routes!(wallets::ledger::ledger))
        .routes(routes!(wallets::topups::topup))
        .routes(routes!(catalogue::plans::list, catalogue::enrol::enrol))
        .routes(routes!(diets::list))
        .routes(routes!(diets::save))
        .routes(routes!(catalogue::items::items, catalogue::items::add_item))
        .routes(routes!(catalogue::items::save_item))
        .routes(routes!(catalogue::items::retire_item))
        .routes(routes!(catalogue::items::restore_item))
        .routes(routes!(
            catalogue::offers::plans,
            catalogue::offers::add_plan
        ))
        .routes(routes!(catalogue::offers::save_plan))
        .routes(routes!(catalogue::offers::retire_plan))
        .routes(routes!(catalogue::offers::restore_plan))
        .routes(routes!(wallets::wallet_ops::refund))
        .routes(routes!(wallets::wallet_ops::adjust))
        .routes(routes!(wallets::wallet_ops::set_limit))
        .routes(routes!(catalogue::enrol::cancel))
        .routes(routes!(audit::books::reconciliation))
        .routes(routes!(audit::books::log))
}
