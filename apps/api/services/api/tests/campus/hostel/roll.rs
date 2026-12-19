//! "tonight's roll" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

fn counts(roll: &Value) -> Value {
    roll["counts"].clone()
}

pub(crate) async fn tonights_roll(f: &Fx) {
    let w = &f.world;
    // "starts with nobody accounted for, and counts what the person on duty records"
    let h = f.hostel(3, "BLK").await;
    let mut ids = Vec::new();
    for (index, name) in ["Sana", "Tara", "Uma"].iter().enumerate() {
        let id = f.student(name).await;
        f.housed(&id, &h.beds[index]).await;
        ids.push(id);
    }
    let before = w.get("/v1/hostel/roll-call", &f.admin).await;
    assert_eq!(before.status, StatusCode::OK, "{}", before.body);
    assert_eq!(before.body["night"], json!(f.day(0).await));
    assert_eq!(
        counts(&before.body),
        json!({"present": 0, "absent": 0, "onLeave": 0, "waiting": 3})
    );
    let states: Vec<&str> = before.body["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["waiting", "waiting", "waiting"]);
    let row = &before.body["rows"][0];
    assert_eq!(row["buildingName"], "Block BLK");
    assert_eq!(row["roomLabel"], "101");
    assert_eq!(row["bedLabel"], "1");
    assert_eq!(row["studentName"], "Sana");
    assert_eq!(row["note"], "");

    let present = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": ids[0], "status": "present"}),
        )
        .await;
    assert_eq!(present.status, StatusCode::OK, "{}", present.body);
    assert_eq!(present.body["state"], "present");
    assert_eq!(present.body["studentId"], json!(ids[0]));
    w.post(
        "/v1/hostel/roll-call",
        &f.admin,
        &json!({"studentId": ids[1], "status": "absent", "note": "Not in the room"}),
    )
    .await;
    let after = w.get("/v1/hostel/roll-call", &f.admin).await;
    assert_eq!(
        counts(&after.body),
        json!({"present": 1, "absent": 1, "onLeave": 0, "waiting": 1})
    );
    let absent = after.body["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["studentId"] == json!(ids[1]))
        .unwrap();
    assert_eq!(absent["note"], "Not in the room");
    assert_eq!(absent["state"], "absent");

    // "keeps one mark per resident and night, the later one winning"
    let uma = &ids[2];
    let both = super::support::join_all(2, |i| async move {
        w.post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": uma, "status": if i == 0 { "present" } else { "absent" }}),
        )
        .await
    })
    .await;
    assert!(both.iter().all(|r| r.status == StatusCode::OK));
    let last = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": ids[2], "status": "present"}),
        )
        .await;
    assert_eq!(last.body["state"], "present");
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_roll_call where student_id = '{}'",
                ids[2]
            ))
            .await,
        1
    );
    // A later mark replaces the note too.
    let renoted = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": ids[1], "status": "present", "note": "Found"}),
        )
        .await;
    assert_eq!(
        (renoted.body["state"].clone(), renoted.body["note"].clone()),
        (json!("present"), json!("Found"))
    );
    let blank = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": ids[1], "status": "absent"}),
        )
        .await;
    assert_eq!(blank.body["note"], "");

    // "only rolls someone who sleeps in the hostel now"
    let outsider = f.student("Wasim").await;
    let left = f.student("Xena").await;
    let extra = f.hostel(1, "XTRA").await;
    f.housed(&left, &extra.beds[0]).await;
    let reply = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": outsider, "status": "present"}),
        )
        .await;
    assert_eq!(
        (reply.status, said(&reply)),
        (
            StatusCode::NOT_FOUND,
            "That person is not living in the hostel."
        )
    );
    let sentences = [
        (json!({"status": "present"}), "Choose a resident."),
        (
            json!({"studentId": ids[0], "status": "maybe"}),
            "Mark them present or absent.",
        ),
        (
            json!({"studentId": ids[0], "status": "present", "note": "x".repeat(301)}),
            "Keep the note under 300 characters.",
        ),
    ];
    for (body, sentence) in sentences {
        let reply = w.post("/v1/hostel/roll-call", &f.admin, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_roll_call where student_id = '{outsider}'"
            ))
            .await,
        0
    );

    // "can be read for one building"
    let south = f.hostel(1, "SOUTH").await;
    let b = f.student("Bela").await;
    f.housed(&b, &south.beds[0]).await;
    let only = w
        .get(
            &format!("/v1/hostel/roll-call?buildingId={}", south.building),
            &f.admin,
        )
        .await;
    let rows: Vec<&Value> = only.body["rows"].as_array().unwrap().iter().collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["studentId"], json!(b));
    assert_eq!(
        counts(&only.body),
        json!({"present": 0, "absent": 0, "onLeave": 0, "waiting": 1})
    );
    let bad = w
        .get("/v1/hostel/roll-call?buildingId=nope", &f.admin)
        .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    // Once a resident has left, they are not on the roll.
    let stay_id: String =
        sqlx::query_scalar("select id from hostel_allocation where student_id = $1")
            .bind(&left)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    w.post(
        &format!("/v1/hostel/allocations/{stay_id}/end"),
        &f.admin,
        &json!({}),
    )
    .await;
    let reply = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": left, "status": "present"}),
        )
        .await;
    assert_eq!(
        (reply.status, said(&reply)),
        (
            StatusCode::NOT_FOUND,
            "That person is not living in the hostel."
        )
    );
    let all = w.get("/v1/hostel/roll-call", &f.admin).await;
    assert!(
        all.body["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["studentId"] != json!(left))
    );

    // "shows an approved leave as away, and does not let that resident be called absent"
    let away = f.student("Yash").await;
    let free = f.hostel(1, "LEAVE").await;
    f.housed(&away, &free.beds[0]).await;
    let leave = f.ask_leave(&away, 0, 2).await;
    assert_eq!(leave.status, StatusCode::CREATED, "{}", leave.body);
    let leave_id = leave.body["id"].as_str().unwrap();
    let before = w.get("/v1/hostel/roll-call", &f.admin).await;
    assert_eq!(
        before.body["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["studentId"] == json!(away))
            .unwrap()["state"],
        "waiting",
        "asked for, not yet approved: still has to be accounted for"
    );
    let approved = w
        .post(
            &format!("/v1/hostel/leaves/{leave_id}/decision"),
            &f.admin,
            &json!({"decision": "approve"}),
        )
        .await;
    assert_eq!(approved.status, StatusCode::OK, "{}", approved.body);
    let on_leave = w.get("/v1/hostel/roll-call", &f.admin).await;
    assert_eq!(counts(&on_leave.body)["onLeave"], 1);
    let refused = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": away, "status": "absent"}),
        )
        .await;
    assert_eq!(refused.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&refused),
        "They are on an approved leave tonight, so they cannot be marked absent."
    );
    // Back early: the person on duty has the last word.
    let early = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": away, "status": "present"}),
        )
        .await;
    assert_eq!(early.body["state"], "present");
    // Called off, the leave stops covering the night.
    sqlx::query("delete from hostel_roll_call where student_id = $1")
        .bind(&away)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let cancelled = w
        .post(
            &format!("/v1/hostel/leaves/{leave_id}/cancel"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(cancelled.status, StatusCode::OK, "{}", cancelled.body);
    assert_eq!(
        counts(&w.get("/v1/hostel/roll-call", &f.admin).await.body)["onLeave"],
        0
    );
    // A leave that starts tomorrow does not cover tonight.
    let later = f.ask_leave(&away, 1, 3).await;
    w.post(
        &format!(
            "/v1/hostel/leaves/{}/decision",
            later.body["id"].as_str().unwrap()
        ),
        &f.admin,
        &json!({"decision": "approve"}),
    )
    .await;
    assert_eq!(
        counts(&w.get("/v1/hostel/roll-call", &f.admin).await.body)["onLeave"],
        0
    );
}

/// A night belongs to the day it begins on at the school, not in UTC: the roll, the stays and the
/// leaves all agree. A zone the database does not know is read as UTC.
pub(crate) async fn the_night_is_the_schools(f: &Fx) {
    let w = &f.world;
    let h = f.hostel(1, "ZONE").await;
    let resident = f.student("Zed").await;
    for (zone, read_as) in [
        ("Pacific/Auckland", "Pacific/Auckland"),
        ("America/Los_Angeles", "America/Los_Angeles"),
        ("Mars/Base", "UTC"),
    ] {
        sqlx::query("update workspace set timezone = $1 where id = $2")
            .bind(zone)
            .bind(super::A)
            .execute(&f.world.owner)
            .await
            .unwrap();
        let there: String = sqlx::query_scalar("select (now() at time zone $1)::date::text")
            .bind(read_as)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
        let night = w.get("/v1/hostel/roll-call", &f.admin).await;
        assert_eq!(night.body["night"], json!(there), "{zone}");
        if zone == "Pacific/Auckland" {
            // A stay may begin today there, and not tomorrow.
            let reply = w
                .post(
                    "/v1/hostel/allocations",
                    &f.admin,
                    &json!({"studentId": resident, "bedId": h.beds[0], "startedOn": there}),
                )
                .await;
            assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
            assert_eq!(reply.body["startedOn"], json!(there));
        }
        let tomorrow: String =
            sqlx::query_scalar("select ((now() at time zone $1)::date + 1)::text")
                .bind(read_as)
                .fetch_one(&f.world.owner)
                .await
                .unwrap();
        let leave = w
            .post(
                "/v1/hostel/leaves",
                &f.admin,
                &json!({"studentId": resident, "leavesOn": there, "returnsOn": tomorrow}),
            )
            .await;
        assert_eq!(leave.status, StatusCode::CREATED, "{zone}: {}", leave.body);
        let off = w
            .post(
                &format!(
                    "/v1/hostel/leaves/{}/cancel",
                    leave.body["id"].as_str().unwrap()
                ),
                &f.admin,
                &json!({}),
            )
            .await;
        assert_eq!(off.status, StatusCode::OK, "{zone}: {}", off.body);
    }
}
