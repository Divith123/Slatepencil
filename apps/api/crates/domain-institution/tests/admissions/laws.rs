//! Laws the admissions rules keep for any input.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::admissions::{
    ApplicantFacts, STAGES, applicant_search, can_move, clean_paper_name, effects_of, has_seat,
    is_open, match_terms, next_stages, owner_queue, read_sort, seats_left, stages_in, why_not,
};
use proptest::prelude::*;

fn stage() -> impl Strategy<Value = &'static str> {
    prop::sample::select(STAGES.to_vec())
}

fn facts() -> impl Strategy<Value = ApplicantFacts> {
    (
        ".{0,12}",
        ".{0,12}",
        any::<bool>(),
        any::<bool>(),
        0_i64..8,
        0_i64..8,
    )
        .prop_map(
            |(phone, email, has_class, has_offer_section, a, b)| ApplicantFacts {
                phone,
                email,
                has_class,
                has_offer_section,
                total_documents: a.max(b),
                unverified_documents: a.min(b),
            },
        )
}

proptest! {
    #[test]
    fn nothing_arrives_at_enrolled_by_a_move(from in stage(), f in facts(), reason in ".{0,20}") {
        prop_assert!(why_not(from, "enrolled", &f, &reason).is_some());
        prop_assert!(!next_stages(from).contains(&"enrolled"));
    }

    #[test]
    fn a_move_the_rules_allow_is_one_the_road_has(from in stage(), to in stage(), f in facts(), reason in ".{0,20}") {
        if why_not(from, to, &f, &reason).is_none() {
            prop_assert!(can_move(from, to) && from != to);
        }
    }

    #[test]
    fn a_seat_is_free_exactly_when_something_is_left(capacity in prop::option::of(0_i64..60), students in 0_i64..80, offers in 0_i64..20) {
        prop_assert_eq!(
            has_seat(capacity, students, offers),
            seats_left(capacity, students, offers).is_none_or(|left| left > 0)
        );
    }

    #[test]
    fn only_a_move_into_an_open_stage_from_a_closed_one_clears_the_reason(from in stage(), to in stage()) {
        let effects = effects_of(from, to, "2026-11-06");
        prop_assert_eq!(effects.clear_closed_reason, !is_open(from) && is_open(to));
        prop_assert_eq!(effects.clear_offer_section, from == "offered" && to == "applied");
    }

    #[test]
    fn reading_a_filter_never_fails_and_only_names_real_things(text in ".{0,100}") {
        for stage in stages_in(Some(&text)) {
            prop_assert!(STAGES.contains(&stage));
        }
        let _ = (owner_queue(Some(&text)), read_sort(Some(&text)), applicant_search(Some(&text)), match_terms(Some(&text), Some(&text)));
    }

    #[test]
    fn a_paper_name_is_one_short_line(text in ".{0,200}") {
        if let Some(name) = clean_paper_name(&text) {
            prop_assert!(!name.contains(['\n', '\t']) && name.encode_utf16().count() <= 80 && !name.is_empty());
        }
    }
}
