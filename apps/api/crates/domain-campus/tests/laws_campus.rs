//! Laws of the gate's, the hostel's and transport's rules, stated over generated input: a pass
//! survives being typed, a name is its own key, a leave covers exactly its nights, a night's rows
//! are counted once each, a vehicle never has an impossible number of seats, and a route's stops are
//! numbered without a gap.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::HashSet;

use domain_campus::gate::{format_pass, name_key, new_pass, read_pass};
use domain_campus::hostel::{NightState, away_on, leave_nights, leave_problems, nights_counted};
use domain_campus::transport::{plan_stops, read_route, read_vehicle};
use proptest::prelude::*;
use serde_json::{Value, json};

proptest! {
    #[test]
    fn a_pass_made_from_random_bytes_reads_back_as_itself_however_it_is_typed(
        bytes in proptest::collection::vec(any::<u8>(), 12),
        lower in any::<bool>(),
    ) {
        let pass = new_pass(&bytes);
        prop_assert_eq!(pass.len(), 12);
        let typed = if lower { format_pass(&pass.to_lowercase()) } else { format_pass(&pass) };
        let read = read_pass(&typed);
        // The letters people confuse with digits (I, L, O) are not in the alphabet, so a pass reads back as itself.
        prop_assert_eq!(read.as_deref(), Some(pass.as_str()));
    }

    #[test]
    fn a_name_key_is_a_fixed_point_and_ignores_case_and_spacing(name in "\\PC{0,24}") {
        let key = name_key(&name);
        prop_assert_eq!(name_key(&key), key.clone());
        prop_assert_eq!(name_key(&format!("  {}  ", name.to_uppercase())), name_key(&name.to_uppercase()));
    }

    #[test]
    fn a_leave_covers_exactly_its_nights(start in 0u32..2000, nights in 1u32..120) {
        let day = |n: u32| {
            let date = time::Date::from_ordinal_date(2026, 1).unwrap() + time::Duration::days(i64::from(n));
            format!("{:04}-{:02}-{:02}", date.year(), u8::from(date.month()), date.day())
        };
        let (leaves, returns) = (day(start), day(start + nights));
        prop_assert_eq!(leave_nights(&leaves, &returns), i64::from(nights));
        let away = (0..nights + 3)
            .filter(|offset| away_on(&leaves, &returns, &day(start + offset)))
            .count();
        prop_assert_eq!(away, nights as usize);
        let problems = leave_problems(&leaves, &returns, &leaves);
        prop_assert_eq!(problems.is_empty(), nights <= 90);
    }

    #[test]
    fn every_row_of_a_night_is_counted_once(states in proptest::collection::vec(0u8..4, 0..60)) {
        let rows: Vec<NightState> = states
            .iter()
            .map(|n| match n { 0 => NightState::Present, 1 => NightState::Absent, 2 => NightState::OnLeave, _ => NightState::Waiting })
            .collect();
        let counts = nights_counted(rows.iter().copied());
        prop_assert_eq!(
            counts.present + counts.absent + counts.on_leave + counts.waiting,
            i64::try_from(rows.len()).unwrap()
        );
    }

    #[test]
    fn a_vehicle_has_between_one_and_999_seats_whatever_was_sent(capacity in any::<Option<i64>>(), text in "\\PC{0,6}") {
        for sent in [capacity.map_or(Value::Null, |c| json!(c)), json!(text)] {
            let body = json!({"name": "Bus", "registrationNumber": "x", "capacity": sent});
            let bus = read_vehicle(body.as_object().unwrap()).unwrap();
            prop_assert!((1..=999).contains(&bus.capacity));
        }
    }

    #[test]
    fn a_route_fee_is_never_negative_or_past_the_largest(fee in any::<i64>()) {
        let body = json!({"name": "R", "code": "c", "monthlyFee": fee});
        let route = read_route(body.as_object().unwrap()).unwrap();
        prop_assert!((0..=100_000_000).contains(&route.monthly_fee));
    }

    #[test]
    fn stops_are_numbered_from_zero_without_a_gap_and_at_most_forty(n in 0usize..80) {
        let asked = json!((0..n).map(|_| json!({})).collect::<Vec<_>>());
        let plan = plan_stops(Some(&asked), &HashSet::new());
        prop_assert_eq!(plan.len(), n.min(40));
        for (index, stop) in plan.iter().enumerate() {
            prop_assert_eq!(usize::try_from(stop.position).unwrap(), index);
            prop_assert!(!stop.name.is_empty());
        }
    }
}
