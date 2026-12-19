//! The cases of the legacy `draw.spec.ts` and `questions.test.ts`, and the laws the draw keeps.

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::*;

fn candidate(n: u32, difficulty: Difficulty, tags: &[&str]) -> DrawCandidate {
    DrawCandidate {
        question_id: format!("q{n:02}"),
        version_id: format!("v{n}"),
        version: 1,
        tags: tags.iter().map(ToString::to_string).collect(),
        difficulty,
        marks: 1,
    }
}

fn rule(tag: Option<&str>, difficulty: Option<Difficulty>, count: i64) -> BlueprintRule {
    BlueprintRule {
        tag: tag.map(str::to_owned),
        difficulty,
        count,
    }
}

fn pool() -> Vec<DrawCandidate> {
    let mut pool = Vec::new();
    pool.extend((0..10).map(|n| candidate(n, Difficulty::Easy, &["algebra"])));
    pool.extend((10..16).map(|n| candidate(n, Difficulty::Hard, &["algebra", "equations"])));
    pool.extend((20..25).map(|n| candidate(n, Difficulty::Medium, &["geometry"])));
    pool
}

fn ids(drawn: &Drawn) -> Vec<String> {
    drawn.picked.iter().map(|p| p.question_id.clone()).collect()
}

#[test]
fn a_draw_gives_each_rule_what_it_asks_for_from_the_questions_that_meet_it() {
    let rules = [
        rule(Some("algebra"), Some(Difficulty::Easy), 4),
        rule(Some("equations"), None, 2),
        rule(Some("geometry"), None, 3),
    ];
    let drawn = draw_paper(&pool(), &rules, "a");
    assert_eq!(drawn.shortfalls.len(), 0);
    assert_eq!(drawn.picked.len(), 9);
    assert!(
        drawn.picked[..4]
            .iter()
            .all(|p| p.difficulty == Difficulty::Easy)
    );
    assert!(
        drawn.picked[4..6]
            .iter()
            .all(|p| p.tags.contains(&"equations".to_owned()))
    );
    assert!(
        drawn.picked[6..]
            .iter()
            .all(|p| p.tags.contains(&"geometry".to_owned()))
    );
}

#[test]
fn no_question_is_drawn_twice_and_a_shortfall_says_by_how_much() {
    let overlapping = [
        rule(Some("equations"), None, 2),
        rule(Some("algebra"), None, 14),
    ];
    let drawn = draw_paper(&pool(), &overlapping, "b");
    assert_eq!(
        ids(&drawn).iter().collect::<BTreeSet<_>>().len(),
        drawn.picked.len()
    );
    assert_eq!(drawn.shortfalls.len(), 0);
    assert_eq!(drawn.picked.len(), 16);
    let too_many = draw_paper(
        &pool(),
        &[overlapping[0].clone(), rule(Some("algebra"), None, 15)],
        "b",
    );
    assert_eq!(
        too_many.shortfalls,
        [Shortfall {
            rule: 1,
            wanted: 15,
            found: 14
        }]
    );
    let short = draw_paper(
        &pool(),
        &[
            rule(Some("geometry"), None, 9),
            rule(None, Some(Difficulty::Hard), 2),
        ],
        "c",
    );
    assert_eq!(
        short.shortfalls,
        [Shortfall {
            rule: 0,
            wanted: 9,
            found: 5
        }]
    );
    assert_eq!(short.picked.len(), 7);
    let empty = draw_paper(&[], &[rule(None, None, 1), rule(None, None, 2)], "d");
    assert_eq!(empty.picked.len(), 0);
    assert_eq!(
        empty.shortfalls.iter().map(|s| s.rule).collect::<Vec<_>>(),
        [0, 1]
    );
}

#[test]
fn the_same_seed_is_the_same_paper_whatever_order_the_bank_came_in() {
    let rules = [
        rule(Some("algebra"), Some(Difficulty::Easy), 4),
        rule(Some("geometry"), None, 3),
    ];
    let first = ids(&draw_paper(&pool(), &rules, "seed-1"));
    let mut reversed = pool();
    reversed.reverse();
    assert_eq!(ids(&draw_paper(&reversed, &rules, "seed-1")), first);
    assert_ne!(ids(&draw_paper(&pool(), &rules, "seed-2")), first);
}

#[test]
fn a_question_goes_to_the_rule_that_needs_it() {
    let scarce = [
        candidate(1, Difficulty::Hard, &["rare"]),
        candidate(2, Difficulty::Hard, &["common"]),
    ];
    let rules = [rule(None, None, 1), rule(Some("rare"), None, 1)];
    for n in 0..40 {
        let drawn = draw_paper(&scarce, &rules, &format!("seed-{n}"));
        assert_eq!(drawn.shortfalls.len(), 0);
        assert_eq!(ids(&drawn), ["q02", "q01"]);
    }
    let chain = [
        candidate(1, Difficulty::Easy, &["a", "b"]),
        candidate(2, Difficulty::Easy, &["a"]),
        candidate(3, Difficulty::Easy, &["b"]),
    ];
    let rules = [
        rule(Some("a"), None, 1),
        rule(Some("b"), None, 1),
        rule(None, None, 1),
    ];
    for n in 0..40 {
        let drawn = draw_paper(&chain, &rules, &format!("chain-{n}"));
        assert_eq!(drawn.shortfalls.len(), 0);
        assert_eq!(ids(&drawn).iter().collect::<BTreeSet<_>>().len(), 3);
    }
    let only = [candidate(1, Difficulty::Easy, &["a"])];
    let drawn = draw_paper(&only, &[rule(Some("a"), None, 1), rule(None, None, 1)], "x");
    assert_eq!((drawn.picked.len(), drawn.shortfalls.len()), (1, 1));
    assert_eq!(
        (drawn.shortfalls[0].wanted, drawn.shortfalls[0].found),
        (1, 0)
    );
}

fn good_options() -> Vec<OptionFields<'static>> {
    vec![
        OptionFields {
            text: "54",
            correct: false,
        },
        OptionFields {
            text: "56",
            correct: true,
        },
        OptionFields {
            text: "64",
            correct: false,
        },
    ]
}

fn problems(stem: &str, marks: i64, tags: &[String], options: &[OptionFields<'_>]) -> Vec<String> {
    question_problems(&QuestionFields {
        stem,
        explanation: "",
        tags,
        marks,
        options,
    })
}

#[test]
fn a_question_is_fit_to_send_when_it_is_complete() {
    let options = good_options();
    assert_eq!(
        problems("What is 7 x 8?", 1, &["times tables".to_owned()], &options),
        Vec::<String>::new()
    );
    assert!(problems("   ", 1, &[], &options).contains(&"Write the question.".to_owned()));
    assert!(problems("Q", 1, &[], &options[..1])[0].contains("between 2"));
    let blank = [
        options[0],
        options[1],
        OptionFields {
            text: " ",
            correct: false,
        },
    ];
    assert!(problems("Q", 1, &[], &blank).contains(&"Fill in every choice.".to_owned()));
    let twin = [
        options[0],
        options[1],
        options[2],
        OptionFields {
            text: " 56 ",
            correct: false,
        },
    ];
    assert!(problems("Q", 1, &[], &twin).contains(&"Two choices say the same thing.".to_owned()));
    let none = [options[0], options[2]];
    let two = [
        options[1],
        OptionFields {
            text: "x",
            correct: true,
        },
    ];
    for options in [&none[..], &two[..]] {
        assert!(
            problems("Q", 1, &[], options)
                .contains(&"Mark exactly one choice as correct.".to_owned())
        );
    }
    for marks in [0, 21, -1] {
        assert_eq!(problems("Q", marks, &[], &options).len(), 1, "{marks}");
    }
    let many: Vec<String> = (0..9).map(|n| format!("tag {n}")).collect();
    assert_eq!(problems("Q", 1, &many, &options).len(), 1);
    assert_eq!(problems(&"x".repeat(2001), 1, &[], &options).len(), 1);
}

#[test]
fn tags_and_rules_follow_the_legacy() {
    assert_eq!(
        normalize_tags(&[" Algebra ", "algebra", "", "Fractions  and   decimals"]),
        ["algebra", "fractions and decimals"]
    );
    assert_eq!(blueprint_problems(&[]), ["Add at least one rule."]);
    assert_eq!(blueprint_problems(&[rule(None, None, 0)]).len(), 1);
    assert_eq!(
        blueprint_problems(&[rule(Some("algebra"), Some(Difficulty::Hard), 5)]),
        Vec::<String>::new()
    );
    let tags = vec!["algebra".to_owned(), "equations".to_owned()];
    assert!(meets_rule(&tags, Difficulty::Medium, &rule(None, None, 1)));
    assert!(meets_rule(
        &tags,
        Difficulty::Medium,
        &rule(Some("Algebra"), None, 1)
    ));
    assert!(!meets_rule(
        &tags,
        Difficulty::Medium,
        &rule(Some("geometry"), None, 1)
    ));
    assert!(!meets_rule(
        &tags,
        Difficulty::Medium,
        &rule(Some("algebra"), Some(Difficulty::Hard), 1)
    ));
    assert!(meets_rule(
        &tags,
        Difficulty::Medium,
        &rule(None, Some(Difficulty::Medium), 1)
    ));
}

proptest! {
    #[test]
    fn a_draw_never_repeats_a_question_and_meets_every_rule_it_reports_met(
        seed in "[a-z0-9]{0,8}",
        counts in proptest::collection::vec(1_i64..6, 1..4),
    ) {
        let rules: Vec<BlueprintRule> = counts.iter().enumerate().map(|(i, c)| rule(
            if i % 2 == 0 { Some("algebra") } else { None }, None, *c)).collect();
        let drawn = draw_paper(&pool(), &rules, &seed);
        let picked = ids(&drawn);
        prop_assert_eq!(picked.iter().collect::<BTreeSet<_>>().len(), picked.len());
        let wanted: i64 = counts.iter().sum();
        let short: i64 = drawn.shortfalls.iter().map(|s| s.wanted - i64::try_from(s.found).unwrap_or(0)).sum();
        prop_assert_eq!(i64::try_from(picked.len()).unwrap_or(-1), wanted - short);
        prop_assert_eq!(draw_paper(&pool(), &rules, &seed), drawn);
    }

    #[test]
    fn normalising_tags_is_idempotent_and_has_no_repeats(tags in proptest::collection::vec("\\PC{0,8}", 0..8)) {
        let once = normalize_tags(&tags);
        prop_assert_eq!(normalize_tags(&once), once.clone());
        prop_assert_eq!(once.iter().collect::<BTreeSet<_>>().len(), once.len());
    }
}
