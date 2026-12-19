//! The legacy spec's races: many desks asking at once for the same bed, or for the same resident's
//! several beds. The database is made to fight itself: the invariant is asserted, never who wins.

use http::StatusCode;
use serde_json::json;

use super::{Fx, said, support::join_all, waits_for_row};

async fn slow(f: &Fx, table: &str, when: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "create function slow_{table}() returns trigger language plpgsql as $$ begin perform pg_sleep(0.1); return coalesce(new, old); end $$;
         create trigger slow_{table} {when} on {table} for each row execute function slow_{table}();"
    )))
    .execute(&f.world.owner)
    .await
    .unwrap();
}

pub(crate) async fn many_at_once(f: &Fx) {
    let w = &f.world;
    slow(f, "hostel_allocation", "before insert").await;
    // "gives a bed to only one of many desks asking at once"
    let solo = f.hostel(1, "ONE").await;
    let mut people = Vec::new();
    for n in 0..8 {
        people.push(f.student(&format!("Rival {n}")).await);
    }
    let (bed, people) = (&solo.beds[0], &people);
    let replies = join_all(8, |i| async move { f.check_in(&people[i], bed).await }).await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT && said(r) == "That bed is taken."),
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(f.open_stays(bed).await, 1);

    // "gives a resident only one bed however many desks ask at once"
    let many = f.hostel(6, "SIX").await;
    let resident = f.student("Gauri").await;
    let (resident, beds) = (&resident, &many.beds);
    let replies = join_all(6, |i| async move { f.check_in(resident, &beds[i]).await }).await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT && said(r) == "They already have a bed."),
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_allocation where student_id = '{resident}' and ended_on is null"
            ))
            .await,
        1
    );

    // "lets only one of two residents move into the same free bed at once"
    let trio = f.hostel(3, "TRIO").await;
    let (one, two) = (f.student("Mohan").await, f.student("Neha").await);
    let stay_one = f.housed(&one, &trio.beds[0]).await;
    let stay_two = f.housed(&two, &trio.beds[1]).await;
    let target = &trio.beds[2];
    let (first_stay, second_stay) = (
        stay_one["id"].as_str().unwrap(),
        stay_two["id"].as_str().unwrap(),
    );
    let replies = join_all(2, |i| async move {
        w.post(
            &format!(
                "/v1/hostel/allocations/{}/move",
                if i == 0 { first_stay } else { second_stay }
            ),
            &f.admin,
            &json!({"bedId": target}),
        )
        .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::OK)
            .all(|r| r.status == StatusCode::CONFLICT && said(r) == "That bed is taken.")
    );
    assert_eq!(f.open_stays(target).await, 1);
    // The one who lost is still in the bed they had: a failed move never strands anyone.
    let in_old = f.open_stays(&trio.beds[0]).await + f.open_stays(&trio.beds[1]).await;
    assert_eq!(in_old, 1);
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_allocation where bed_id in ('{}', '{}', '{}') and ended_on is null",
                trio.beds[0], trio.beds[1], trio.beds[2]
            ))
            .await,
        2
    );

    // A bed being given while it is switched off: whichever goes first, nobody is left sleeping in a
    // bed that is off.
    let pair = f.hostel(1, "PAIR").await;
    let sleeper = f.student("Oscar").await;
    let (sleeper, pair_bed) = (&sleeper, &pair.beds[0]);
    let replies = join_all(2, |i| async move {
        if i == 0 {
            f.check_in(sleeper, pair_bed).await
        } else {
            w.patch(
                &format!("/v1/hostel/beds/{pair_bed}"),
                &f.admin,
                &json!({"active": false}),
            )
            .await
        }
    })
    .await;
    let occupied = f.open_stays(pair_bed).await;
    let active: bool = sqlx::query_scalar("select active from hostel_bed where id = $1")
        .bind(pair_bed)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert!(
        occupied != 1 || active,
        "a resident in a bed that is off: {:?}",
        replies
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );

    // A bed being deleted while it is given: either it is given and kept, or it is gone and refused.
    let doomed = f.hostel(1, "DOOM").await;
    let guest = f.student("Pia").await;
    let (guest, doomed_bed) = (&guest, &doomed.beds[0]);
    let replies = join_all(2, |i| async move {
        if i == 0 {
            f.check_in(guest, doomed_bed).await
        } else {
            w.post(
                "/v1/hostel/beds/delete",
                &f.admin,
                &json!({"id": doomed_bed}),
            )
            .await
        }
    })
    .await;
    let bed_left = f
        .world
        .count(&format!(
            "select count(*) from hostel_bed where id = '{doomed_bed}'"
        ))
        .await;
    let stays = f
        .world
        .count(&format!(
            "select count(*) from hostel_allocation where bed_id = '{doomed_bed}'"
        ))
        .await;
    assert!(
        (bed_left == 1 && stays == 1) || (bed_left == 0 && stays == 0),
        "a stay with no bed, or a bed that housed someone and is gone: {bed_left} {stays} {:?}",
        replies
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );

    // "refuses a leave that overlaps one already asked for, even from two desks at once"
    let away = f.hostel(2, "AWAY").await;
    let traveller = f.student("Chetan").await;
    f.housed(&traveller, &away.beds[0]).await;
    slow(f, "hostel_leave", "before insert").await;
    let (from, until) = (f.day(2).await, f.day(6).await);
    let (traveller, from, until) = (&traveller, &from, &until);
    let later = f.day(8).await;
    let later = &later;
    let mid = f.day(4).await;
    let mid = &mid;
    let replies = join_all(3, |i| async move {
        let body = if i == 1 {
            json!({"studentId": traveller, "leavesOn": mid, "returnsOn": later})
        } else {
            json!({"studentId": traveller, "leavesOn": from, "returnsOn": until})
        };
        w.post("/v1/hostel/leaves", &f.admin, &body).await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT
                && said(r) == "They already have a leave that covers some of these nights.")
    );
    // Two desks deciding the same leave: decided once.
    let leave = replies
        .iter()
        .find(|r| r.status == StatusCode::CREATED)
        .unwrap()
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let leave = &leave;
    let replies = join_all(4, |i| async move {
        w.post(
            &format!("/v1/hostel/leaves/{leave}/decision"),
            &f.admin,
            &json!({"decision": if i % 2 == 0 { "approve" } else { "reject" }}),
        )
        .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::OK)
            .all(|r| r.status == StatusCode::CONFLICT
                && said(r) == "That leave has already been decided or called off.")
    );
    // A stay ended twice at once is ended once.
    let ending = f.hostel(1, "ENDS").await;
    let leaver = f.student("Ravi").await;
    let stay = f.housed(&leaver, &ending.beds[0]).await;
    let stay = &stay["id"].as_str().unwrap().to_owned();
    let replies = join_all(4, |_| async move {
        w.post(
            &format!("/v1/hostel/allocations/{stay}/end"),
            &f.admin,
            &json!({}),
        )
        .await
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::OK)
            .all(|r| r.status == StatusCode::CONFLICT && said(r) == "That stay has already ended.")
    );
}

/// The rows each action takes first: while someone else has hold of the row, the action waits for
/// it, and carries on when it is let go.
pub(crate) async fn actions_take_their_row_first(f: &Fx) {
    let w = &f.world;
    let h = f.hostel(3, "LOCK").await;
    // Giving a bed takes hold of the bed.
    let guest = f.student("Guest").await;
    let reply = waits_for_row(f, "hostel_bed", &h.beds[0], f.check_in(&guest, &h.beds[0])).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    // So does a move, into the bed it goes to.
    let path = format!(
        "/v1/hostel/allocations/{}/move",
        reply.body["id"].as_str().unwrap()
    );
    let target = &h.beds[1];
    let moved = waits_for_row(
        f,
        "hostel_bed",
        target,
        w.post(&path, &f.admin, &json!({"bedId": target})),
    )
    .await;
    assert_eq!(moved.status, StatusCode::OK, "{}", moved.body);
    // Switching a bed, a room or a building off takes the beds it reaches.
    for (path, id, table) in [
        (
            format!("/v1/hostel/beds/{}", h.beds[2]),
            h.beds[2].clone(),
            "hostel_bed",
        ),
        (
            format!("/v1/hostel/rooms/{}", h.room),
            h.beds[2].clone(),
            "hostel_bed",
        ),
        (
            format!("/v1/hostel/buildings/{}", h.building),
            h.beds[2].clone(),
            "hostel_bed",
        ),
    ] {
        let reply = waits_for_row(
            f,
            table,
            &id,
            w.patch(&path, &f.admin, &json!({"active": false})),
        )
        .await;
        assert!(
            reply.status == StatusCode::OK || reply.status == StatusCode::CONFLICT,
            "{path}: {}",
            reply.body
        );
    }
    // Deleting takes the beds, so a stay cannot begin between the count and the delete.
    let spare = f.hostel(1, "SPARE").await;
    let reply = waits_for_row(
        f,
        "hostel_bed",
        &spare.beds[0],
        w.post(
            "/v1/hostel/beds/delete",
            &f.admin,
            &json!({"id": spare.beds[0]}),
        ),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    // Ending a stay takes hold of the stay.
    let stay = reply_stay(f, "Ender").await;
    let reply = waits_for_row(
        f,
        "hostel_allocation",
        &stay,
        w.post(
            &format!("/v1/hostel/allocations/{stay}/end"),
            &f.admin,
            &json!({}),
        ),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

async fn reply_stay(f: &Fx, name: &str) -> String {
    let h = f.hostel(1, &format!("S{name}")).await;
    let who = f.student(name).await;
    f.housed(&who, &h.beds[0]).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}
