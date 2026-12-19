//! "visitors who walk in" and "passes" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

const BADGE_TAKEN: &str = "That badge is already on someone who is inside.";
const NO_SUCH_PASS: &str = "That pass was not found. Check it, or sign the visitor in by hand.";

fn names(reply: &super::Reply, key: &str) -> Vec<String> {
    reply.body[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["visitorName"].as_str().unwrap().to_owned())
        .collect()
}

pub(crate) async fn signing_in_and_out(f: &Fx) {
    let w = &f.world;
    // "signs a visitor in and out, and shows them while they are inside"
    let made = f
        .walk_in(
            "  Ravi   Menon ",
            json!({"purpose": "Meet the accountant", "hostName": "Mrs Kapoor", "badgeNo": "V-12",
                   "idSeen": "Driving licence"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let visit = &made.body;
    assert_eq!(
        visit["visitorName"], "Ravi   Menon",
        "trimmed, not collapsed"
    );
    assert_eq!(visit["badgeNo"], "V-12");
    assert_eq!(visit["hostName"], "Mrs Kapoor");
    assert_eq!(visit["idSeen"], "Driving licence");
    assert_eq!(visit["withPass"], false);
    assert_eq!(visit["leftAt"], Value::Null);
    assert_eq!(visit["overstayed"], false);
    assert!(visit["arrivedAt"].as_str().unwrap().ends_with('Z'));
    let id = visit["id"].as_str().unwrap();
    let inside = w.get("/v1/gate/visits", &f.officer).await;
    assert_eq!(names(&inside, "visits"), ["Ravi   Menon"]);
    assert_eq!(inside.body["total"], 1);
    let out = w
        .post(
            &format!("/v1/gate/visits/{id}/leave"),
            &f.officer,
            &json!({"notes": "Left a parcel"}),
        )
        .await;
    assert_eq!(out.status, StatusCode::OK, "{}", out.body);
    assert!(out.body["leftAt"].is_string());
    assert_eq!(out.body["notes"], "Left a parcel");
    let after = w.get("/v1/gate/visits", &f.officer).await;
    assert_eq!(after.body["visits"], json!([]));
    assert_eq!(
        w.get("/v1/gate/visits?show=all", &f.officer).await.body["total"],
        1
    );
    // "signs a visitor out once"
    let again = w
        .post(
            &format!("/v1/gate/visits/{id}/leave"),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(said(&again), "They have already been signed out.");
    // A note that is blank leaves the one the visitor came with.
    let kept = f
        .walk_in("Sana", json!({"purpose": "Delivery", "notes": "Parcel"}))
        .await;
    let out = w
        .post(
            &format!(
                "/v1/gate/visits/{}/leave",
                kept.body["id"].as_str().unwrap()
            ),
            &f.officer,
            &json!({"notes": "  "}),
        )
        .await;
    assert_eq!(out.body["notes"], "Parcel");
    // "lets visitors without a badge in freely, however many"
    for n in 0..4 {
        let reply = f
            .walk_in(&format!("Courier {n}"), json!({"purpose": "Delivery"}))
            .await;
        assert_eq!(reply.status, StatusCode::CREATED);
    }
    assert_eq!(w.get("/v1/gate/visits", &f.officer).await.body["total"], 4);
    // The board counts who is inside.
    let board = w.get("/v1/gate/today", &f.officer).await;
    assert_eq!(board.body["inside"], 4);
    assert_eq!(board.body["overstayed"], 0);
}

pub(crate) async fn a_badge_is_on_one_person(f: &Fx) {
    let w = &f.world;
    // "puts a badge on one person at a time, and frees it when they leave"
    let first = f.walk_in("Tara", json!({"badgeNo": "b-7"})).await.body;
    let taken = f.walk_in("Uma", json!({"badgeNo": "B-7"})).await;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(said(&taken), BADGE_TAKEN);
    let freed = w
        .post(
            &format!("/v1/gate/visits/{}/leave", first["id"].as_str().unwrap()),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(freed.status, StatusCode::OK);
    let now = f.walk_in("Uma", json!({"badgeNo": "B-7"})).await;
    assert_eq!(now.status, StatusCode::CREATED, "{}", now.body);
    assert_eq!(now.body["badgeNo"], "B-7");
}

pub(crate) async fn finding_and_overstaying(f: &Fx) {
    let w = &f.world;
    // "finds a visitor by name, host, organisation or badge"
    f.walk_in(
        "Anil Verma",
        json!({"purpose": "Audit", "organisation": "Verma & Co", "hostName": "Principal", "badgeNo": "Z9"}),
    )
    .await;
    f.walk_in("Bela", json!({"purpose": "Delivery"})).await;
    for q in ["anil", "verma", "principal", "z9", "VERMA%20%26"] {
        let found = w.get(&format!("/v1/gate/visits?q={q}"), &f.officer).await;
        assert_eq!(names(&found, "visits"), ["Anil Verma"], "{q}");
    }
    let none = w.get("/v1/gate/visits?q=nobody", &f.officer).await;
    assert_eq!(none.body["total"], 0);
    // A search is a search for text: the wildcards of a pattern mean nothing.
    for q in ["%25", "_"] {
        let found = w.get(&format!("/v1/gate/visits?q={q}"), &f.officer).await;
        assert_eq!(found.body["total"], 0, "{q}");
    }
    // The latest arrival first, and the page is a page.
    let order = w.get("/v1/gate/visits", &f.officer).await;
    assert_eq!(names(&order, "visits"), ["Bela", "Anil Verma"]);
    let page = w.get("/v1/gate/visits?limit=1&offset=1", &f.officer).await;
    assert_eq!(
        (names(&page, "visits"), page.body["total"].clone()),
        (vec!["Anil Verma".to_owned()], json!(2))
    );
    // "notices a visitor who was never signed out from an earlier day"
    sqlx::query(
        "update gate_visit set arrived_at = (now() at time zone 'utc') - interval '3 days' where visitor_name = 'Bela'",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let inside = w.get("/v1/gate/visits", &f.officer).await;
    let flags: Vec<(String, bool)> = inside.body["visits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["visitorName"].as_str().unwrap().to_owned(),
                v["overstayed"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        flags,
        [("Anil Verma".to_owned(), false), ("Bela".to_owned(), true)]
    );
    let board = w.get("/v1/gate/today", &f.officer).await;
    assert_eq!(board.body["inside"], 2);
    assert_eq!(board.body["overstayed"], 1);
    // Someone who has left is not an overstay, however long ago they came.
    let left = w
        .post(
            &format!(
                "/v1/gate/visits/{}/leave",
                inside.body["visits"][1]["id"].as_str().unwrap()
            ),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(left.body["overstayed"], false);
}

/// "issues a pass once and keeps only a keyed hash of it", "lets a visitor in on their pass, however
/// it is typed", "is good for one arrival only", "stays good when the badge it was used with is
/// taken", "lists a day's visits in order of when they are expected".
pub(crate) async fn passes_issued_and_used(f: &Fx) {
    let w = &f.world;
    let day = f.day(0).await;
    let issued = f.plan(&day, json!({})).await;
    let pass = issued["pass"].as_str().unwrap().to_owned();
    assert_eq!(pass.len(), 14);
    assert!(
        pass.split('-').count() == 3
            && pass.split('-').all(|g| g.len() == 4
                && g.chars()
                    .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase())),
        "{pass}"
    );
    let appointment = &issued["appointment"];
    assert_eq!(appointment["status"], "expected");
    assert_eq!(appointment["passTail"], json!(&pass[10..]));
    assert_eq!(appointment["expectedOn"], json!(day));
    assert_eq!(appointment["visitorName"], "Esha Rao");
    assert_eq!(appointment["usedAt"], Value::Null);
    let bare = pass.replace('-', "");
    let stored: String = sqlx::query_scalar("select pass_hash from gate_appointment where id = $1")
        .bind(appointment["id"].as_str().unwrap())
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert!(stored.len() == 64 && stored.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(!stored.to_uppercase().contains(&bare));
    let row: String = sqlx::query_scalar("select to_jsonb(a)::text from gate_appointment a")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert!(!row.contains(&bare), "the table holds no pass");
    let listed = w.get("/v1/gate/appointments", &f.desk).await;
    assert!(
        !listed.body.to_string().contains(&bare),
        "nor does the list"
    );

    // However it is typed.
    let typed = pass.to_lowercase().replace('-', " ");
    let visit = f
        .arrive(&typed, json!({"badgeNo": "P-1", "idSeen": "Aadhaar"}))
        .await;
    assert_eq!(visit.status, StatusCode::CREATED, "{}", visit.body);
    assert_eq!(visit.body["visitorName"], "Esha Rao");
    assert_eq!(visit.body["hostName"], "Principal");
    assert_eq!(visit.body["withPass"], true);
    assert_eq!(visit.body["badgeNo"], "P-1");
    assert_eq!(visit.body["idSeen"], "Aadhaar");
    let listed = w.get("/v1/gate/appointments", &f.desk).await;
    assert_eq!(listed.body["appointments"][0]["status"], "used");
    assert!(listed.body["appointments"][0]["usedAt"].is_string());
    // "is good for one arrival only"
    let twice = f.arrive(&pass, json!({})).await;
    assert_eq!(twice.status, StatusCode::CONFLICT);
    assert_eq!(said(&twice), "That pass has already been used.");
    // "stays good when the badge it was used with is taken"
    f.walk_in("Holder", json!({"badgeNo": "TAKEN"})).await;
    let second = f.plan(&day, json!({"visitorName": "Second"})).await;
    let second_pass = second["pass"].as_str().unwrap();
    let blocked = f.arrive(second_pass, json!({"badgeNo": "taken"})).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    assert_eq!(said(&blocked), BADGE_TAKEN);
    let still = w.get("/v1/gate/appointments", &f.desk).await;
    assert!(
        still.body["appointments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["visitorName"] == "Second" && a["status"] == "expected"),
        "the pass is still good"
    );
    let free = f.arrive(second_pass, json!({"badgeNo": "FREE"})).await;
    assert_eq!(free.status, StatusCode::CREATED, "{}", free.body);
    assert_eq!(free.body["badgeNo"], "FREE");
    // "lists a day's visits in order of when they are expected"
    let other_day = f.day(3).await;
    f.plan(
        &other_day,
        json!({"visitorName": "Late", "expectedFrom": "16:00"}),
    )
    .await;
    f.plan(
        &other_day,
        json!({"visitorName": "Early", "expectedFrom": "09:00"}),
    )
    .await;
    f.plan(&other_day, json!({"visitorName": "Whenever"})).await;
    let order = w
        .get(&format!("/v1/gate/appointments?day={other_day}"), &f.desk)
        .await;
    assert_eq!(names(&order, "appointments"), ["Early", "Late", "Whenever"]);
    assert_eq!(order.body["appointments"][0]["expectedFrom"], "09:00");
    assert_eq!(order.body["appointments"][2]["expectedFrom"], Value::Null);
    // The board counts the visits expected today that have not come.
    f.plan(&day, json!({"visitorName": "Not yet"})).await;
    assert_eq!(
        w.get("/v1/gate/today", &f.officer).await.body["expectedToday"],
        1
    );
}

/// "is refused before its day and after it, with the reason" and "answers a pass that was never
/// issued the same as one from another institution".
pub(crate) async fn passes_refused_with_the_reason(f: &Fx) {
    let day = f.day(0).await;
    let later = f.plan(&f.day(2).await, json!({})).await;
    let earlier = f.plan(&day, json!({"visitorName": "Early bird"})).await;
    sqlx::query("update gate_appointment set expected_on = (now() at time zone 'utc')::date - 1 where id = $1")
        .bind(earlier["appointment"]["id"].as_str().unwrap())
        .execute(&f.world.owner)
        .await
        .unwrap();
    let not_today = f.arrive(later["pass"].as_str().unwrap(), json!({})).await;
    assert_eq!(not_today.status, StatusCode::CONFLICT);
    assert!(said(&not_today).starts_with("That pass is for "));
    assert!(
        said(&not_today).ends_with(", not today."),
        "{}",
        said(&not_today)
    );
    let run_out = f.arrive(earlier["pass"].as_str().unwrap(), json!({})).await;
    assert_eq!(run_out.status, StatusCode::CONFLICT);
    assert!(said(&run_out).starts_with("That pass was for "));
    assert!(
        said(&run_out).ends_with(" and has run out."),
        "{}",
        said(&run_out)
    );
    // The day is written out the way it reads on paper.
    let (year, month, date): (i32, i32, i32) = sqlx::query_as(
        "select extract(year from d)::int, extract(month from d)::int, extract(day from d)::int
           from (select (now() at time zone 'utc')::date - 1 as d) x",
    )
    .fetch_one(&f.world.owner)
    .await
    .unwrap();
    assert!(
        said(&run_out).contains(&format!(" {year} and")),
        "{year}-{month}-{date}"
    );

    // A pass of another school, one that was never issued and one that is not a pass all say the
    // same, and the other school's pass is untouched.
    let ours = f.arrive("0000-0000-0000", json!({})).await;
    let garbage = f.arrive("not a pass", json!({})).await;
    assert_eq!(ours.status, StatusCode::NOT_FOUND);
    assert_eq!(said(&ours), NO_SUCH_PASS);
    assert_eq!(
        (garbage.status, said(&garbage)),
        (StatusCode::NOT_FOUND, NO_SUCH_PASS)
    );
    let abroad = f
        .world
        .post(
            "/v1/gate/appointments",
            &f.owner_b,
            &json!({"visitorName": "Theirs", "purpose": "P", "expectedOn": day}),
        )
        .await;
    assert_eq!(abroad.status, StatusCode::CREATED, "{}", abroad.body);
    let their_pass = abroad.body["pass"].as_str().unwrap();
    let foreign = f.arrive(their_pass, json!({})).await;
    assert_eq!(
        (foreign.status, said(&foreign)),
        (StatusCode::NOT_FOUND, NO_SUCH_PASS)
    );
    let theirs = f.world.get("/v1/gate/appointments", &f.owner_b).await;
    assert_eq!(theirs.body["appointments"][0]["status"], "expected");
}

/// "cannot be planned for a day that has passed or to end before it starts", "stops working when the
/// visit is called off, once" and "cannot be called off once the visitor has come in".
pub(crate) async fn planning_and_calling_off(f: &Fx) {
    let w = &f.world;
    let day = f.day(0).await;
    let past = w
        .post(
            "/v1/gate/appointments",
            &f.desk,
            &json!({"visitorName": "V", "purpose": "P", "expectedOn": f.day(-1).await}),
        )
        .await;
    assert_eq!(past.status, StatusCode::BAD_REQUEST);
    assert_eq!(said(&past), "A visit cannot be planned for a past day.");
    let backwards = w
        .post(
            "/v1/gate/appointments",
            &f.desk,
            &json!({"visitorName": "V", "purpose": "P", "expectedOn": day, "expectedFrom": "15:00", "expectedUntil": "14:00"}),
        )
        .await;
    assert_eq!(backwards.status, StatusCode::BAD_REQUEST);
    assert_eq!(said(&backwards), "The visit must end after it starts.");
    let same = w
        .post(
            "/v1/gate/appointments",
            &f.desk,
            &json!({"visitorName": "V", "purpose": "P", "expectedOn": day, "expectedFrom": "15:00", "expectedUntil": "15:00"}),
        )
        .await;
    assert_eq!(same.status, StatusCode::BAD_REQUEST);
    let good = f
        .plan(
            &day,
            json!({"expectedFrom": "14:00", "expectedUntil": "15:00"}),
        )
        .await;
    assert_eq!(good["appointment"]["expectedFrom"], "14:00");
    assert_eq!(good["appointment"]["expectedUntil"], "15:00");
    // Nothing was kept of the visits that were refused.
    assert_eq!(
        f.world.count("select count(*) from gate_appointment").await,
        1
    );
    // Calling a visit off stops its pass working, once.
    let issued = f.plan(&day, json!({"visitorName": "Called off"})).await;
    let id = issued["appointment"]["id"].as_str().unwrap();
    let cancelled = w
        .post(
            &format!("/v1/gate/appointments/{id}/cancel"),
            &f.desk,
            &json!({}),
        )
        .await;
    assert_eq!(cancelled.status, StatusCode::OK, "{}", cancelled.body);
    assert_eq!(cancelled.body["status"], "cancelled");
    let arrive = f.arrive(issued["pass"].as_str().unwrap(), json!({})).await;
    assert_eq!(
        (arrive.status, said(&arrive)),
        (StatusCode::CONFLICT, "That visit was called off.")
    );
    let again = w
        .post(
            &format!("/v1/gate/appointments/{id}/cancel"),
            &f.desk,
            &json!({}),
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "That visit was already called off.")
    );
    // Once the visitor has come in it cannot be called off.
    let came = f.plan(&day, json!({"visitorName": "Came in"})).await;
    f.arrive(came["pass"].as_str().unwrap(), json!({})).await;
    let late = w
        .post(
            &format!(
                "/v1/gate/appointments/{}/cancel",
                came["appointment"]["id"].as_str().unwrap()
            ),
            &f.desk,
            &json!({}),
        )
        .await;
    assert_eq!(
        (late.status, said(&late)),
        (StatusCode::CONFLICT, "They have already come in.")
    );
    assert_eq!(
        f.kinds().await,
        [
            "pass.used",
            "pass.issued",
            "pass.cancelled",
            "pass.issued",
            "pass.issued"
        ],
        "the log kept what happened, newest first"
    );
}
