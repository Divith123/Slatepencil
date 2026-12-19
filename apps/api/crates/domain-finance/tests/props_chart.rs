//! Laws the chart of accounts and the money recipes keep for every amount, not just the ones an
//! example drew: whatever a school does with money, the entry that records it balances, and an
//! entry that follows a document's change takes the books exactly to where the document is.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::ids::WorkspaceId;
use domain_finance::ledger::{
    AccountId, Chart, Currency, JournalDraft, JournalId, MAX_LINES, MAX_SAFE_MINOR, Net, Slot,
    Source, fold, is_reserved_code, trial_balance,
};
use proptest::prelude::*;

const METHODS: [&str; 6] = [
    "cash",
    "bank-transfer",
    "card",
    "online",
    "cheque",
    "something-new",
];
const KINDS: [&str; 6] = ["topup", "purchase", "refund", "plan", "adjustment", "gift"];

fn chart(code: &str) -> Chart {
    Chart::new(
        Currency::parse(code).unwrap(),
        Slot::ALL.map(|slot| {
            (
                slot,
                AccountId::parse(&format!("a:{}", slot.code())).unwrap(),
            )
        }),
    )
    .unwrap()
}

/// Whether the movement can be an entry: two to the most lines, balanced, every amount safe.
fn is_an_entry(chart: &Chart, net: &Net) -> bool {
    let lines = chart.lines(net).unwrap();
    JournalDraft {
        id: JournalId::parse("j-1").unwrap(),
        workspace_id: WorkspaceId::new("w-1".to_owned()).unwrap(),
        ledger_date: "2026-11-06".to_owned(),
        source: Source {
            kind: "test.doc".to_owned(),
            id: "d-1".to_owned(),
        },
        memo: String::new(),
        actor: "system".to_owned(),
        approval: None,
        policy_version: "test.v1".to_owned(),
        idempotency_key: "test:doc:1".to_owned(),
        reversal_of: None,
        lines,
    }
    .validate()
    .is_ok()
}

fn amount() -> impl Strategy<Value = i64> {
    prop_oneof![
        1_i64..=1_000,
        1_i64..=1_000_000_000,
        Just(1),
        Just(MAX_SAFE_MINOR / 2),
        Just(MAX_SAFE_MINOR / 3),
    ]
}

/// Any movement a school can make, as the recipes build them.
fn movement() -> impl Strategy<Value = Net> {
    prop_oneof![
        (amount(), 0_u8..=100).prop_map(|(amount, percent)| {
            let discount = amount / 100 * i64::from(percent);
            Net::charge(amount, discount)
        }),
        (0..METHODS.len(), amount()).prop_map(|(m, amount)| Net::payment(METHODS[m], amount)),
        (0..METHODS.len(), amount()).prop_map(|(m, amount)| Net::refund(METHODS[m], amount)),
        amount().prop_map(Net::scholarship),
        (amount(), amount()).prop_map(|(gross, held)| {
            let deductions = held.min(gross);
            Net::payroll(gross, deductions, gross - deductions)
        }),
        (
            0..KINDS.len(),
            -MAX_SAFE_MINOR / 4..=MAX_SAFE_MINOR / 4,
            0..METHODS.len()
        )
            .prop_filter_map("a movement the wallet allows", |(k, delta, m)| {
                Net::wallet(KINDS[k], delta, Some(METHODS[m]))
            }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn whatever_the_school_does_the_entry_balances_and_is_accepted(net in movement()) {
        prop_assert!(net.is_balanced());
        prop_assert!(!net.is_zero());
        let chart = chart("USD");
        prop_assert!(chart.lines(&net).unwrap().len() <= MAX_LINES);
        prop_assert!(is_an_entry(&chart, &net));
    }

    #[test]
    fn lines_and_the_movement_they_came_from_are_the_same_thing(net in movement()) {
        let chart = chart("EUR");
        let lines = chart.lines(&net).unwrap();
        let back = chart.net_of(lines.iter().map(|l| (&l.account, l.side, l.amount.minor)));
        prop_assert_eq!(back, net);
    }

    #[test]
    fn a_step_from_what_the_books_hold_to_what_the_document_says_lands_exactly_there(
        held in movement(),
        now in movement(),
    ) {
        let chart = chart("USD");
        let step = now.minus(&held);
        prop_assert!(step.is_balanced());
        let mut posted = chart.lines(&held).unwrap();
        posted.extend(chart.lines(&step).unwrap());
        let after = chart.net_of(posted.iter().map(|l| (&l.account, l.side, l.amount.minor)));
        prop_assert_eq!(after, now.clone());
        prop_assert!(now.minus(&now).is_zero());
    }

    #[test]
    fn the_books_of_any_run_of_movements_balance_and_a_correction_takes_them_back(
        run in prop::collection::vec(movement(), 1..12),
    ) {
        let chart = chart("USD");
        let mut lines = Vec::new();
        for net in &run {
            lines.extend(chart.lines(net).unwrap());
        }
        let books = fold(&lines).unwrap();
        prop_assert!(trial_balance(&books).is_balanced());
        for net in &run {
            let mirror = Net::new().minus(net);
            lines.extend(chart.lines(&mirror).unwrap());
        }
        let after = fold(&lines).unwrap();
        prop_assert!(after.iter().all(|(_, _, totals)| totals.net_debit() == 0));
    }

    #[test]
    fn the_codes_belong_to_the_system_with_or_without_a_currency(
        which in 0..Slot::ALL.len(),
        currency in "[A-Z]{3}",
        plain in any::<bool>(),
    ) {
        let slot = Slot::ALL[which];
        let code = slot.code_in(&Currency::parse(&currency).unwrap(), plain);
        prop_assert!(is_reserved_code(&code));
        prop_assert_eq!(Slot::from_code(&code), Some(slot));
        prop_assert!(code.len() <= 32);
    }

    #[test]
    fn a_code_that_is_not_a_slot_is_free_for_a_person_to_use(text in "[A-Za-z0-9:_-]{1,32}") {
        prop_assume!(!Slot::ALL.iter().any(|slot| text == slot.code()));
        prop_assert!(!is_reserved_code(&text));
    }
}
