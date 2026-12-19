//! Events end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case states something a school relies on: a draft is private, a place is never given twice,
//! the waiting list is served in order, a retried create makes one event, a stale tab overwrites
//! nothing, and one institution never sees another's.

#![allow(
    clippy::cloned_ref_to_slice_refs,
    clippy::items_after_statements,
    clippy::needless_pass_by_value,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/comms/mod.rs"]
mod kit;
#[path = "../support/mod.rs"]
mod support;

use http::StatusCode;
use kit::{A, Fx, Person, calm, fail_inserts, send, slow_inserts, uuid};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, join_all};

/// A day relative to today at the school, `YYYY-MM-DD`.
async fn day(fx: &Fx, offset: i32) -> String {
    sqlx::query_scalar(
        "select ((now() at time zone case when exists (select 1 from pg_timezone_names where name = w.timezone)
                                          then w.timezone else 'UTC' end)::date + $2)::text
           from workspace w where w.id = $1",
    )
    .bind(A)
    .bind(offset)
    .fetch_one(&fx.world.owner)
    .await
    .unwrap()
}

fn with(mut base: Value, over: Value) -> Value {
    for (key, value) in over.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

/// Writes an event as `by` and returns its id.
async fn make(fx: &Fx, by: &Person, over: Value) -> String {
    let (start, end) = (day(fx, 7).await, day(fx, 8).await);
    let body = with(
        json!({"title": "Sports day", "startsOn": start, "endsOn": end}),
        over,
    );
    let reply = fx.world.post("/v1/events", &by.cookie, &body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["event"]["id"].as_str().unwrap().to_owned()
}

async fn publish(fx: &Fx, id: &str) -> Reply {
    fx.world
        .post(
            &format!("/v1/events/{id}/publish"),
            &fx.admin.cookie,
            &json!({}),
        )
        .await
}

async fn event(fx: &Fx, by: &Person, id: &str) -> Value {
    let reply = fx.world.get(&format!("/v1/events/{id}"), &by.cookie).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["event"].clone()
}

/// Makes a student of the school and returns the id.
async fn pupil(fx: &Fx, n: u32) -> String {
    let id = uuid(3, n);
    sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id) values ($1, $2, $3, 'Rao', $4)")
        .bind(&id)
        .bind(A)
        .bind(format!("Pupil{n}"))
        .bind(&fx.class_a)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    id
}

async fn teacher(fx: &Fx, n: u32) -> String {
    let id = uuid(4, n);
    sqlx::query("insert into staff_member (id, workspace_id, first_name, last_name) values ($1, $2, $3, 'Iyer')")
        .bind(&id)
        .bind(A)
        .bind(format!("Teacher{n}"))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    id
}

async fn register(fx: &Fx, event: &str, student: &str) -> Reply {
    fx.world
        .post(
            &format!("/v1/events/{event}/registrations"),
            &fx.desk.cookie,
            &json!({"studentId": student}),
        )
        .await
}

async fn enrol(fx: &Fx, event: &str, body: Value) -> Reply {
    fx.world
        .post(
            &format!("/v1/events/{event}/registrations"),
            &fx.desk.cookie,
            &body,
        )
        .await
}

async fn people(fx: &Fx, event: &str) -> Value {
    let reply = fx
        .world
        .get(
            &format!("/v1/events/{event}/registrations"),
            &fx.desk.cookie,
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

fn statuses(list: &Value) -> Vec<String> {
    list["registrations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["status"].as_str().unwrap().to_owned())
        .collect()
}

async fn writing_an_event_says_what_is_missing(fx: &Fx) {
    let (start, end, before) = (day(fx, 7).await, day(fx, 8).await, day(fx, 6).await);
    let base = json!({"title": "Open day", "startsOn": start, "endsOn": end});
    let refused = |over: Value, said: &'static str| {
        let body = with(base.clone(), over);
        async move {
            let reply = fx.world.post("/v1/events", &fx.author.cookie, &body).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);
            assert!(
                reply.body["detail"].as_str().unwrap().contains(said),
                "{}",
                reply.body
            );
        }
    };
    refused(json!({"title": "   "}), "Give the event a title").await;
    refused(json!({"title": "x".repeat(121)}), "under 120").await;
    refused(json!({"kind": "party"}), "event or a competition").await;
    refused(json!({"audience": "parents"}), "who the event is for").await;
    refused(json!({"startsOn": "2026-02-30"}), "real day").await;
    refused(json!({"endsOn": before}), "cannot end before it starts").await;
    refused(json!({"startTime": "9:30"}), "hours and minutes").await;
    refused(json!({"endTime": "17:00"}), "start time as well").await;
    refused(
        json!({"startsOn": start, "endsOn": start, "startTime": "10:00", "endTime": "09:00"}),
        "cannot end before",
    )
    .await;
    refused(json!({"capacity": 0}), "from 1 to").await;
    refused(json!({"closesOn": day(fx, 9).await}), "close on or before").await;
    refused(json!({"title": 5}), "title must be").await;
    refused(json!({"clubId": uuid(9, 9)}), "Choose a club").await;
    let none = fx.world.count("select count(*) from event").await;
    assert_eq!(none, 0, "no refused request left an event behind");
    let only_a_start = fx
        .world
        .post(
            "/v1/events",
            &fx.author.cookie,
            &json!({"title": "One day", "startsOn": start}),
        )
        .await;
    assert_eq!(only_a_start.status, StatusCode::CREATED);
    assert_eq!(
        only_a_start.body["event"]["endsOn"],
        json!(start),
        "an event given only a start is a one-day event"
    );
    assert_eq!(only_a_start.body["event"]["phase"], json!("draft"));
}

async fn a_draft_is_for_those_who_change_events_and_listing_hides_it(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Secret plans"})).await;
    assert_eq!(
        event(fx, &fx.author, &id).await["title"],
        json!("Secret plans")
    );
    let hidden = fx
        .world
        .get(&format!("/v1/events/{id}"), &fx.reader.cookie)
        .await;
    assert_eq!(
        hidden.status,
        StatusCode::NOT_FOUND,
        "a draft is not found, never forbidden"
    );
    let list = fx
        .world
        .get("/v1/events?limit=200", &fx.reader.cookie)
        .await;
    assert!(
        list.body["events"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["id"] != json!(id))
    );
    let list = fx
        .world
        .get("/v1/events?limit=200", &fx.author.cookie)
        .await;
    assert!(
        list.body["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == json!(id))
    );
    publish(fx, &id).await;
    assert_eq!(
        event(fx, &fx.reader, &id).await["phase"],
        json!("upcoming"),
        "published, it is everyone's to see"
    );
}

async fn publishing_and_cancelling_follow_the_state_of_the_event(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Quiz"})).await;
    let reason = fx
        .world
        .post(
            &format!("/v1/events/{id}/cancel"),
            &fx.admin.cookie,
            &json!({"reason": "Rain"}),
        )
        .await;
    assert_eq!(
        reason.status,
        StatusCode::CONFLICT,
        "a draft is deleted, not cancelled"
    );
    assert_eq!(publish(fx, &id).await.status, StatusCode::OK);
    let again = publish(fx, &id).await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "event-state")
    );
    let none = fx
        .world
        .post(
            &format!("/v1/events/{id}/cancel"),
            &fx.admin.cookie,
            &json!({}),
        )
        .await;
    assert_eq!(none.status, StatusCode::BAD_REQUEST, "{}", none.body);
    assert!(none.body["detail"].as_str().unwrap().contains("Say why"));
    let published = fx
        .world
        .delete(&format!("/v1/events/{id}"), &fx.admin.cookie)
        .await;
    assert_eq!(
        published.status,
        StatusCode::CONFLICT,
        "a published event is cancelled, not deleted"
    );
    let called_off = fx
        .world
        .post(
            &format!("/v1/events/{id}/cancel"),
            &fx.admin.cookie,
            &json!({"reason": "  Heavy   rain "}),
        )
        .await;
    assert_eq!(called_off.status, StatusCode::OK, "{}", called_off.body);
    assert_eq!(
        (
            called_off.body["event"]["phase"].as_str(),
            called_off.body["event"]["cancelReason"].as_str()
        ),
        (Some("cancelled"), Some("Heavy rain"))
    );
    let twice = fx
        .world
        .post(
            &format!("/v1/events/{id}/cancel"),
            &fx.admin.cookie,
            &json!({"reason": "again"}),
        )
        .await;
    assert_eq!(twice.status, StatusCode::CONFLICT);
    let edit = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.admin.cookie,
            &json!({"title": "Changed"}),
        )
        .await;
    assert_eq!(
        edit.status,
        StatusCode::CONFLICT,
        "a cancelled event cannot be changed"
    );
    let republish = publish(fx, &id).await;
    assert_eq!(republish.status, StatusCode::CONFLICT);
    assert_eq!(
        fx.world
            .delete(&format!("/v1/events/{id}"), &fx.admin.cookie)
            .await
            .status,
        StatusCode::OK,
        "a cancelled one can be deleted"
    );
    assert_eq!(
        fx.world
            .get(&format!("/v1/events/{id}"), &fx.admin.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let past = make(
        fx,
        &fx.author,
        json!({"title": "Yesterday", "startsOn": day(fx, -3).await, "endsOn": day(fx, -2).await}),
    )
    .await;
    let late = publish(fx, &past).await;
    assert_eq!(
        late.status,
        StatusCode::CONFLICT,
        "its last day has passed: {}",
        late.body
    );
}

async fn registering_gives_a_place_and_a_retry_changes_nothing(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Concert", "capacity": 50})).await;
    publish(fx, &id).await;
    let first = register(fx, &id, &fx.asha).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let entry = first.body["registration"].clone();
    assert_eq!(
        (
            entry["status"].as_str(),
            entry["kind"].as_str(),
            entry["name"].as_str()
        ),
        (Some("registered"), Some("student"), Some("Asha Rao"))
    );
    let retry = register(fx, &id, &fx.asha).await;
    assert_eq!(retry.status, StatusCode::OK);
    assert_eq!(retry.headers.get("idempotent-replay").unwrap(), "true");
    assert_eq!(
        retry.body["registration"]["id"], entry["id"],
        "the same entry, not a second one"
    );
    let staff = teacher(fx, 1).await;
    let member = fx
        .world
        .post(
            &format!("/v1/events/{id}/registrations"),
            &fx.desk.cookie,
            &json!({"staffId": staff}),
        )
        .await;
    assert_eq!(
        (member.status, member.body["registration"]["kind"].as_str()),
        (StatusCode::CREATED, Some("staff"))
    );
    assert_eq!(
        fx.world
            .count("select count(*) from event_registration")
            .await,
        2
    );
    let counted = event(fx, &fx.desk, &id).await;
    assert_eq!(
        (
            counted["registered"].as_i64(),
            counted["waitlisted"].as_i64()
        ),
        (Some(2), Some(0))
    );
    let named = |body: Value| enrol(fx, &id, body);
    assert_eq!(named(json!({})).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        named(json!({"studentId": fx.asha, "staffId": staff}))
            .await
            .status,
        StatusCode::BAD_REQUEST,
        "exactly one person"
    );
    assert_eq!(
        named(json!({"studentId": "not-an-id"})).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        named(json!({"studentId": uuid(7, 7)})).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        named(json!({"studentId": fx.chitra})).await.status,
        StatusCode::NOT_FOUND,
        "another institution's student is not found, never forbidden"
    );
}

async fn the_audience_and_the_calendar_decide_who_may_register(fx: &Fx) {
    let students = make(
        fx,
        &fx.author,
        json!({"title": "Pupils only", "audience": "students"}),
    )
    .await;
    let team = make(
        fx,
        &fx.author,
        json!({"title": "Staff only", "audience": "staff"}),
    )
    .await;
    let draft = make(fx, &fx.author, json!({"title": "Draft"})).await;
    let closed = make(
        fx,
        &fx.author,
        json!({"title": "Closed", "closesOn": day(fx, -1).await}),
    )
    .await;
    for id in [&students, &team, &closed] {
        publish(fx, id).await;
    }
    let staff = teacher(fx, 2).await;
    assert_eq!(
        enrol(fx, &students, json!({"studentId": fx.asha}))
            .await
            .status,
        StatusCode::CREATED
    );
    let not_staff = enrol(fx, &students, json!({"staffId": staff})).await;
    assert_eq!(
        (not_staff.status, not_staff.code()),
        (StatusCode::CONFLICT, "not-for-them")
    );
    assert_eq!(
        enrol(fx, &team, json!({"staffId": staff})).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        enrol(fx, &team, json!({"studentId": fx.asha})).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        enrol(fx, &draft, json!({"studentId": fx.asha}))
            .await
            .status,
        StatusCode::CONFLICT,
        "a draft takes no registrations"
    );
    let late = enrol(fx, &closed, json!({"studentId": fx.asha})).await;
    assert_eq!(
        (late.status, late.code()),
        (StatusCode::CONFLICT, "event-state")
    );
    sqlx::query("update student set status = 'left' where id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let left = enrol(fx, &students, json!({"studentId": fx.bala})).await;
    assert_eq!(
        (left.status, left.code()),
        (StatusCode::CONFLICT, "not-active")
    );
    sqlx::query("update student set status = 'active' where id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
}

async fn the_waiting_list_is_served_in_order_as_places_free_up(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Final", "capacity": 2})).await;
    publish(fx, &id).await;
    let pupils = [
        pupil(fx, 10).await,
        pupil(fx, 11).await,
        pupil(fx, 12).await,
        pupil(fx, 13).await,
    ];
    let mut entries = Vec::new();
    for p in &pupils {
        let reply = register(fx, &id, p).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
        entries.push(
            reply.body["registration"]["id"]
                .as_str()
                .unwrap()
                .to_owned(),
        );
    }
    assert_eq!(
        statuses(&people(fx, &id).await),
        ["registered", "registered", "waitlisted", "waitlisted"]
    );
    let gone = fx
        .world
        .delete(
            &format!("/v1/events/{id}/registrations/{}", entries[0]),
            &fx.desk.cookie,
        )
        .await;
    assert_eq!(
        (gone.status, gone.body["promoted"].as_i64()),
        (StatusCode::OK, Some(1))
    );
    let after = people(fx, &id).await;
    assert_eq!(statuses(&after), ["registered", "registered", "waitlisted"]);
    assert_eq!(
        after["registrations"][1]["id"],
        json!(entries[2]),
        "the one who waited longest was given the place"
    );
    let leaves_the_queue = fx
        .world
        .delete(
            &format!("/v1/events/{id}/registrations/{}", entries[3]),
            &fx.desk.cookie,
        )
        .await;
    assert_eq!(
        leaves_the_queue.body["promoted"].as_i64(),
        Some(0),
        "leaving the queue frees nothing"
    );
    let too_small = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.desk.cookie,
            &json!({"capacity": 1}),
        )
        .await;
    assert_eq!(
        (too_small.status, too_small.code()),
        (StatusCode::CONFLICT, "capacity-below-registered")
    );
    let bigger = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.desk.cookie,
            &json!({"capacity": 5}),
        )
        .await;
    assert_eq!(bigger.status, StatusCode::OK, "{}", bigger.body);
    let unlimited = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.desk.cookie,
            &json!({"capacity": null}),
        )
        .await;
    assert_eq!(unlimited.body["event"]["capacity"], Value::Null);
    let counted = event(fx, &fx.desk, &id).await;
    assert_eq!(
        (
            counted["registered"].as_i64(),
            counted["waitlisted"].as_i64()
        ),
        (Some(2), Some(0))
    );
    let small = make(fx, &fx.author, json!({"title": "Tiny", "capacity": 1})).await;
    publish(fx, &small).await;
    register(fx, &small, &pupils[0]).await;
    let waiting = register(fx, &small, &pupils[1]).await;
    assert_eq!(waiting.body["registration"]["status"], json!("waitlisted"));
    fx.world
        .patch(
            &format!("/v1/events/{small}"),
            &fx.desk.cookie,
            &json!({"capacity": 2}),
        )
        .await;
    assert_eq!(
        statuses(&people(fx, &small).await),
        ["registered", "registered"],
        "a larger capacity gives the waiting their places"
    );
}

async fn being_present_needs_a_place_and_a_started_event(fx: &Fx) {
    let soon = make(fx, &fx.author, json!({"title": "Next week"})).await;
    publish(fx, &soon).await;
    let entry = register(fx, &soon, &fx.asha).await.body["registration"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let path =
        |event: &str, entry: &str| format!("/v1/events/{event}/registrations/{entry}/attendance");
    let early = send(
        &fx.world,
        "PUT",
        &path(&soon, &entry),
        &fx.desk.cookie,
        &json!({"present": true}),
    )
    .await;
    assert_eq!(
        (early.status, early.code()),
        (StatusCode::CONFLICT, "event-state"),
        "{}",
        early.body
    );
    let today = day(fx, 0).await;
    let now = make(
        fx,
        &fx.author,
        json!({"title": "Today", "startsOn": today, "endsOn": today, "capacity": 1}),
    )
    .await;
    publish(fx, &now).await;
    let placed = register(fx, &now, &fx.asha).await.body["registration"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let waiting = register(fx, &now, &fx.bala).await.body["registration"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let marked = send(
        &fx.world,
        "PUT",
        &path(&now, &placed),
        &fx.desk.cookie,
        &json!({"present": true}),
    )
    .await;
    assert_eq!(marked.status, StatusCode::OK, "{}", marked.body);
    assert!(marked.body["registration"]["checkedInAt"].is_string());
    let again = send(
        &fx.world,
        "PUT",
        &path(&now, &placed),
        &fx.desk.cookie,
        &json!({"present": true}),
    )
    .await;
    assert_eq!(
        again.body["registration"]["checkedInAt"], marked.body["registration"]["checkedInAt"],
        "marking twice keeps the first time"
    );
    assert_eq!(event(fx, &fx.desk, &now).await["present"].as_i64(), Some(1));
    let queued = send(
        &fx.world,
        "PUT",
        &path(&now, &waiting),
        &fx.desk.cookie,
        &json!({"present": true}),
    )
    .await;
    assert_eq!(
        queued.status,
        StatusCode::CONFLICT,
        "someone waiting cannot be marked present"
    );
    let bad = send(
        &fx.world,
        "PUT",
        &path(&now, &placed),
        &fx.desk.cookie,
        &json!({}),
    )
    .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let back = send(
        &fx.world,
        "PUT",
        &path(&now, &placed),
        &fx.desk.cookie,
        &json!({"present": false}),
    )
    .await;
    assert_eq!(back.body["registration"]["checkedInAt"], Value::Null);
    let timeline: i64 = sqlx::query_scalar("select count(*) from record_activity where target_id = $1 and kind in ('event.attended', 'event.absence-corrected')")
        .bind(&fx.asha)
        .fetch_one(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        timeline, 2,
        "the mark and its correction are on the student's own record, once each"
    );
}

async fn an_event_that_is_over_is_a_record_nobody_rewrites(fx: &Fx) {
    let id = uuid(5, 1);
    sqlx::query("insert into event (id, workspace_id, title, starts_on, ends_on, status, published_at) values ($1, $2, 'Last term', $3::date, $4::date, 'published', now())")
        .bind(&id)
        .bind(A)
        .bind(day(fx, -9).await)
        .bind(day(fx, -8).await)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    sqlx::query("insert into event_registration (id, workspace_id, event_id, student_id) values ($1, $2, $3, $4)")
        .bind(uuid(5, 2))
        .bind(A)
        .bind(&id)
        .bind(&fx.asha)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(event(fx, &fx.desk, &id).await["phase"], json!("ended"));
    assert_eq!(event(fx, &fx.desk, &id).await["canEdit"], json!(false));
    for reply in [
        fx.world
            .patch(
                &format!("/v1/events/{id}"),
                &fx.admin.cookie,
                &json!({"title": "Rewritten"}),
            )
            .await,
        fx.world
            .delete(&format!("/v1/events/{id}"), &fx.admin.cookie)
            .await,
        fx.world
            .post(
                &format!("/v1/events/{id}/cancel"),
                &fx.admin.cookie,
                &json!({"reason": "late"}),
            )
            .await,
        fx.world
            .delete(
                &format!("/v1/events/{id}/registrations/{}", uuid(5, 2)),
                &fx.admin.cookie,
            )
            .await,
        register(fx, &id, &fx.bala).await,
    ] {
        assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
    }
    let ended = fx
        .world
        .get("/v1/events?phase=ended&limit=200", &fx.desk.cookie)
        .await;
    assert!(
        ended.body["events"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["phase"] == json!("ended"))
    );
    assert!(
        ended.body["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == json!(id))
    );
    let present = send(
        &fx.world,
        "PUT",
        &format!("/v1/events/{id}/registrations/{}/attendance", uuid(5, 2)),
        &fx.desk.cookie,
        &json!({"present": true}),
    )
    .await;
    assert_eq!(
        present.status,
        StatusCode::OK,
        "attendance of an event that is over may still be recorded: {}",
        present.body
    );
}

async fn a_stale_tab_overwrites_nothing(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Fair"})).await;
    let revision = event(fx, &fx.author, &id).await["revision"]
        .as_i64()
        .unwrap();
    let mine = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.author.cookie,
            &json!({"title": "Science fair", "revision": revision}),
        )
        .await;
    assert_eq!(mine.status, StatusCode::OK, "{}", mine.body);
    assert_eq!(mine.body["event"]["revision"].as_i64(), Some(revision + 1));
    let stale = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.desk.cookie,
            &json!({"venue": "Hall", "revision": revision}),
        )
        .await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::CONFLICT, "event-changed")
    );
    assert_eq!(
        event(fx, &fx.author, &id).await["venue"],
        json!(""),
        "the stale change did not land"
    );
    let blind = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.desk.cookie,
            &json!({"venue": "Hall"}),
        )
        .await;
    assert_eq!(
        blind.status,
        StatusCode::OK,
        "a change that names no revision is allowed"
    );
    let kept = event(fx, &fx.author, &id).await;
    assert_eq!(
        (kept["title"].as_str(), kept["venue"].as_str()),
        (Some("Science fair"), Some("Hall")),
        "a field left out stays as it is"
    );
    let cleared = fx.world.patch(&format!("/v1/events/{id}"), &fx.author.cookie, &json!({"venue": null, "startTime": "09:00", "endTime": "12:00", "startsOn": kept["startsOn"], "endsOn": kept["startsOn"]})).await;
    assert_eq!(
        (cleared.status, cleared.body["event"]["venue"].as_str()),
        (StatusCode::OK, Some(""))
    );
    let backwards = fx
        .world
        .patch(
            &format!("/v1/events/{id}"),
            &fx.author.cookie,
            &json!({"endsOn": day(fx, 1).await}),
        )
        .await;
    assert_eq!(
        backwards.status,
        StatusCode::BAD_REQUEST,
        "a change is judged against the whole event"
    );
}

async fn a_retried_create_makes_one_event(fx: &Fx) {
    let (start, end) = (day(fx, 14).await, day(fx, 15).await);
    let body = json!({"title": "Retried", "startsOn": start, "endsOn": end});
    let post = |key: &'static str, body: Value| {
        let cookie = fx.author.cookie.clone();
        let router = fx.world.router.clone();
        async move {
            use axum::body::Body;
            use http_body_util::BodyExt;
            use tower::ServiceExt;
            let request = http::Request::builder()
                .method("POST")
                .uri("/v1/events")
                .header("cookie", cookie)
                .header("content-type", "application/json")
                .header("idempotency-key", key)
                .body(Body::from(serde_json::to_vec(&body).unwrap()))
                .unwrap();
            let response = router.oneshot(request).await.unwrap();
            let (parts, bytes) = response.into_parts();
            let bytes = bytes.collect().await.unwrap().to_bytes();
            Reply {
                status: parts.status,
                headers: parts.headers,
                body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            }
        }
    };
    let first = post("retry-key-0001", body.clone()).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let second = post("retry-key-0001", body.clone()).await;
    assert_eq!(
        (
            second.status,
            second.headers.get("idempotent-replay").is_some()
        ),
        (StatusCode::OK, true)
    );
    assert_eq!(second.body["event"]["id"], first.body["event"]["id"]);
    let different = post(
        "retry-key-0001",
        with(body.clone(), json!({"title": "Another"})),
    )
    .await;
    assert_eq!(
        (different.status, different.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    let malformed = post("short", body.clone()).await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        fx.world
            .count("select count(*) from event where title = 'Retried'")
            .await,
        1
    );
    slow_inserts(&fx.world, "event", 0.4).await;
    let racers = join_all(4, |_| {
        post(
            "retry-key-0002",
            with(body.clone(), json!({"title": "Raced"})),
        )
    })
    .await;
    calm(&fx.world, "event").await;
    let made = racers
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    assert!(
        made <= 1
            && racers.iter().all(|r| matches!(
                r.status,
                StatusCode::CREATED
                    | StatusCode::OK
                    | StatusCode::INTERNAL_SERVER_ERROR
                    | StatusCode::CONFLICT
            )),
        "{:?}",
        racers.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        fx.world
            .count("select count(*) from event where title = 'Raced'")
            .await,
        1,
        "four sends of one key made one event"
    );
}

async fn the_last_place_goes_to_one_of_two_who_ask_at_once(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Raced for", "capacity": 3})).await;
    publish(fx, &id).await;
    let pupils: Vec<String> = join_all(8, |n| pupil(fx, 100 + u32::try_from(n).unwrap())).await;
    slow_inserts(&fx.world, "event_registration", 0.2).await;
    let replies = join_all(8, |n| register(fx, &id, &pupils[n])).await;
    calm(&fx.world, "event_registration").await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::CREATED),
        "{:?}",
        replies.iter().map(|r| r.body.clone()).collect::<Vec<_>>()
    );
    let list = people(fx, &id).await;
    let kept = statuses(&list)
        .iter()
        .filter(|s| *s == "registered")
        .count();
    assert_eq!(
        (kept, list["waitlisted"].as_i64()),
        (3, Some(5)),
        "eight asked for three places"
    );
    let twin = pupil(fx, 200).await;
    let same = join_all(5, |_| register(fx, &id, &twin)).await;
    let created = same
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    assert_eq!(created, 1, "five sends for one person made one entry");
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from event_registration where student_id = '{twin}'"
            ))
            .await,
        1
    );
}

async fn the_roles_decide_who_may_do_what(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Roles"})).await;
    publish(fx, &id).await;
    assert_eq!(
        register(fx, &id, &fx.asha).await.status,
        StatusCode::CREATED
    );
    let (start, end) = (day(fx, 20).await, day(fx, 21).await);
    let new = json!({"title": "By role", "startsOn": start, "endsOn": end});
    for (who, label) in [
        (&fx.owner, "owner"),
        (&fx.admin, "admin"),
        (&fx.author, "teacher"),
        (&fx.desk, "front desk"),
        (&fx.accountant, "accountant"),
        (&fx.reader, "staff"),
        (&fx.gate, "gate"),
    ] {
        assert_eq!(
            fx.world.get("/v1/events", &who.cookie).await.status,
            StatusCode::OK,
            "{label} may read events"
        );
    }
    for (who, label, may_write) in [
        (&fx.owner, "owner", true),
        (&fx.admin, "admin", true),
        (&fx.author, "teacher", true),
        (&fx.desk, "front desk", true),
        (&fx.accountant, "accountant", false),
        (&fx.reader, "staff", false),
        (&fx.gate, "gate", false),
    ] {
        let wrote = fx.world.post("/v1/events", &who.cookie, &new).await;
        assert_eq!(
            wrote.status == StatusCode::CREATED,
            may_write,
            "{label}: {}",
            wrote.body
        );
        if !may_write {
            assert_eq!(wrote.status, StatusCode::FORBIDDEN, "{label}");
            let denied = fx
                .world
                .post(
                    &format!("/v1/events/{id}/registrations"),
                    &who.cookie,
                    &json!({"studentId": fx.bala}),
                )
                .await;
            assert_eq!(
                denied.status,
                StatusCode::FORBIDDEN,
                "{label} may not register people"
            );
        }
    }
    let draft = make(fx, &fx.author, json!({"title": "To delete"})).await;
    for (who, label, may) in [
        (&fx.author, "teacher", false),
        (&fx.desk, "front desk", false),
        (&fx.owner, "owner", true),
    ] {
        let probe = make(
            fx,
            &fx.author,
            json!({"title": format!("Delete by {label}")}),
        )
        .await;
        let reply = fx
            .world
            .delete(&format!("/v1/events/{probe}"), &who.cookie)
            .await;
        assert_eq!(
            reply.status == StatusCode::OK,
            may,
            "{label}: {}",
            reply.body
        );
    }
    assert_eq!(
        fx.world
            .delete(&format!("/v1/events/{draft}"), &fx.admin.cookie)
            .await
            .status,
        StatusCode::OK
    );
    for parent in [&fx.mother, &fx.father] {
        let reply = fx.world.get("/v1/events", &parent.cookie).await;
        assert_eq!(
            reply.status,
            StatusCode::FORBIDDEN,
            "a parent is turned away from staff screens"
        );
        assert_eq!(
            fx.world
                .post("/v1/events", &parent.cookie, &new)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
    let anonymous = fx.world.get("/v1/events", "").await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
}

async fn another_institution_finds_nothing_and_changes_nothing(fx: &Fx) {
    let mine = make(fx, &fx.author, json!({"title": "Ours alone"})).await;
    publish(fx, &mine).await;
    register(fx, &mine, &fx.asha).await;
    let theirs = {
        let (s, e) = (day(fx, 7).await, day(fx, 8).await);
        let reply = fx
            .world
            .post(
                "/v1/events",
                &fx.owner_b.cookie,
                &json!({"title": "Theirs", "startsOn": s, "endsOn": e}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
        reply.body["event"]["id"].as_str().unwrap().to_owned()
    };
    let ids = |list: Reply| {
        list.body["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert!(
        !ids(fx
            .world
            .get("/v1/events?limit=200", &fx.owner_b.cookie)
            .await)
        .contains(&mine)
    );
    assert!(
        ids(fx
            .world
            .get("/v1/events?limit=200", &fx.owner_b.cookie)
            .await)
        .contains(&theirs)
    );
    for (method, path, body) in [
        ("GET", format!("/v1/events/{mine}"), json!({})),
        (
            "PATCH",
            format!("/v1/events/{mine}"),
            json!({"title": "Taken"}),
        ),
        ("DELETE", format!("/v1/events/{mine}"), json!({})),
        ("POST", format!("/v1/events/{mine}/publish"), json!({})),
        (
            "POST",
            format!("/v1/events/{mine}/cancel"),
            json!({"reason": "no"}),
        ),
        ("GET", format!("/v1/events/{mine}/registrations"), json!({})),
        (
            "POST",
            format!("/v1/events/{mine}/registrations"),
            json!({"studentId": fx.chitra}),
        ),
    ] {
        let reply = send(&fx.world, method, &path, &fx.owner_b.cookie, &body).await;
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "{method} {path}: {}",
            reply.body
        );
    }
    let mixed = fx
        .world
        .post(
            &format!("/v1/events/{theirs}/registrations"),
            &fx.owner_b.cookie,
            &json!({"studentId": fx.asha}),
        )
        .await;
    assert_eq!(
        mixed.status,
        StatusCode::NOT_FOUND,
        "one institution cannot register another's student"
    );
    let unchanged = event(fx, &fx.owner, &mine).await;
    assert_eq!(
        (
            unchanged["title"].as_str(),
            unchanged["registered"].as_i64()
        ),
        (Some("Ours alone"), Some(1))
    );
    let alone = fx.world.without_rls();
    let still_hidden = alone
        .get(&format!("/v1/events/{mine}"), &fx.owner_b.cookie)
        .await;
    assert_eq!(
        still_hidden.status,
        StatusCode::NOT_FOUND,
        "the application isolates without the database's help"
    );
    assert!(!ids(alone.get("/v1/events?limit=200", &fx.owner_b.cookie).await).contains(&mine));
    for (method, path, body) in [
        (
            "PATCH",
            format!("/v1/events/{mine}"),
            json!({"title": "Taken"}),
        ),
        ("POST", format!("/v1/events/{mine}/publish"), json!({})),
        (
            "POST",
            format!("/v1/events/{mine}/cancel"),
            json!({"reason": "no"}),
        ),
        ("DELETE", format!("/v1/events/{mine}"), json!({})),
        (
            "POST",
            format!("/v1/events/{mine}/registrations"),
            json!({"studentId": fx.chitra}),
        ),
        (
            "POST",
            format!("/v1/events/{theirs}/registrations"),
            json!({"studentId": fx.asha}),
        ),
    ] {
        let reply = send(&alone, method, &path, &fx.owner_b.cookie, &body).await;
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "without the database's help, {method} {path}: {}",
            reply.body
        );
    }
    let crossed = fx
        .world
        .count(&format!(
            "select count(*) from event_registration where (event_id = '{theirs}' and student_id = '{}') or (event_id = '{mine}' and student_id = '{}')",
            fx.asha, fx.chitra
        ))
        .await;
    assert_eq!(
        crossed, 0,
        "no registration crossed between the institutions"
    );
}

async fn the_list_is_searched_filtered_and_paged(fx: &Fx) {
    sqlx::query("delete from event")
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let mut made = Vec::new();
    for (n, (title, kind, audience, venue)) in [
        ("Annual day", "event", "everyone", "Main hall"),
        ("Chess cup", "competition", "students", "Library"),
        ("Staff picnic", "event", "staff", "Park"),
        ("Maths quiz", "competition", "students", "Room 4"),
    ]
    .iter()
    .enumerate()
    {
        let n = i32::try_from(n).unwrap();
        let id = make(fx, &fx.author, json!({"title": title, "kind": kind, "audience": audience, "venue": venue, "startsOn": day(fx, 30 + n).await, "endsOn": day(fx, 30 + n).await})).await;
        made.push(id);
    }
    publish(fx, &made[0]).await;
    publish(fx, &made[1]).await;
    publish(fx, &made[3]).await;
    let titles = |list: Reply| {
        list.body["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["title"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let all = fx
        .world
        .get("/v1/events?limit=200", &fx.author.cookie)
        .await;
    assert_eq!(
        (all.body["total"].as_i64(), titles(all)),
        (
            Some(4),
            vec![
                "Annual day".to_owned(),
                "Chess cup".to_owned(),
                "Staff picnic".to_owned(),
                "Maths quiz".to_owned()
            ]
        ),
        "soonest first"
    );
    let latest = titles(
        fx.world
            .get("/v1/events?sort=latest", &fx.author.cookie)
            .await,
    );
    assert_eq!(latest.first().map(String::as_str), Some("Maths quiz"));
    assert_eq!(
        titles(
            fx.world
                .get("/v1/events?phase=draft", &fx.author.cookie)
                .await
        ),
        ["Staff picnic"]
    );
    assert_eq!(
        titles(
            fx.world
                .get("/v1/events?phase=upcoming", &fx.author.cookie)
                .await
        )
        .len(),
        3
    );
    assert_eq!(
        titles(
            fx.world
                .get("/v1/events?kind=competition", &fx.author.cookie)
                .await
        ),
        ["Chess cup", "Maths quiz"]
    );
    assert_eq!(
        titles(
            fx.world
                .get("/v1/events?audience=staff", &fx.author.cookie)
                .await
        ),
        ["Staff picnic"]
    );
    assert_eq!(
        titles(fx.world.get("/v1/events?q=hall", &fx.author.cookie).await),
        ["Annual day"],
        "the search reads the venue too"
    );
    assert_eq!(
        titles(fx.world.get("/v1/events?q=%25", &fx.author.cookie).await).len(),
        0,
        "a percent sign is text, not a wildcard"
    );
    let window = format!(
        "/v1/events?from={}&to={}",
        day(fx, 31).await,
        day(fx, 32).await
    );
    assert_eq!(
        titles(fx.world.get(&window, &fx.author.cookie).await),
        ["Chess cup", "Staff picnic"]
    );
    let page = fx
        .world
        .get("/v1/events?limit=2&offset=1", &fx.author.cookie)
        .await;
    assert_eq!(
        (page.body["total"].as_i64(), titles(page)),
        (
            Some(4),
            vec!["Chess cup".to_owned(), "Staff picnic".to_owned()]
        )
    );
    for bad in [
        "phase=soon",
        "kind=party",
        "audience=parents",
        "from=tomorrow",
        "to=2026-13-01",
    ] {
        let reply = fx
            .world
            .get(&format!("/v1/events?{bad}"), &fx.author.cookie)
            .await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{bad}: {}",
            reply.body
        );
    }
    let nope = fx
        .world
        .get("/v1/events?clubId=nope", &fx.author.cookie)
        .await;
    assert_eq!(
        nope.status,
        StatusCode::NOT_FOUND,
        "a malformed id is not found"
    );
    for odd in ["limit=0", "limit=abc", "limit=9999", "offset=-5"] {
        let reply = fx
            .world
            .get(&format!("/v1/events?{odd}"), &fx.author.cookie)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{odd}: {}", reply.body);
        assert_eq!(reply.body["total"].as_i64(), Some(4));
    }
}

async fn a_failure_undoes_the_whole_request(fx: &Fx) {
    let id = make(fx, &fx.author, json!({"title": "Atomic", "capacity": 5})).await;
    publish(fx, &id).await;
    fail_inserts(&fx.world, "record_activity").await;
    let failed = register(fx, &id, &fx.asha).await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from event_registration where event_id = '{id}'"
            ))
            .await,
        0,
        "no place without its entry on the record"
    );
    let (start, end) = (day(fx, 40).await, day(fx, 41).await);
    let lost = fx
        .world
        .post(
            "/v1/events",
            &fx.author.cookie,
            &json!({"title": "Never made", "startsOn": start, "endsOn": end}),
        )
        .await;
    assert_eq!(lost.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        fx.world
            .count("select count(*) from event where title = 'Never made'")
            .await,
        0
    );
    let cancel = fx
        .world
        .post(
            &format!("/v1/events/{id}/cancel"),
            &fx.admin.cookie,
            &json!({"reason": "storm"}),
        )
        .await;
    assert_eq!(cancel.status, StatusCode::INTERNAL_SERVER_ERROR);
    calm(&fx.world, "record_activity").await;
    assert_eq!(
        event(fx, &fx.admin, &id).await["phase"],
        json!("upcoming"),
        "the cancellation was undone with its entry"
    );
    let after = register(fx, &id, &fx.asha).await;
    assert_eq!(
        after.status,
        StatusCode::CREATED,
        "and everything works again once the fault is gone"
    );
    let leaked: i64 = sqlx::query_scalar("select count(*) from record_activity where kind like 'event.%' and target_id = $1 and kind = 'event.cancelled'")
        .bind(&id)
        .fetch_one(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(leaked, 0);
}

#[tokio::test]
async fn events_end_to_end() {
    let server = TempPostgres::start().await.unwrap();
    let fx = kit::school(&server).await;
    writing_an_event_says_what_is_missing(&fx).await;
    a_draft_is_for_those_who_change_events_and_listing_hides_it(&fx).await;
    publishing_and_cancelling_follow_the_state_of_the_event(&fx).await;
    registering_gives_a_place_and_a_retry_changes_nothing(&fx).await;
    the_audience_and_the_calendar_decide_who_may_register(&fx).await;
    the_waiting_list_is_served_in_order_as_places_free_up(&fx).await;
    being_present_needs_a_place_and_a_started_event(&fx).await;
    an_event_that_is_over_is_a_record_nobody_rewrites(&fx).await;
    a_stale_tab_overwrites_nothing(&fx).await;
    a_retried_create_makes_one_event(&fx).await;
    the_last_place_goes_to_one_of_two_who_ask_at_once(&fx).await;
    the_roles_decide_who_may_do_what(&fx).await;
    another_institution_finds_nothing_and_changes_nothing(&fx).await;
    the_list_is_searched_filtered_and_paged(&fx).await;
    a_failure_undoes_the_whole_request(&fx).await;
}
