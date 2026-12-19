//! Laws of the places at an event, stated over generated input: nobody is ever given a place that
//! is not free, the waiting list is served in order and only as far as the places go, a phase is
//! decided by the days alone, and no change of capacity can leave more people holding a place than
//! there are places.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::events::{
    EventError, EventFields, EventPhase, Place, Refusal, Registrant, audience_admits, can_cancel,
    can_check_in, can_delete, can_edit, can_publish, can_register, check_capacity,
    check_capacity_change, check_event, check_reason, freed_places, phase_of, place,
};
use proptest::prelude::*;

fn day(n: u32) -> String {
    let date = time::Date::from_ordinal_date(2026, 1).unwrap() + time::Duration::days(i64::from(n));
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        u8::from(date.month()),
        date.day()
    )
}

proptest! {
    #[test]
    fn a_place_is_given_only_while_one_is_free(capacity in 1i32..500, registered in 0i64..1000) {
        let got = place(Some(capacity), registered);
        prop_assert_eq!(got == Place::Registered, registered < i64::from(capacity));
        prop_assert_eq!(place(None, registered), Place::Registered);
    }

    #[test]
    fn filling_an_event_one_person_at_a_time_never_overbooks(
        capacity in 1i32..80,
        arrivals in 0usize..200,
    ) {
        let (mut held, mut waiting) = (0i64, 0i64);
        for _ in 0..arrivals {
            match place(Some(capacity), held) {
                Place::Registered => held += 1,
                Place::Waitlisted => waiting += 1,
            }
            prop_assert!(held <= i64::from(capacity));
        }
        let arrived = i64::try_from(arrivals).unwrap();
        prop_assert_eq!(held + waiting, arrived);
        prop_assert_eq!(waiting > 0, arrived > i64::from(capacity));
    }

    #[test]
    fn promotions_never_exceed_the_free_places_or_the_people_waiting(
        capacity in proptest::option::of(1i32..500),
        registered in 0i64..600,
        waiting in 0i64..600,
    ) {
        let promoted = freed_places(capacity, registered, waiting);
        prop_assert!((0..=waiting).contains(&promoted));
        if let Some(limit) = capacity {
            prop_assert!(registered + promoted <= i64::from(limit).max(registered));
            // If anyone is left waiting, every place is taken.
            if promoted < waiting {
                prop_assert!(registered + promoted >= i64::from(limit));
            }
        } else {
            prop_assert_eq!(promoted, waiting);
        }
    }

    #[test]
    fn raising_the_capacity_then_promoting_fills_exactly_the_new_places(
        capacity in 1i32..100,
        extra in 0i32..100,
        waiting in 0i64..300,
    ) {
        let registered = i64::from(capacity);
        let promoted = freed_places(Some(capacity + extra), registered, waiting);
        prop_assert_eq!(promoted, i64::from(extra).min(waiting));
    }

    #[test]
    fn a_capacity_below_those_who_hold_a_place_is_always_refused(
        registered in 1i64..500,
        shortfall in 1i64..400,
    ) {
        let new = i32::try_from((registered - shortfall).max(1)).unwrap();
        let lowered = i64::from(new) < registered;
        prop_assert_eq!(check_capacity_change(Some(new), registered).is_err(), lowered);
        prop_assert!(check_capacity_change(None, registered).is_ok());
    }

    #[test]
    fn a_capacity_is_accepted_exactly_inside_its_limits(places in -10i64..200_000) {
        prop_assert_eq!(check_capacity(Some(places)).is_ok(), (1..=100_000).contains(&places));
    }

    #[test]
    fn the_phase_follows_the_days_alone(start in 0u32..300, length in 0u32..30, today in 0u32..400) {
        let (starts, ends, now) = (day(start), day(start + length), day(today));
        let phase = phase_of("published", &starts, &ends, &now);
        prop_assert_eq!(phase == EventPhase::Ended, start + length < today);
        prop_assert_eq!(phase == EventPhase::Upcoming, start > today);
        prop_assert_eq!(phase == EventPhase::Underway, start <= today && today <= start + length);
        prop_assert_eq!(phase_of("draft", &starts, &ends, &now), EventPhase::Draft);
        prop_assert_eq!(phase_of("cancelled", &starts, &ends, &now), EventPhase::Cancelled);
    }

    #[test]
    fn exactly_one_of_publish_and_cancel_fits_a_live_event(start in 0u32..300, length in 0u32..30, today in 0u32..400) {
        let (starts, ends, now) = (day(start), day(start + length), day(today));
        let live = phase_of("published", &starts, &ends, &now);
        let draft = phase_of("draft", &starts, &ends, &now);
        prop_assert!(can_publish(live, &ends, &now).is_err());
        prop_assert_eq!(can_cancel(live).is_ok(), live != EventPhase::Ended);
        prop_assert!(can_cancel(draft).is_err());
        prop_assert_eq!(can_publish(draft, &ends, &now).is_ok(), start + length >= today);
    }

    #[test]
    fn only_a_draft_or_a_cancelled_event_can_be_deleted_and_only_a_live_one_edited(
        start in 0u32..300, length in 0u32..30, today in 0u32..400,
    ) {
        let (starts, ends, now) = (day(start), day(start + length), day(today));
        let live = phase_of("published", &starts, &ends, &now);
        prop_assert!(can_delete(live).is_err());
        prop_assert_eq!(can_edit(live).is_ok(), live != EventPhase::Ended);
        prop_assert!(can_delete(EventPhase::Draft).is_ok() && can_delete(EventPhase::Cancelled).is_ok());
        prop_assert!(can_edit(EventPhase::Cancelled).is_err());
    }

    #[test]
    fn no_text_makes_the_checker_panic_and_a_kept_title_has_no_stray_spaces(
        title in "\\PC{0,200}",
        venue in "\\PC{0,200}",
        description in "\\PC{0,300}",
    ) {
        let fields = EventFields {
            title: title.clone(), kind: "event".into(), description, venue,
            audience: "everyone".into(), starts_on: "2026-12-05".into(), ends_on: "2026-12-05".into(),
            ..EventFields::default()
        };
        if let Ok(kept) = check_event(fields) {
            prop_assert!(!kept.title.is_empty());
            prop_assert_eq!(kept.title.trim(), kept.title.as_str());
            prop_assert!(!kept.title.contains("  "));
            prop_assert!(kept.title.encode_utf16().count() <= 120);
        }
    }

    #[test]
    fn two_days_are_accepted_exactly_when_the_end_is_not_before_the_start(a in 0u32..400, b in 0u32..400) {
        let fields = EventFields {
            title: "Open day".into(), kind: "competition".into(), audience: "staff".into(),
            starts_on: day(a), ends_on: day(b), ..EventFields::default()
        };
        prop_assert_eq!(check_event(fields).is_ok(), b >= a);
    }
}

fn base() -> EventFields {
    EventFields {
        title: "Science fair".into(),
        kind: "competition".into(),
        audience: "students".into(),
        starts_on: "2026-12-05".into(),
        ends_on: "2026-12-06".into(),
        ..EventFields::default()
    }
}

fn refused(change: impl FnOnce(&mut EventFields)) -> EventError {
    let mut fields = base();
    change(&mut fields);
    check_event(fields).unwrap_err()
}

#[test]
fn every_refusal_of_the_checker_is_given_for_the_field_that_earns_it() {
    assert!(check_event(base()).is_ok());
    assert_eq!(
        refused(|f| f.title = "  \n ".into()),
        EventError::TitleMissing
    );
    assert_eq!(
        refused(|f| f.title = "x".repeat(121)),
        EventError::TitleTooLong { max: 120 }
    );
    assert_eq!(
        refused(|f| f.kind = "party".into()),
        EventError::KindUnknown
    );
    assert_eq!(
        refused(|f| f.audience = "parents".into()),
        EventError::AudienceUnknown
    );
    assert_eq!(
        refused(|f| f.description = "x".repeat(5001)),
        EventError::TextTooLong {
            what: "description",
            max: 5000
        }
    );
    assert_eq!(
        refused(|f| f.venue = "x".repeat(121)),
        EventError::TextTooLong {
            what: "venue",
            max: 120
        }
    );
    assert_eq!(
        refused(|f| f.starts_on = "2026-02-30".into()),
        EventError::DayNotReal { what: "start" }
    );
    assert_eq!(
        refused(|f| f.ends_on = "soon".into()),
        EventError::DayNotReal { what: "last day" }
    );
    assert_eq!(
        refused(|f| f.ends_on = "2026-12-04".into()),
        EventError::EndsBeforeStart
    );
    assert_eq!(
        refused(|f| f.start_time = Some("9:00".into())),
        EventError::TimeNotReal
    );
    assert_eq!(
        refused(|f| f.start_time = Some("25:00".into())),
        EventError::TimeNotReal
    );
    assert_eq!(
        refused(|f| f.end_time = Some("17:00".into())),
        EventError::EndWithoutStart
    );
    assert_eq!(
        refused(|f| f.closes_on = Some("tomorrow".into())),
        EventError::DayNotReal {
            what: "last day to register"
        }
    );
    assert_eq!(
        refused(|f| f.closes_on = Some("2026-12-07".into())),
        EventError::ClosesAfterEnd
    );
}

#[test]
fn times_are_judged_on_a_single_day_only_and_blanks_mean_none() {
    let same_day = |start: &str, end: &str| {
        check_event(EventFields {
            ends_on: "2026-12-05".into(),
            start_time: Some(start.into()),
            end_time: Some(end.into()),
            ..base()
        })
    };
    assert!(same_day("09:00", "09:01").is_ok());
    assert_eq!(
        same_day("09:00", "09:00").unwrap_err(),
        EventError::EndsBeforeStartTime
    );
    assert_eq!(
        same_day("10:00", "09:00").unwrap_err(),
        EventError::EndsBeforeStartTime
    );
    // Over two days the end time may be earlier than the start time.
    let two_days = check_event(EventFields {
        start_time: Some("18:00".into()),
        end_time: Some("10:00".into()),
        ..base()
    });
    assert!(two_days.is_ok());
    let blank = check_event(EventFields {
        start_time: Some("  ".into()),
        end_time: Some(String::new()),
        closes_on: Some(" ".into()),
        ..base()
    })
    .unwrap();
    assert_eq!(
        (blank.start_time, blank.end_time, blank.closes_on),
        (None, None, None)
    );
    // The last day to register may be the last day of the event.
    assert!(
        check_event(EventFields {
            closes_on: Some("2026-12-06".into()),
            ..base()
        })
        .is_ok()
    );
}

#[test]
fn registration_closes_after_its_last_day_and_not_on_it() {
    let try_on = |today: &str| {
        can_register(
            EventPhase::Upcoming,
            Some("2026-12-01"),
            "2026-12-05",
            today,
        )
    };
    assert!(try_on("2026-11-20").is_ok());
    assert!(try_on("2026-12-01").is_ok());
    assert_eq!(try_on("2026-12-02").unwrap_err().code(), "event-state");
    // With no closing day, registration stays open through the last day.
    assert!(can_register(EventPhase::Underway, None, "2026-12-05", "2026-12-05").is_ok());
    assert!(can_register(EventPhase::Underway, None, "2026-12-05", "2026-12-06").is_err());
}

#[test]
fn the_audience_decides_who_is_admitted_and_a_refusal_is_a_conflict() {
    for (audience, student, staff) in [
        ("everyone", true, true),
        ("students", true, false),
        ("staff", false, true),
    ] {
        assert_eq!(
            audience_admits(audience, Registrant::Student).is_ok(),
            student,
            "{audience}"
        );
        assert_eq!(
            audience_admits(audience, Registrant::Staff).is_ok(),
            staff,
            "{audience}"
        );
    }
    assert_eq!(
        audience_admits("staff", Registrant::Student)
            .unwrap_err()
            .kind(),
        Refusal::Conflict
    );
    assert_eq!(EventError::TitleMissing.kind(), Refusal::Invalid);
}

#[test]
fn people_are_marked_present_only_once_it_has_started() {
    for (phase, ok) in [
        (EventPhase::Draft, false),
        (EventPhase::Upcoming, false),
        (EventPhase::Underway, true),
        (EventPhase::Ended, true),
        (EventPhase::Cancelled, false),
    ] {
        assert_eq!(can_check_in(phase).is_ok(), ok, "{phase:?}");
    }
}

#[test]
fn a_cancelled_event_can_be_neither_edited_published_nor_cancelled_again() {
    assert_eq!(
        can_publish(EventPhase::Cancelled, "2026-12-06", "2026-12-01")
            .unwrap_err()
            .code(),
        "event-state"
    );
    assert!(can_edit(EventPhase::Cancelled).is_err());
    assert!(can_cancel(EventPhase::Cancelled).is_err());
    assert!(can_edit(EventPhase::Ended).is_err());
    assert!(can_cancel(EventPhase::Ended).is_err());
}

proptest! {
    #[test]
    fn a_reason_is_kept_tidy_or_refused_and_never_empty(reason in "\\PC{0,400}") {
        match check_reason(&reason) {
            Ok(kept) => {
                prop_assert!(!kept.is_empty() && kept.trim() == kept && !kept.contains("  "));
                prop_assert!(kept.encode_utf16().count() <= 300);
            }
            Err(error) => {
                let expected = match error {
                    EventError::ReasonMissing => true,
                    EventError::TextTooLong { max, .. } => max == 300,
                    _ => false,
                };
                prop_assert!(expected);
            }
        }
    }
}
