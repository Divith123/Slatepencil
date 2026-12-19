//! Examples for the ledger rules: each rule refused once, each boundary on both sides.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::ids::WorkspaceId;
use domain_finance::ledger::{
    AccountId, AccountKind, Balances, Currency, JournalDraft, JournalId, LedgerError, Line,
    MAX_LINES, MAX_SAFE_MINOR, Money, ProviderEventDraft, Side, Totals, account_balance,
    check_balanced, currency_totals,
    doc_examples::{reversal_draft, sample_draft},
    fold, reverse, trial_balance,
};
use serde_json::json;

type Change = Box<dyn Fn(&mut JournalDraft)>;

fn usd() -> Currency {
    Currency::parse("USD").unwrap()
}

fn eur() -> Currency {
    Currency::parse("EUR").unwrap()
}

fn account(name: &str) -> AccountId {
    AccountId::parse(name).unwrap()
}

fn debit(name: &str, minor: i64, currency: &Currency) -> Line {
    Line::debit(account(name), Money::new(minor, currency.clone()))
}

fn credit(name: &str, minor: i64, currency: &Currency) -> Line {
    Line::credit(account(name), Money::new(minor, currency.clone()))
}

fn with_lines(lines: Vec<Line>) -> JournalDraft {
    JournalDraft {
        lines,
        ..sample_draft()
    }
}

#[test]
fn a_balanced_entry_is_accepted_and_keeps_its_lines_in_order() {
    let journal = sample_draft().validate().unwrap();
    assert_eq!(journal.lines.len(), 2);
    assert_eq!(journal.lines[0].side, Side::Debit);
    assert_eq!(journal.id.as_str(), "j-0001");
}

#[test]
fn the_number_of_lines_is_bounded_on_both_ends() {
    let usd = usd();
    assert_eq!(
        check_balanced(&[debit("a", 5, &usd)]),
        Err(LedgerError::TooFewLines { count: 1 })
    );
    let pairs = |n: usize| -> Vec<Line> {
        (0..n / 2)
            .flat_map(|i| {
                [
                    debit(&format!("d{i}"), 1, &usd),
                    credit(&format!("c{i}"), 1, &usd),
                ]
            })
            .collect()
    };
    assert!(check_balanced(&pairs(MAX_LINES)).is_ok());
    let mut too_many = pairs(MAX_LINES);
    too_many.extend([debit("x", 1, &usd), credit("y", 1, &usd)]);
    assert_eq!(
        check_balanced(&too_many),
        Err(LedgerError::TooManyLines {
            count: MAX_LINES + 2
        })
    );
}

#[test]
fn amounts_must_be_above_zero_and_within_the_safe_range() {
    let usd = usd();
    for bad in [0, -1, i64::MIN] {
        assert_eq!(
            check_balanced(&[debit("a", bad, &usd), credit("b", bad, &usd)]),
            Err(LedgerError::AmountNotPositive),
            "{bad}"
        );
    }
    assert!(
        check_balanced(&[
            debit("a", MAX_SAFE_MINOR, &usd),
            credit("b", MAX_SAFE_MINOR, &usd)
        ])
        .is_ok()
    );
    for big in [MAX_SAFE_MINOR + 1, i64::MAX] {
        assert_eq!(
            check_balanced(&[debit("a", big, &usd), credit("b", big, &usd)]),
            Err(LedgerError::AmountTooLarge),
            "{big}"
        );
    }
}

#[test]
fn every_currency_must_balance_on_its_own() {
    let (usd, eur) = (usd(), eur());
    // 100 USD against 100 EUR is not a balanced entry: nothing converts one into the other.
    assert_eq!(
        check_balanced(&[debit("a", 100, &usd), credit("b", 100, &eur)]),
        Err(LedgerError::Unbalanced {
            currency: eur.clone(),
            debit: 0,
            credit: 100
        })
    );
    // An exchange is two balanced groups through a clearing account.
    assert!(
        check_balanced(&[
            debit("bank-usd", 100, &usd),
            credit("fx-clearing", 100, &usd),
            debit("fx-clearing", 90, &eur),
            credit("bank-eur", 90, &eur),
        ])
        .is_ok()
    );
    let totals = currency_totals(&[
        debit("bank-usd", 100, &usd),
        credit("fx-clearing", 100, &usd),
        debit("fx-clearing", 90, &eur),
        credit("bank-eur", 90, &eur),
    ])
    .unwrap();
    assert_eq!(totals.len(), 2);
}

#[test]
fn off_by_one_minor_unit_is_unbalanced_and_says_which_currency() {
    let usd = usd();
    assert_eq!(
        check_balanced(&[debit("a", 500, &usd), credit("b", 499, &usd)]),
        Err(LedgerError::Unbalanced {
            currency: usd,
            debit: 500,
            credit: 499
        })
    );
}

#[test]
fn text_dates_keys_and_currencies_are_checked() {
    let rule = |change: &dyn Fn(&mut JournalDraft)| {
        let mut draft = sample_draft();
        change(&mut draft);
        draft.validate().unwrap_err().code()
    };
    assert_eq!(
        rule(&|d| d.ledger_date = "2026-02-29".into()),
        "ledger-bad-date"
    );
    assert_eq!(
        rule(&|d| d.ledger_date = "26-1-1".into()),
        "ledger-bad-date"
    );
    assert_eq!(
        rule(&|d| d.idempotency_key = "short".into()),
        "ledger-bad-key"
    );
    assert_eq!(
        rule(&|d| d.idempotency_key = "has space 1".into()),
        "ledger-bad-key"
    );
    assert_eq!(rule(&|d| d.actor = String::new()), "ledger-empty");
    assert_eq!(rule(&|d| d.actor = "x".repeat(129)), "ledger-too-long");
    assert_eq!(
        rule(&|d| d.policy_version = "v 1".into()),
        "ledger-bad-character"
    );
    assert_eq!(rule(&|d| d.memo = "a".repeat(501)), "ledger-too-long");
    assert_eq!(
        rule(&|d| d.memo = "bell\u{7}".into()),
        "ledger-bad-character"
    );
    assert_eq!(rule(&|d| d.source.kind = String::new()), "ledger-empty");
    assert_eq!(
        rule(&|d| d.reversal_of = Some(d.id.clone())),
        "ledger-self-reversal"
    );
    assert!(sample_draft().validate().is_ok());
    let mut leap = sample_draft();
    leap.ledger_date = "2028-02-29".into();
    assert!(leap.validate().is_ok());
    for code in ["usd", "US", "USDD", "US$", "", "ÜSD"] {
        assert_eq!(
            Currency::parse(code),
            Err(LedgerError::BadCurrency),
            "{code}"
        );
    }
    for id in ["", "a b", "a/b", &"x".repeat(129)] {
        assert!(AccountId::parse(id).is_err(), "{id}");
    }
}

#[test]
fn a_reversal_mirrors_the_original_and_changes_nothing_about_it() {
    let original = sample_draft().validate().unwrap();
    let before = original.clone();
    let undo = reverse(&original, reversal_draft()).unwrap();
    assert_eq!(original, before);
    assert_eq!(undo.reversal_of.as_ref(), Some(&original.id));
    assert_eq!(undo.workspace_id, original.workspace_id);
    assert_eq!(undo.source, original.source);
    assert_eq!(undo.id.as_str(), "j-0002");
    assert_eq!(undo.lines.len(), original.lines.len());
    for (a, b) in original.lines.iter().zip(&undo.lines) {
        assert_eq!((&a.account, &a.amount), (&b.account, &b.amount));
        assert_eq!(a.side.opposite(), b.side);
    }
    let both = original.lines.iter().chain(undo.lines.iter());
    for (_, _, totals) in fold(both).unwrap().iter() {
        assert_eq!(totals.net_debit(), 0);
    }
}

#[test]
fn a_correction_cannot_be_corrected_or_correct_itself() {
    let original = sample_draft().validate().unwrap();
    let undo = reverse(&original, reversal_draft()).unwrap();
    assert_eq!(
        reverse(&undo, reversal_draft()).unwrap_err(),
        LedgerError::ReversalOfReversal
    );
    let mut same_id = reversal_draft();
    same_id.id = original.id.clone();
    assert_eq!(
        reverse(&original, same_id).unwrap_err(),
        LedgerError::SelfReversal
    );
    let mut bad_key = reversal_draft();
    bad_key.idempotency_key = "no".into();
    assert_eq!(
        reverse(&original, bad_key).unwrap_err(),
        LedgerError::BadKey
    );
}

#[test]
fn balances_follow_the_kind_of_account() {
    let usd = usd();
    let lines = [
        debit("cash", 1_000, &usd),
        credit("fees", 1_000, &usd),
        credit("cash", 300, &usd),
        debit("refunds", 300, &usd),
    ];
    let books = fold(&lines).unwrap();
    let totals = books.get(&account("cash"), &usd);
    assert_eq!(
        totals,
        Totals {
            debit: 1_000,
            credit: 300
        }
    );
    assert_eq!(account_balance(AccountKind::Asset, totals), 700);
    assert_eq!(account_balance(AccountKind::Liability, totals), -700);
    assert_eq!(
        account_balance(AccountKind::Income, books.get(&account("fees"), &usd)),
        1_000
    );
    assert_eq!(books.get(&account("nothing"), &usd), Totals::default());
    let trial = trial_balance(&books);
    assert!(trial.is_balanced());
    assert_eq!(trial.column_totals()[&usd], (1_000, 1_000));
}

#[test]
fn a_trial_balance_shows_a_one_sided_book() {
    let usd = usd();
    let lonely = fold(&[debit("cash", 10, &usd)]).unwrap();
    assert!(!trial_balance(&lonely).is_balanced());
}

#[test]
fn stored_totals_are_added_with_overflow_and_sign_checks() {
    let (usd, cash) = (usd(), account("cash"));
    let mut books = Balances::new();
    books
        .add_totals(
            cash.clone(),
            usd.clone(),
            Totals {
                debit: i64::MAX,
                credit: 0,
            },
        )
        .unwrap();
    assert_eq!(
        books.add_totals(
            cash.clone(),
            usd.clone(),
            Totals {
                debit: 1,
                credit: 0
            }
        ),
        Err(LedgerError::Overflow)
    );
    assert_eq!(
        books.add_totals(
            cash,
            usd,
            Totals {
                debit: -1,
                credit: 0
            }
        ),
        Err(LedgerError::NegativeTotal)
    );
}

#[test]
fn the_fingerprint_is_pinned() {
    // Stored hashes must stay verifiable for as long as the ledger lives. If this value changes,
    // every retry of an in-flight request would be refused as a reused key: bump the "v" in the
    // fingerprint and keep verifying the old form instead.
    let journal = sample_draft().validate().unwrap();
    assert_eq!(
        journal.content_hash(),
        "bf9a3494a5c6a50a7be607cd44843bcb0e68b36fdb9de313b4937c34ac3c9f7e"
    );
}

#[test]
fn the_fingerprint_covers_every_decision_and_ignores_the_id_and_key() {
    let base = sample_draft().validate().unwrap().content_hash();
    let hash = |change: &dyn Fn(&mut JournalDraft)| {
        let mut draft = sample_draft();
        change(&mut draft);
        draft.validate().unwrap().content_hash()
    };
    assert_eq!(
        hash(&|d| d.id = JournalId::parse("other-id-1").unwrap()),
        base
    );
    assert_eq!(hash(&|d| d.idempotency_key = "another-key-1".into()), base);
    assert_eq!(
        hash(&|d| d.workspace_id = WorkspaceId::new("w-other".into()).unwrap()),
        base,
        "keys are per institution, so the institution is not part of the content"
    );
    let changes: Vec<(&str, Change)> = vec![
        ("date", Box::new(|d| d.ledger_date = "2026-11-07".into())),
        (
            "source kind",
            Box::new(|d| d.source.kind = "fee.refund".into()),
        ),
        ("source id", Box::new(|d| d.source.id = "pay-78".into())),
        ("memo", Box::new(|d| d.memo = "x".into())),
        ("actor", Box::new(|d| d.actor = "someone-else".into())),
        (
            "approval",
            Box::new(|d| d.approval = Some("approval-1".into())),
        ),
        ("policy", Box::new(|d| d.policy_version = "fees.v2".into())),
        (
            "reversal",
            Box::new(|d| d.reversal_of = Some(JournalId::parse("j-0000").unwrap())),
        ),
        (
            "amount",
            Box::new(|d| {
                d.lines[0].amount.minor += 1;
                d.lines[1].amount.minor += 1;
            }),
        ),
        (
            "account",
            Box::new(|d| d.lines[0].account = AccountId::parse("acct-bank").unwrap()),
        ),
        (
            "line memo",
            Box::new(|d| d.lines[0].memo = Some("m".into())),
        ),
        (
            "currency",
            Box::new(|d| {
                for line in &mut d.lines {
                    line.amount.currency = Currency::parse("EUR").unwrap();
                }
            }),
        ),
        ("order", Box::new(|d| d.lines.reverse())),
    ];
    for (what, change) in &changes {
        assert_ne!(
            hash(change.as_ref()),
            base,
            "{what} must change the fingerprint"
        );
    }
}

#[test]
fn a_provider_event_is_fingerprinted_by_its_facts() {
    let event = |status: &str, amount: i64| {
        ProviderEventDraft {
            provider: "stripe".into(),
            external_id: "evt_1Nx".into(),
            reference: "order_77".into(),
            status: status.into(),
            evidence: json!({ "amount": amount, "currency": "USD" }),
        }
        .validate()
        .unwrap()
    };
    assert_eq!(
        event("captured", 5).content_hash(),
        event("captured", 5).content_hash()
    );
    assert_ne!(
        event("captured", 5).content_hash(),
        event("captured", 6).content_hash()
    );
    assert_ne!(
        event("captured", 5).content_hash(),
        event("settled", 5).content_hash()
    );
    let mut bad = ProviderEventDraft {
        provider: "Stripe!".into(),
        external_id: "evt_1".into(),
        reference: "o".into(),
        status: "s".into(),
        evidence: json!(null),
    };
    assert_eq!(
        bad.clone().validate().unwrap_err().code(),
        "ledger-bad-character"
    );
    bad.provider = "stripe".into();
    bad.external_id = "has space".into();
    assert_eq!(
        bad.clone().validate().unwrap_err().code(),
        "ledger-bad-character"
    );
    bad.external_id = "x".repeat(129);
    assert_eq!(bad.validate().unwrap_err().code(), "ledger-too-long");
}

#[test]
fn a_draft_with_no_lines_is_refused_whatever_else_is_right() {
    assert_eq!(
        with_lines(vec![]).validate().unwrap_err(),
        LedgerError::TooFewLines { count: 0 }
    );
}
