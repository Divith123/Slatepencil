//! Unit tests of the hostel's rules.

use super::{
    HOSTEL_LIMITS, NightState, away_on, can_cancel, can_decide, leave_nights, leave_problems,
    needs_attention, night_state, nights_counted,
};

#[test]
fn the_nights_of_a_leave_are_the_nights_away_not_the_days_named() {
    assert_eq!(leave_nights("2026-11-06", "2026-11-09"), 3);
    assert_eq!(leave_nights("2026-11-06", "2026-11-07"), 1);
    assert_eq!(leave_nights("2028-02-28", "2028-03-01"), 2, "a leap day");
    assert_eq!(leave_nights("2026-12-30", "2027-01-02"), 3, "a year end");
    for (night, away) in [
        ("2026-11-05", false),
        ("2026-11-06", true),
        ("2026-11-08", true),
        ("2026-11-09", false),
    ] {
        assert_eq!(away_on("2026-11-06", "2026-11-09", night), away, "{night}");
    }
}

#[test]
fn what_the_person_on_duty_recorded_wins_and_nobody_is_safe_by_default() {
    assert_eq!(night_state(Some("present"), true), NightState::Present);
    assert_eq!(night_state(Some("absent"), false), NightState::Absent);
    assert_eq!(night_state(None, true), NightState::OnLeave);
    assert_eq!(night_state(None, false), NightState::Waiting);
}

#[test]
fn a_leave_is_fit_to_save_when_it_starts_today_or_later_and_ends_after_it_starts() {
    let problems = |from: &str, to: &str| leave_problems(from, to, "2026-11-05");
    assert_eq!(problems("2026-11-05", "2026-11-06"), Vec::<String>::new());
    assert_eq!(problems("2026-11-20", "2026-11-23"), Vec::<String>::new());
    assert_eq!(problems("", "2026-11-06"), ["Choose the day they leave."]);
    assert_eq!(
        problems("2026-11-06", "nonsense"),
        ["Choose the day they are back."]
    );
    assert!(
        problems("2026-11-04", "2026-11-06")
            .contains(&"A leave cannot start in the past.".to_owned())
    );
    for to in ["2026-11-08", "2026-11-07"] {
        assert!(
            problems("2026-11-08", to)
                .contains(&"They must be back after the day they leave.".to_owned())
        );
    }
    assert_eq!(problems("2026-11-05", "2027-02-03"), Vec::<String>::new());
    assert_eq!(
        leave_nights("2026-11-05", "2027-02-03"),
        HOSTEL_LIMITS.leave_max_nights
    );
    assert_eq!(
        problems("2026-11-05", "2027-02-04"),
        [format!(
            "A leave can be at most {} nights.",
            HOSTEL_LIMITS.leave_max_nights
        )]
    );
}

#[test]
fn a_leave_is_decided_once_and_called_off_until_it_is_closed() {
    for (status, decide, cancel) in [
        ("requested", true, true),
        ("approved", false, true),
        ("rejected", false, false),
        ("cancelled", false, false),
    ] {
        assert_eq!(
            (can_decide(status), can_cancel(status)),
            (decide, cancel),
            "{status}"
        );
    }
}

#[test]
fn a_night_adds_up_and_flags_the_residents_to_deal_with() {
    use NightState::{Absent, OnLeave, Present, Waiting};
    let counts = nights_counted([Present, Present, Absent, OnLeave, Waiting, Waiting]);
    assert_eq!(
        (
            counts.present,
            counts.absent,
            counts.on_leave,
            counts.waiting
        ),
        (2, 1, 1, 2)
    );
    assert_eq!(nights_counted([]), super::NightCounts::default());
    assert!(needs_attention(Waiting) && needs_attention(Absent));
    assert!(!needs_attention(Present) && !needs_attention(OnLeave));
}
