//! The canteen: what a person must not eat, what a wallet may spend, what an order costs once meal
//! plans are counted, and the rules for a meal plan's dates.
//!
//! Every amount is a whole number of minor units. Nothing here reads a clock or a database.
//!
//! ```
//! use domain_campus::canteen::{balance_after, decide_sale, SaleVerdict, WalletNow};
//!
//! assert_eq!(balance_after(1_000, -400), Some(600));
//! assert_eq!(balance_after(100, -400), None);
//! let wallet = WalletNow { balance: 300, daily_limit: None, spent_today: 0 };
//! assert_eq!(decide_sale(&wallet, 500), SaleVerdict::Short { missing: 200 });
//! ```

mod diet;
mod ledger;
mod pricing;
mod words;

pub use diet::{
    ALLERGENS, DIETS, DietBlock, DishDiet, PersonDiet, allergen_label, block_sentence,
    describe_block, diet_blocks, has_diet_needs, tidy_list,
};
pub use ledger::{
    CANTEEN_EVENT_KINDS, CANTEEN_LIMITS, LEDGER_KINDS, Limits, SLOTS, SaleVerdict, TOPUP_METHODS,
    WalletNow, balance_after, decide_sale, delta_fits,
};
pub use pricing::{
    Cover, EnrolmentState, OrderLine, Period, PricedLine, PricedOrder, covers_day, days_in,
    enrolment_problem, enrolment_state, order_problem, periods_overlap, price_lines,
};
pub use words::long_date;
