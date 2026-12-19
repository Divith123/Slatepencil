//! Laws the ledger keeps for every entry, not just the ones an example drew.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_finance::ledger::{
    AccountId, Balances, Currency, JournalDraft, LedgerError, Line, MAX_LINES, MAX_SAFE_MINOR,
    Money, Side, check_balanced, currency_totals,
    doc_examples::{reversal_draft, sample_draft},
    fold, reverse, trial_balance,
};
use proptest::prelude::*;

const CURRENCIES: [&str; 3] = ["USD", "EUR", "JPY"];

fn account(i: usize) -> AccountId {
    AccountId::parse(&format!("acct-{i}")).unwrap()
}

/// Lines that balance in every currency they use: random debits and credits, then one extra line
/// on the lighter side of each currency to make up the difference.
fn balanced_lines() -> impl Strategy<Value = Vec<Line>> {
    let one = (
        0..CURRENCIES.len(),
        any::<bool>(),
        1i64..=1_000_000_000_000,
        0usize..6,
    );
    prop::collection::vec(one, 1..40).prop_map(|rows| {
        let mut lines: Vec<Line> = rows
            .into_iter()
            .map(|(currency, is_debit, minor, who)| {
                let money = Money::new(minor, Currency::parse(CURRENCIES[currency]).unwrap());
                if is_debit {
                    Line::debit(account(who), money)
                } else {
                    Line::credit(account(who), money)
                }
            })
            .collect();
        for (currency, totals) in currency_totals(&lines).unwrap() {
            let gap = totals.debit - totals.credit;
            let money = Money::new(gap.abs().max(1), currency);
            match gap.cmp(&0) {
                std::cmp::Ordering::Greater => lines.push(Line::credit(account(7), money)),
                std::cmp::Ordering::Less => lines.push(Line::debit(account(7), money)),
                std::cmp::Ordering::Equal => {
                    lines.push(Line::debit(account(8), money.clone()));
                    lines.push(Line::credit(account(8), money));
                }
            }
        }
        lines
    })
}

fn journal_of(lines: Vec<Line>) -> JournalDraft {
    JournalDraft {
        lines,
        ..sample_draft()
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Balanced in, balanced out: an entry made of balanced lines is accepted, its books balance,
    /// and so does its correction.
    #[test]
    fn balanced_in_balanced_out(lines in balanced_lines()) {
        prop_assume!(lines.len() <= MAX_LINES);
        prop_assert!(check_balanced(&lines).is_ok());
        let journal = journal_of(lines).validate().unwrap();
        for totals in currency_totals(&journal.lines).unwrap().values() {
            prop_assert_eq!(totals.debit, totals.credit);
        }
        prop_assert!(trial_balance(&fold(&journal.lines).unwrap()).is_balanced());
        let undo = reverse(&journal, reversal_draft()).unwrap();
        for totals in currency_totals(&undo.lines).unwrap().values() {
            prop_assert_eq!(totals.debit, totals.credit);
        }
    }

    /// An entry and its reversal leave every account where it started.
    #[test]
    fn a_reversal_nets_to_zero_and_cannot_be_reversed(lines in balanced_lines()) {
        prop_assume!(lines.len() <= MAX_LINES);
        let journal = journal_of(lines).validate().unwrap();
        let undo = reverse(&journal, reversal_draft()).unwrap();
        prop_assert_eq!(undo.reversal_of.as_ref(), Some(&journal.id));
        prop_assert_eq!(undo.lines.len(), journal.lines.len());
        let together = fold(journal.lines.iter().chain(undo.lines.iter())).unwrap();
        for (_, _, totals) in together.iter() {
            prop_assert_eq!(totals.debit, totals.credit);
        }
        prop_assert_eq!(
            reverse(&undo, reversal_draft()).unwrap_err(),
            LedgerError::ReversalOfReversal
        );
    }

    /// Folding does not care about order, or about how the lines are batched.
    #[test]
    fn folding_is_order_independent(
        lines in balanced_lines().prop_flat_map(|l| Just(l).prop_shuffle()),
        cut in 0usize..40,
    ) {
        let forward = fold(&lines).unwrap();
        let mut backward_lines = lines.clone();
        backward_lines.reverse();
        prop_assert_eq!(&fold(&backward_lines).unwrap(), &forward);

        let cut = cut.min(lines.len());
        let mut merged = fold(&lines[..cut]).unwrap();
        merged.merge(&fold(&lines[cut..]).unwrap()).unwrap();
        prop_assert_eq!(merged, forward);
    }

    /// Moving one line's amount by any amount breaks the balance, and the error names the
    /// currency that no longer balances.
    #[test]
    fn a_nudged_amount_is_unbalanced(lines in balanced_lines(), which in 0usize..80, by in 1i64..1_000) {
        prop_assume!(lines.len() <= MAX_LINES);
        let mut nudged = lines.clone();
        let i = which % nudged.len();
        nudged[i].amount.minor += by;
        let currency = nudged[i].amount.currency.clone();
        let refused = check_balanced(&nudged).unwrap_err();
        prop_assert!(
            matches!(&refused, LedgerError::Unbalanced { currency: c, .. } if *c == currency),
            "{refused:?}"
        );
    }

    /// Whatever arrives, the rules answer yes or no. A yes means every invariant holds.
    #[test]
    fn arbitrary_input_never_panics_and_a_yes_is_a_real_yes(
        rows in prop::collection::vec(
            (any::<i64>(), any::<bool>(), 0usize..4, 0usize..3),
            0..260,
        ),
        date in "[0-9-]{0,12}",
        key in ".{0,70}",
        memo in ".{0,30}",
    ) {
        let lines: Vec<Line> = rows
            .into_iter()
            .map(|(minor, is_debit, who, currency)| {
                let money = Money::new(minor, Currency::parse(CURRENCIES[currency]).unwrap());
                if is_debit { Line::debit(account(who), money) } else { Line::credit(account(who), money) }
            })
            .collect();
        let _ = fold(&lines);
        let _ = currency_totals(&lines);
        let draft = JournalDraft { ledger_date: date, idempotency_key: key, memo, ..journal_of(lines) };
        if let Ok(journal) = draft.validate() {
            prop_assert!((2..=MAX_LINES).contains(&journal.lines.len()));
            prop_assert!(journal.lines.iter().all(|l| (1..=MAX_SAFE_MINOR).contains(&l.amount.minor)));
            for totals in currency_totals(&journal.lines).unwrap().values() {
                prop_assert_eq!(totals.debit, totals.credit);
            }
            prop_assert_eq!(journal.content_hash().len(), 64);
        }
    }

    /// A pair of equal and opposite lines keeps an entry balanced whatever its amount, so only the
    /// per-line rule can refuse it: the entry is accepted exactly when the pair's amount is valid.
    #[test]
    fn a_balanced_pair_of_bad_amounts_is_still_refused(
        lines in balanced_lines(),
        amount in prop_oneof![
            Just(0i64), Just(-1), Just(i64::MIN + 1), Just(MAX_SAFE_MINOR), Just(MAX_SAFE_MINOR + 1),
            Just(i64::MAX), -1_000i64..1_000, 1i64..=1_000_000,
        ],
    ) {
        prop_assume!(lines.len() <= MAX_LINES - 2);
        let mut padded = lines;
        padded.push(Line::debit(account(9), Money::new(amount, Currency::parse("USD").unwrap())));
        padded.push(Line::credit(account(9), Money::new(amount, Currency::parse("USD").unwrap())));
        let verdict = check_balanced(&padded);
        if (1..=MAX_SAFE_MINOR).contains(&amount) {
            prop_assert!(verdict.is_ok(), "{verdict:?}");
        } else {
            let expected = if amount > MAX_SAFE_MINOR {
                LedgerError::AmountTooLarge
            } else {
                LedgerError::AmountNotPositive
            };
            prop_assert_eq!(verdict, Err(expected));
        }
    }

    /// The trial balance reports exactly the difference between debits and credits, so it says
    /// "balanced" only for books that are.
    #[test]
    fn the_trial_balance_balances_exactly_when_the_books_do(
        rows in prop::collection::vec((any::<bool>(), 1i64..=1_000_000, 0usize..4, 0usize..3), 0..30),
    ) {
        let lines: Vec<Line> = rows
            .into_iter()
            .map(|(is_debit, minor, who, currency)| {
                let money = Money::new(minor, Currency::parse(CURRENCIES[currency]).unwrap());
                if is_debit { Line::debit(account(who), money) } else { Line::credit(account(who), money) }
            })
            .collect();
        let trial = trial_balance(&fold(&lines).unwrap());
        let by_currency = currency_totals(&lines).unwrap();
        prop_assert_eq!(trial.is_balanced(), by_currency.values().all(|t| t.debit == t.credit));
        for (currency, (debit_column, credit_column)) in trial.column_totals() {
            let totals = by_currency[&currency];
            prop_assert_eq!(
                debit_column - credit_column,
                i128::from(totals.debit) - i128::from(totals.credit)
            );
        }
        for row in trial.rows() {
            prop_assert!(row.debit_balance == 0 || row.credit_balance == 0);
        }
    }

    /// Any number of balanced entries together still make a balanced set of books.
    #[test]
    fn many_balanced_entries_make_balanced_books(
        entries in prop::collection::vec(balanced_lines(), 1..6),
    ) {
        let mut books = Balances::new();
        for lines in &entries {
            books.merge(&fold(lines).unwrap()).unwrap();
        }
        prop_assert!(trial_balance(&books).is_balanced());
    }

    /// The id and the key do not change the fingerprint; the lines and the date do.
    #[test]
    fn the_fingerprint_follows_the_content(lines in balanced_lines(), id in "[a-z0-9]{1,20}", key in "[a-z0-9]{8,30}") {
        prop_assume!(lines.len() <= MAX_LINES);
        let base = journal_of(lines.clone()).validate().unwrap();
        let mut renamed = journal_of(lines.clone());
        renamed.id = domain_finance::ledger::JournalId::parse(&id).unwrap();
        renamed.idempotency_key = key;
        prop_assert_eq!(renamed.validate().unwrap().content_hash(), base.content_hash());

        let mut moved = journal_of(lines);
        moved.ledger_date = "2026-12-31".to_owned();
        prop_assert_ne!(moved.validate().unwrap().content_hash(), base.content_hash());
    }

    /// Both sides of a line are covered: debit and credit are opposites and the line check
    /// treats them alike.
    #[test]
    fn a_line_check_does_not_depend_on_the_side(minor in any::<i64>()) {
        let money = Money::new(minor, Currency::parse("USD").unwrap());
        let d = Line::debit(account(1), money.clone()).check();
        let c = Line::credit(account(1), money).check();
        prop_assert_eq!(d, c);
        prop_assert_eq!(Side::Debit.opposite().opposite(), Side::Debit);
    }
}
