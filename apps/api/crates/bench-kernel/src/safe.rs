//! The idiomatic port: the production crates, called the way the API calls them.

use domain_core::{
    calendar::weekday_of,
    money::{format_money, parse_money, to_input_value},
};
use domain_finance::fees::{
    ChargeStatus, Payable, allocate, charge_status, total_balance, week_bounds,
};

use crate::{CHARGES, CURRENCIES, checksum::Fold, prng::Rng};

/// The batch drawn from a seed.
#[derive(Debug, Clone)]
pub struct Batch {
    /// The currency of the payment.
    pub currency: &'static str,
    /// `(net, paid, due)` per charge; `due` is `YYYY-MM-DD` in 2026.
    pub charges: Vec<(i64, i64, String)>,
    /// The payment, within what is owed.
    pub amount: i64,
    /// Today, `YYYY-MM-DD` in 2026.
    pub today: String,
}

fn day(rng: &mut Rng) -> String {
    let month = rng.int(1, 12);
    let day = rng.int(1, 28);
    format!("2026-{month:02}-{day:02}")
}

/// Draws a batch. The order of draws is part of the contract with `parity/bench/kernel.ts`.
#[must_use]
pub fn draw(seed: u32) -> Batch {
    let mut rng = Rng::new(seed);
    let currency = CURRENCIES
        .get(rng.int(0, 4) as usize)
        .copied()
        .unwrap_or("USD");
    let mut charges = Vec::with_capacity(CHARGES);
    for _ in 0..CHARGES {
        let net = i64::from(rng.int(1, 2_000_000));
        let paid = if rng.int(0, 4) == 0 {
            net
        } else {
            i64::from(rng.int(0, u32::try_from(net).unwrap_or(0)))
        };
        charges.push((net, paid, day(&mut rng)));
    }
    let today = day(&mut rng);
    let owed: i64 = charges
        .iter()
        .map(|(net, paid, _)| (net - paid).max(0))
        .sum();
    let amount = i64::from(rng.int(0, u32::try_from(owed).unwrap_or(0)));
    Batch {
        currency,
        charges,
        amount,
        today,
    }
}

const fn status_index(status: ChargeStatus) -> u32 {
    match status {
        ChargeStatus::Paid => 0,
        ChargeStatus::Partial => 1,
        ChargeStatus::Unpaid => 2,
        ChargeStatus::Overdue => 3,
    }
}

/// Runs one batch and folds everything it produces into `fold`.
pub fn run(seed: u32, fold: &mut Fold) {
    let batch = draw(seed);
    fold.word(seed);
    let payables: Vec<Payable> = batch
        .charges
        .iter()
        .enumerate()
        .map(|(i, (net, paid, due))| Payable {
            id: format!("c{i}"),
            name: format!("Fee {i}"),
            due_date: due.clone(),
            balance: net - paid,
        })
        .collect();
    debug_assert!(total_balance(&payables) >= batch.amount);
    let lines = allocate(batch.amount, &payables);
    fold.word(u32::try_from(lines.len()).unwrap_or(u32::MAX));
    for line in &lines {
        fold.text(&line.charge_id);
        fold.text(&line.description);
        fold.amount(line.amount);
    }
    for (net, paid, due) in &batch.charges {
        fold.word(status_index(charge_status(*net, *paid, due, &batch.today)));
    }
    fold.text(&format_money(batch.amount, batch.currency));
    let typed = to_input_value(batch.amount, batch.currency);
    fold.text(&typed);
    fold.amount(parse_money(&typed, batch.currency).unwrap_or(-1));
    if let Some(week) = week_bounds(&batch.today) {
        fold.text(&week.from);
        fold.text(&week.to);
    }
    let _ = weekday_of(&batch.today);
}

/// Folds seeds `1..=batches`.
#[must_use]
pub fn checksum(batches: u32) -> u32 {
    let mut fold = Fold::default();
    for seed in 1..=batches {
        run(seed, &mut fold);
    }
    fold.finish()
}
