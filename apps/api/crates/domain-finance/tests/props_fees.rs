//! Laws a payment split must keep for every set of charges, not just the ones a fixture drew.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_finance::fees::{Payable, allocate, refundable_amount, total_balance, week_bounds};
use proptest::prelude::*;

/// Charges with distinct ids, so a line can be traced back to the charge that produced it.
fn charges() -> impl Strategy<Value = Vec<Payable>> {
    prop::collection::vec((0i64..1_000_000, 1u32..=28), 0..12).prop_map(|rows| {
        rows.into_iter()
            .enumerate()
            .map(|(i, (balance, d))| Payable {
                id: format!("c{i}"),
                name: format!("Fee {i}"),
                due_date: format!("2026-03-{d:02}"),
                balance,
            })
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Every minor unit paid is allocated: nothing is lost or invented.
    #[test]
    fn allocation_conserves_the_payment(payables in charges(), share in 0.0f64..=1.0) {
        let owed = total_balance(&payables);
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        let amount = (owed as f64 * share) as i64;
        let lines = allocate(amount, &payables);
        prop_assert_eq!(lines.iter().map(|l| l.amount).sum::<i64>(), amount);
    }

    /// No line is empty and no charge takes more than it owes.
    #[test]
    fn lines_are_positive_and_within_the_balance(payables in charges(), amount in 0i64..5_000_000) {
        for line in allocate(amount, &payables) {
            prop_assert!(line.amount > 0);
            let owed: i64 = payables.iter().filter(|p| p.id == line.charge_id).map(|p| p.balance).sum();
            prop_assert!(line.amount <= owed);
        }
    }

    /// The oldest due date is never skipped for a newer one.
    #[test]
    fn older_dues_clear_first(payables in charges().prop_filter("at least one charge", |p| !p.is_empty()), amount in 1i64..5_000_000) {
        let lines = allocate(amount, &payables);
        let due = |id: &str| payables.iter().find(|p| p.id == id).unwrap().due_date.clone();
        let dates: Vec<String> = lines.iter().map(|l| due(&l.charge_id)).collect();
        prop_assert!(dates.windows(2).all(|w| w[0] <= w[1]));
    }

    /// A refund can never exceed the receipt.
    #[test]
    fn refunds_stay_within_the_receipt(received in 0i64..i64::MAX, approved in 0i64..i64::MAX) {
        prop_assert!(refundable_amount(received, approved) <= received);
    }

    /// A week is seven days, Monday to Sunday, and contains the day asked about.
    #[test]
    fn a_week_holds_its_day(year in 1990i32..2100, month in 1u32..=12, day in 1u32..=28) {
        let iso = format!("{year:04}-{month:02}-{day:02}");
        let week = week_bounds(&iso).unwrap();
        prop_assert!(week.from <= iso && iso <= week.to);
        prop_assert_eq!(domain_core::calendar::days_between(&week.from, &week.to), Some(6));
        prop_assert_eq!(domain_core::calendar::weekday_of(&week.from), Some(1));
    }
}
