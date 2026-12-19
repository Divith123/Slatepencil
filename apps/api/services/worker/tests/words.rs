//! The words the worker puts in a message against the ones the legacy `termsFor` gave the same
//! institution, for every institution profile the mail fixtures were generated with.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use domain_institution::vocabulary::terms_for;
use parity_kit::Fixture;
use serde_json::Value;
use worker::words::words_of;

#[test]
fn the_words_of_every_profile_are_the_legacys() {
    let mut seen = std::collections::BTreeSet::new();
    for name in [
        "mail_absence",
        "mail_parent_invitation",
        "mail_approval",
        "mail_notice_reminder",
        "mail_message",
    ] {
        let fixture = Fixture::load(name).unwrap();
        for case in fixture.cases {
            let profile = &case.input["profile"];
            let text = |key: &str| profile.get(key).and_then(Value::as_str);
            let terms = terms_for(text("type"), text("kind"), text("countryCode"), None, &[]);
            let words = words_of(&terms, text("type").unwrap_or("school"));
            let expected = &case.input["words"];
            assert_eq!(
                &serde_json::to_value(&words).unwrap(),
                expected,
                "{name} seed {} profile {profile}",
                case.seed
            );
            seen.insert(expected.to_string());
        }
    }
    println!("WORDS profiles_distinct={}", seen.len());
    assert!(
        seen.len() >= 5,
        "the fixtures must vary the words, or this proves little"
    );
}
