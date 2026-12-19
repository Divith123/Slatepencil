//! Unit tests of the gate's rules.

use domain_core::calendar::{Moment, TimeWindow};

use super::{
    Claimant, HoldReason, PermissionDraft, PickupEffect, PickupGrant, ReleaseAsk, ReleaseDecision,
    authorised_now, bars_now, decide_release, format_pass, name_key, overstayed, pass_problem,
    permission_problems, read_pass, same_person,
};

fn allow(id: &str, name: &str) -> PickupGrant {
    PickupGrant {
        id: id.into(),
        effect: PickupEffect::Allow,
        person_name: name.into(),
        guardian_id: None,
        revoked: false,
        window: TimeWindow::default(),
    }
}

#[test]
fn a_bar_beats_every_permission_the_person_holds() {
    let now = Moment::new("2026-11-06", "10:00");
    let mut bar = allow("b", "meena nair");
    bar.effect = PickupEffect::Deny;
    let grants = [allow("a", "Meena Nair"), bar];
    let ask = ReleaseAsk {
        grants: &grants,
        grant_id: Some("a"),
        name: "Someone Else",
        id_checked: true,
        registered: true,
        already_out: false,
        hold_open: true,
        now: &now,
    };
    assert_eq!(
        decide_release(&ask),
        ReleaseDecision::Hold {
            reason: HoldReason::Barred,
            who: "Meena Nair".into()
        }
    );
}

#[test]
fn a_picked_permission_stands_for_its_own_person() {
    let now = Moment::new("2026-11-06", "10:00");
    let grants = [allow("a", "Meena Nair")];
    let ask = ReleaseAsk {
        grants: &grants,
        grant_id: Some("a"),
        name: "Somebody Else",
        id_checked: true,
        registered: true,
        already_out: false,
        hold_open: false,
        now: &now,
    };
    assert_eq!(
        decide_release(&ask),
        ReleaseDecision::Release {
            grant_id: "a".into(),
            who: "Meena Nair".into()
        }
    );
}

#[test]
fn nothing_is_a_blank_name() {
    assert_eq!(name_key(" - ! "), "");
    let a = Claimant {
        name: "!!",
        guardian_id: None,
    };
    assert!(!same_person(&a, &a));
}

fn ids(list: Vec<&PickupGrant>) -> Vec<&str> {
    list.into_iter().map(|g| g.id.as_str()).collect()
}

fn in_force(id: &str, effect: PickupEffect, name: &str, guardian: Option<&str>) -> PickupGrant {
    PickupGrant {
        effect,
        guardian_id: guardian.map(str::to_owned),
        ..allow(id, name)
    }
}

#[test]
fn only_the_permissions_that_hold_now_authorise() {
    let now = Moment::new("2026-11-02", "14:30");
    let mut weekend = allow("b", "Ravi Rao");
    weekend.window.weekdays = Some(0b100_0001);
    let grants = [allow("a", "Meena Rao"), weekend];
    assert_eq!(ids(authorised_now(&grants, &now)), ["a"]);
    let mut withdrawn = allow("a", "Meena Rao");
    withdrawn.revoked = true;
    assert_eq!(ids(authorised_now(&[withdrawn], &now)), Vec::<&str>::new());
}

#[test]
fn a_bar_counts_only_while_it_is_in_force() {
    let now = Moment::new("2026-11-02", "14:30");
    let permission = in_force(
        "allow",
        PickupEffect::Allow,
        "Meena Rao",
        Some("guardian-1"),
    );
    let barred = |change: &dyn Fn(&mut PickupGrant)| {
        let mut bar = in_force("bar", PickupEffect::Deny, "Meena Rao", Some("guardian-1"));
        change(&mut bar);
        authorised_now(&[permission.clone(), bar], &now).len()
    };
    assert_eq!(
        barred(&|b| b.window.valid_from = Some("2026-11-03".into())),
        1
    );
    assert_eq!(
        barred(&|b| b.window.valid_until = Some("2026-11-01".into())),
        1
    );
    assert_eq!(barred(&|b| b.revoked = true), 1);
    assert_eq!(barred(&|_| {}), 0);
    let grants = [
        in_force(
            "allow",
            PickupEffect::Allow,
            "Meena  RAO",
            Some("guardian-1"),
        ),
        in_force("bar", PickupEffect::Deny, "meena rao", None),
    ];
    assert!(
        authorised_now(&grants, &now).is_empty(),
        "a bar by name too"
    );
    assert_eq!(ids(bars_now(&grants, &now)), ["bar"]);
}

#[test]
fn the_same_person_is_recognised_by_record_or_name_and_never_by_nothing() {
    assert_eq!(name_key("  Meena   Rao. "), "meena rao");
    let by = |a: &str, ga: Option<&str>, b: &str, gb: Option<&str>| {
        same_person(
            &Claimant {
                name: a,
                guardian_id: ga,
            },
            &Claimant {
                name: b,
                guardian_id: gb,
            },
        )
    };
    assert!(by("Meena Rao", None, "meena  rao", None));
    assert!(by("Meena Rao", Some("g"), "M. Rao", Some("g")));
    assert!(!by("Meena Rao", None, "Meena Rai", None));
    assert!(!by("", None, "", None));
    assert!(!by("Meena", Some("a"), "Other", Some("b")));
}

fn ask<'a>(grants: &'a [PickupGrant], now: &'a Moment) -> ReleaseAsk<'a> {
    ReleaseAsk {
        grants,
        grant_id: Some("g1"),
        name: "",
        id_checked: true,
        registered: true,
        already_out: false,
        hold_open: false,
        now,
    }
}

fn reason(decision: &ReleaseDecision) -> Option<HoldReason> {
    match decision {
        ReleaseDecision::Hold { reason, .. } => Some(*reason),
        ReleaseDecision::Release { .. } => None,
    }
}

#[test]
fn a_child_is_only_released_when_every_check_passes() {
    let now = Moment::new("2026-11-02", "14:30");
    let grants = [in_force(
        "g1",
        PickupEffect::Allow,
        "Meena Rao",
        Some("guardian-1"),
    )];
    assert_eq!(
        decide_release(&ask(&grants, &now)),
        ReleaseDecision::Release {
            grant_id: "g1".into(),
            who: "Meena Rao".into()
        }
    );
    let held = |change: &dyn Fn(&mut ReleaseAsk<'_>)| {
        let mut a = ask(&grants, &now);
        change(&mut a);
        reason(&decide_release(&a))
    };
    assert_eq!(
        held(&|a| a.id_checked = false),
        Some(HoldReason::IdNotChecked)
    );
    assert_eq!(
        held(&|a| a.registered = false),
        Some(HoldReason::NotRegistered)
    );
    assert_eq!(
        held(&|a| a.already_out = true),
        Some(HoldReason::AlreadyOut)
    );
    assert_eq!(held(&|a| a.hold_open = true), Some(HoldReason::PendingHold));
    assert_eq!(
        held(&|a| a.grant_id = Some("gone")),
        Some(HoldReason::NotAuthorised)
    );
    assert_eq!(
        held(&|a| {
            a.grant_id = None;
            a.name = "Stranger";
        }),
        Some(HoldReason::NotAuthorised)
    );
    let later = Moment::new("2026-11-02", "16:30");
    let mut windowed = grants.clone();
    windowed[0].window.until_time = Some("15:00".into());
    assert_eq!(
        reason(&decide_release(&ask(&windowed, &later))),
        Some(HoldReason::OutsideWindow)
    );
}

#[test]
fn a_barred_person_is_held_before_anything_else_is_looked_at() {
    let now = Moment::new("2026-11-02", "14:30");
    let grants = [
        in_force("g1", PickupEffect::Allow, "Meena Rao", Some("guardian-1")),
        in_force("bar", PickupEffect::Deny, "Meena Rao", Some("guardian-1")),
    ];
    let mut a = ask(&grants, &now);
    a.registered = true;
    a.hold_open = true;
    a.already_out = true;
    a.id_checked = false;
    assert_eq!(reason(&decide_release(&a)), Some(HoldReason::Barred));
    a.grant_id = None;
    a.name = "meena RAO";
    assert_eq!(
        reason(&decide_release(&a)),
        Some(HoldReason::Barred),
        "named by hand too"
    );
    a.grant_id = Some("g1");
    a.name = "Someone Else";
    assert_eq!(
        reason(&decide_release(&a)),
        Some(HoldReason::Barred),
        "the permission stands for its person"
    );
}

#[test]
fn a_permission_needs_a_person_and_a_reason_for_a_bar() {
    let window = TimeWindow::default();
    let problems = |effect: &str, person: &str, note: &str, w: &TimeWindow| {
        permission_problems(&PermissionDraft {
            effect,
            person_name: person,
            note,
            window: w,
        })
    };
    assert_eq!(
        problems("allow", "Meena Rao", "", &window),
        Vec::<&str>::new()
    );
    assert_eq!(
        problems("deny", "Meena Rao", "Court order, 3 Nov", &window),
        Vec::<&str>::new()
    );
    assert_eq!(
        problems("allow", "  ", "", &window),
        ["Give the name of the person."]
    );
    assert_eq!(
        problems("deny", "Meena Rao", "", &window),
        ["Say why they are barred, so the next person to read it understands."]
    );
    assert_eq!(
        problems("maybe", "Meena Rao", "", &window),
        ["Say whether this person may collect them or is barred."]
    );
}

#[test]
fn a_permissions_window_must_make_sense() {
    let problems = |effect: &str, person: &str, note: &str, w: &TimeWindow| {
        permission_problems(&PermissionDraft {
            effect,
            person_name: person,
            note,
            window: w,
        })
    };
    let days = |from: Option<&str>, until: Option<&str>| TimeWindow {
        valid_from: from.map(str::to_owned),
        valid_until: until.map(str::to_owned),
        ..TimeWindow::default()
    };
    assert_eq!(
        problems("allow", "M", "", &days(Some("2026-02-30"), None)),
        ["Choose a real first day."]
    );
    assert_eq!(
        problems("allow", "M", "", &days(None, Some("soon"))),
        ["Choose a real last day."]
    );
    assert_eq!(
        problems(
            "allow",
            "M",
            "",
            &days(Some("2026-11-05"), Some("2026-11-04"))
        ),
        ["The last day cannot be before the first day."]
    );
    assert_eq!(
        problems(
            "allow",
            "M",
            "",
            &days(Some("2026-11-05"), Some("2026-11-05"))
        ),
        Vec::<&str>::new()
    );
    for mask in [0, 128] {
        let w = TimeWindow {
            weekdays: Some(mask),
            ..TimeWindow::default()
        };
        assert_eq!(
            problems("allow", "M", "", &w),
            ["Choose at least one day of the week."]
        );
    }
    let times = |from: &str, until: &str| TimeWindow {
        from_time: Some(from.into()),
        until_time: Some(until.into()),
        ..TimeWindow::default()
    };
    assert_eq!(
        problems("allow", "M", "", &times("15:00", "15:00")),
        ["The end time must be after the start time."]
    );
    assert_eq!(
        problems("allow", "M", "", &times("14:00", "15:00")),
        Vec::<&str>::new()
    );
}

#[test]
fn a_pass_is_read_however_it_was_typed_and_judged_by_its_day() {
    assert_eq!(read_pass("7kq2-m9xd-4t5v").as_deref(), Some("7KQ2M9XD4T5V"));
    assert_eq!(
        read_pass(" 7KQ2 M9XD 4T5V ").as_deref(),
        Some("7KQ2M9XD4T5V")
    );
    assert_eq!(read_pass("OILOILOILOIL").as_deref(), Some("011011011011"));
    for text in [
        "",
        "7KQ2M9XD4T5",
        "7KQ2M9XD4T5VX",
        "7KQ2M9XD4T5U",
        "7KQ2-M9XD-4T5!",
    ] {
        assert_eq!(read_pass(text), None, "{text:?}");
    }
    assert_eq!(format_pass("7KQ2M9XD4T5V"), "7KQ2-M9XD-4T5V");
    let problem = |status: &str, on: &str| pass_problem(status, on, "2026-11-02", str::to_owned);
    assert_eq!(problem("expected", "2026-11-02"), None);
    assert_eq!(
        problem("used", "2026-11-02").as_deref(),
        Some("That pass has already been used.")
    );
    assert_eq!(
        problem("cancelled", "2026-11-02").as_deref(),
        Some("That visit was called off.")
    );
    assert_eq!(
        problem("expected", "2026-11-07").as_deref(),
        Some("That pass is for 2026-11-07, not today.")
    );
    assert_eq!(
        problem("expected", "2026-11-01").as_deref(),
        Some("That pass was for 2026-11-01 and has run out.")
    );
    assert_eq!(
        problem("used", "2026-11-07").as_deref(),
        Some("That pass has already been used.")
    );
    assert!(overstayed("2026-11-01", "2026-11-02") && !overstayed("2026-11-02", "2026-11-02"));
}
