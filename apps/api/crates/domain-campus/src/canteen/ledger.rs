//! The money rules of the canteen. Every amount is a whole number of minor units, a wallet belongs
//! to one person, and a wallet's balance is what its ledger adds up to, never a figure kept anywhere
//! else. This says what a ledger line may be and whether a sale may go through.

/// The limits the canteen keeps to.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The longest a dish's name may be.
    pub item_name_max: usize,
    /// The longest a plan's name may be.
    pub plan_name_max: usize,
    /// The longest a note or a reason may be.
    pub note_max: usize,
    /// The longest a payment reference may be.
    pub reference_max: usize,
    /// The longest a diet note may be.
    pub diet_note_max: usize,
    /// The longest a request id may be.
    pub key_max: usize,
    /// The most different dishes in one order.
    pub max_lines: usize,
    /// The most of one dish in one order.
    pub max_qty: i64,
    /// The most one line of the ledger may move, in minor units.
    pub max_amount: i64,
    /// The most a wallet may hold, in minor units.
    pub max_balance: i64,
    /// The most portions of a dish that can be counted.
    pub max_stock: i64,
    /// The fewest letters a search may start from, so the counter cannot browse the register.
    pub lookup_min: usize,
    /// The most students a search answers with.
    pub lookup_max: i64,
    /// The longest a meal plan can run, in days.
    pub plan_days_max: i64,
}

/// The limits the canteen keeps to.
pub const CANTEEN_LIMITS: Limits = Limits {
    item_name_max: 80,
    plan_name_max: 80,
    note_max: 200,
    reference_max: 60,
    diet_note_max: 300,
    key_max: 64,
    max_lines: 30,
    max_qty: 20,
    max_amount: 100_000_000,
    max_balance: 1_000_000_000,
    max_stock: 100_000,
    lookup_min: 2,
    lookup_max: 8,
    plan_days_max: 400,
};

/// The meals a dish is served at, and a plan covers.
pub const SLOTS: [&str; 4] = ["breakfast", "lunch", "snack", "dinner"];

/// How money reached the counter. Cheques are left out: a counter does not wait for one to clear.
pub const TOPUP_METHODS: [&str; 5] = ["cash", "card", "online", "bank-transfer", "other"];

/// What a line of the ledger can be. `topup` and `refund` put money in, `purchase` and `plan` take
/// it out, and `adjustment` is a correction by someone who may make one, in either direction.
pub const LEDGER_KINDS: [&str; 5] = ["topup", "purchase", "refund", "plan", "adjustment"];

/// The kinds of line the canteen's own log can hold: what was refused, changed or corrected.
pub const CANTEEN_EVENT_KINDS: [&str; 11] = [
    "sale.blocked",
    "order.refunded",
    "wallet.adjusted",
    "wallet.limit",
    "plan.enrolled",
    "plan.cancelled",
    "diet.changed",
    "item.saved",
    "item.retired",
    "plan.saved",
    "plan.retired",
];

/// Whether a movement is one this kind of line can be: whole, not nothing, and the right way.
///
/// ```
/// use domain_campus::canteen::delta_fits;
///
/// assert!(delta_fits("topup", 500));
/// assert!(!delta_fits("topup", -500));
/// assert!(delta_fits("purchase", -500));
/// assert!(!delta_fits("purchase", 0));
/// assert!(delta_fits("adjustment", -1));
/// assert!(!delta_fits("adjustment", 100_000_001));
/// ```
#[must_use]
pub fn delta_fits(kind: &str, delta: i64) -> bool {
    if delta == 0 || delta.unsigned_abs() > CANTEEN_LIMITS.max_amount.unsigned_abs() {
        return false;
    }
    match kind {
        "topup" | "refund" => delta > 0,
        "purchase" | "plan" => delta < 0,
        _ => true,
    }
}

/// The balance after a movement, or `None` when it would leave the wallet below nothing or over
/// its cap.
///
/// ```
/// use domain_campus::canteen::balance_after;
///
/// assert_eq!(balance_after(1_000, -1_000), Some(0));
/// assert_eq!(balance_after(1_000, -1_001), None);
/// assert_eq!(balance_after(999_999_999, 2), None);
/// assert_eq!(balance_after(i64::MAX, 1), None);
/// ```
#[must_use]
pub fn balance_after(balance: i64, delta: i64) -> Option<i64> {
    balance
        .checked_add(delta)
        .filter(|next| (0..=CANTEEN_LIMITS.max_balance).contains(next))
}

/// What a wallet holds and has spent, as a sale is judged against it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalletNow {
    /// What the wallet holds.
    pub balance: i64,
    /// The most that may be spent in a day, or `None` for no limit.
    pub daily_limit: Option<i64>,
    /// What was spent today and not refunded.
    pub spent_today: i64,
}

/// Whether a wallet can pay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaleVerdict {
    /// The sale may go through.
    Ok,
    /// The wallet holds less than the sale costs.
    Short {
        /// What it lacks.
        missing: i64,
    },
    /// The sale would take the day's spending over the limit.
    Limit {
        /// What the day's limit still leaves.
        left: i64,
    },
}

/// Whether a wallet can pay. The daily limit comes first: topping up does not lift it, so telling
/// someone to top up when the limit is what stands in the way would send them round in a circle. A
/// sale that costs nothing, because a meal plan covers it, is always fine.
///
/// ```
/// use domain_campus::canteen::{decide_sale, SaleVerdict, WalletNow};
///
/// let wallet = WalletNow { balance: 500, daily_limit: Some(600), spent_today: 400 };
/// assert_eq!(decide_sale(&wallet, 300), SaleVerdict::Limit { left: 200 });
/// assert_eq!(decide_sale(&wallet, 0), SaleVerdict::Ok);
/// ```
#[must_use]
pub fn decide_sale(wallet: &WalletNow, total: i64) -> SaleVerdict {
    if total <= 0 {
        return SaleVerdict::Ok;
    }
    if let Some(limit) = wallet.daily_limit
        && wallet.spent_today.saturating_add(total) > limit
    {
        return SaleVerdict::Limit {
            left: (limit - wallet.spent_today).max(0),
        };
    }
    if wallet.balance < total {
        return SaleVerdict::Short {
            missing: total - wallet.balance,
        };
    }
    SaleVerdict::Ok
}
