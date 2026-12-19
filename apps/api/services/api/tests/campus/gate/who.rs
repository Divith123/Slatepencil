//! Who may do what, and the legacy spec's "over real HTTP" group: the day of a gate, and errors said
//! in plain words.

use http::StatusCode;
use serde_json::json;

use super::{A, Fx, said, support::join_all};

const ID: &str = "3f2c1a9e-0000-4000-8000-000000000001";

pub(crate) async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    // Reading the gate: the officer and the front desk may; a teacher and a parent may not.
    for path in [
        "/v1/gate/today",
        "/v1/gate/visits",
        "/v1/gate/appointments",
        "/v1/gate/releases",
        "/v1/gate/log",
    ] {
        for (cookie, status) in [
            (&f.admin, StatusCode::OK),
            (&f.officer, StatusCode::OK),
            (&f.desk, StatusCode::OK),
            (&f.teacher, StatusCode::FORBIDDEN),
            (&f.guardian, StatusCode::FORBIDDEN),
        ] {
            assert_eq!(w.get(path, cookie).await.status, status, "{path}");
        }
        assert_eq!(
            w.get(path, "garbage").await.status,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    // Looking a child up is the officer's (gate.edit); the register of who may collect is not.
    for (cookie, status) in [
        (&f.admin, StatusCode::OK),
        (&f.officer, StatusCode::OK),
        (&f.desk, StatusCode::OK),
        (&f.teacher, StatusCode::FORBIDDEN),
        (&f.guardian, StatusCode::FORBIDDEN),
    ] {
        assert_eq!(
            w.get("/v1/gate/pickup/lookup?q=ab", cookie).await.status,
            status
        );
    }
    for path in ["/v1/pickups/permissions", "/v1/pickups/children"] {
        for (cookie, status) in [
            (&f.admin, StatusCode::OK),
            (&f.officer, StatusCode::FORBIDDEN),
            (&f.desk, StatusCode::FORBIDDEN),
            (&f.teacher, StatusCode::FORBIDDEN),
            (&f.guardian, StatusCode::FORBIDDEN),
        ] {
            assert_eq!(w.get(path, cookie).await.status, status, "{path}");
        }
    }
    // Writing the gate needs gate.edit; the people who answer for a child need pickups.edit.
    let child = f.child("Asha", "Nair", None).await;
    for (cookie, status) in [
        (&f.officer, StatusCode::CREATED),
        (&f.desk, StatusCode::CREATED),
        (&f.teacher, StatusCode::FORBIDDEN),
        (&f.guardian, StatusCode::FORBIDDEN),
    ] {
        let reply = w
            .post(
                "/v1/gate/visits",
                cookie,
                &json!({"visitorName": "V", "purpose": "P"}),
            )
            .await;
        assert_eq!(reply.status, status);
    }
    let permit = json!({"studentId": child, "effect": "allow", "personName": "Parent P"});
    for cookie in [&f.officer, &f.desk, &f.teacher, &f.guardian] {
        assert_eq!(
            w.post("/v1/pickups/permissions", cookie, &permit)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.post(
                "/v1/pickups/permissions/guardians",
                cookie,
                &json!({"studentId": child})
            )
            .await
            .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.post(
                &format!("/v1/pickups/permissions/{ID}/revoke"),
                cookie,
                &json!({"note": "x"})
            )
            .await
            .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.post(
                &format!("/v1/gate/releases/{ID}/resolve"),
                cookie,
                &json!({"resolution": "refused", "note": "x"})
            )
            .await
            .status,
            StatusCode::FORBIDDEN,
            "a hold is decided by those who answer for a child"
        );
    }
    assert_eq!(
        w.post("/v1/pickups/permissions", &f.admin, &permit)
            .await
            .status,
        StatusCode::CREATED
    );
    // The routes on a record that is not there, for those who may: a 404, not a 403.
    for (path, body) in [
        (
            format!("/v1/gate/releases/{ID}/resolve"),
            json!({"resolution": "refused", "note": "x"}),
        ),
        (format!("/v1/gate/releases/{ID}/return"), json!({})),
        (format!("/v1/gate/visits/{ID}/leave"), json!({})),
        (format!("/v1/gate/appointments/{ID}/cancel"), json!({})),
        (
            format!("/v1/pickups/permissions/{ID}/revoke"),
            json!({"note": "x"}),
        ),
    ] {
        assert_eq!(
            w.post(&path, &f.admin, &body).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    // Everything else of the school stays out of the gate officer's hands.
    for path in [
        "/v1/students",
        "/v1/hostel/buildings",
        "/v1/pickups/permissions",
    ] {
        assert_eq!(
            w.get(path, &f.officer).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }
}

/// "runs the day of a gate through the real routes".
pub(crate) async fn the_day_of_a_gate(f: &Fx) {
    let w = &f.world;
    let child = f.child("Xavier", "Dsouza", Some("GF-900")).await;
    let mother = f.guardian_of(&child, "Maria Dsouza", "mother").await;
    // The people who answer for a child say who may collect them.
    let made = w
        .post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": child, "effect": "allow", "guardianId": mother,
                    "idHint": "Aadhaar ending 4821"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let grant = made.body["id"].as_str().unwrap().to_owned();
    // A visitor with a pass, and one without.
    let day = f.day(0).await;
    let issued = f
        .plan(
            &day,
            json!({"visitorName": "Hari Prasad", "purpose": "Fee query", "hostName": "Accountant"}),
        )
        .await;
    let pass = issued["pass"].as_str().unwrap().to_owned();
    let arrived = f.arrive(&pass, json!({"badgeNo": "H1"})).await;
    assert_eq!(arrived.status, StatusCode::CREATED, "{}", arrived.body);
    assert_eq!(arrived.body["visitorName"], "Hari Prasad");
    assert_eq!(arrived.body["withPass"], true);
    let reused = f.arrive(&pass, json!({})).await;
    assert_eq!(reused.status, StatusCode::CONFLICT);
    assert_eq!(said(&reused), "That pass has already been used.");
    let walk_in = f.walk_in("Courier", json!({"purpose": "Delivery"})).await;
    assert_eq!(walk_in.status, StatusCode::CREATED);
    let out = w
        .post(
            &format!(
                "/v1/gate/visits/{}/leave",
                walk_in.body["id"].as_str().unwrap()
            ),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(out.status, StatusCode::OK);
    // The officer looks the child up and hands them over.
    let found = f.lookup("xavier").await;
    assert_eq!(found[0]["authorisedNow"][0]["grantId"], json!(grant));
    assert_eq!(
        found[0]["authorisedNow"][0]["idHint"],
        "Aadhaar ending 4821"
    );
    let handed = f
        .release(json!({"studentId": child, "grantId": grant, "idChecked": true}))
        .await;
    assert_eq!(handed.status, StatusCode::OK, "{}", handed.body);
    assert_eq!(handed.body["outcome"], "released");
    let board = w.get("/v1/gate/today", &f.officer).await;
    assert_eq!(board.body["inside"], 1);
    assert_eq!(board.body["childrenOut"], 1);
    assert_eq!(board.body["openHolds"], 0);
    assert_eq!(board.body["day"], json!(day));
    assert_eq!(board.body["expectedToday"], 0);
    assert!(f.log("").await["total"].as_i64().unwrap() >= 5);
    // The pass of a day and the visits planned are listed for the front desk.
    let planned = w
        .get(&format!("/v1/gate/appointments?day={day}"), &f.desk)
        .await;
    assert_eq!(planned.body["day"], json!(day));
    assert_eq!(planned.body["appointments"][0]["status"], "used");
    let by_default = w.get("/v1/gate/appointments", &f.desk).await;
    assert_eq!(
        by_default.body["day"],
        json!(day),
        "today unless a day is named"
    );
}

/// "says its errors in the institution's own words" and "explains what is wrong with a request in
/// plain words". The template is not filled in here: the web app says `{person}` and
/// `{guardian.many}` in the institution's words.
pub(crate) async fn errors_in_plain_words(f: &Fx) {
    let w = &f.world;
    let child = f.child("Wanda", "Pinto", None).await;
    let other = f.child("Other", "Pinto", None).await;
    let stranger = f.guardian_of(&other, "Not Theirs", "mother").await;
    let reply = w
        .post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": child, "effect": "allow", "guardianId": stranger}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        said(&reply),
        "That person is not one of this {person}'s {guardian.many}."
    );
    let no_name = w
        .post(
            "/v1/gate/visits",
            &f.officer,
            &json!({"purpose": "Meeting"}),
        )
        .await;
    assert_eq!(no_name.status, StatusCode::BAD_REQUEST);
    assert!(
        no_name
            .body
            .to_string()
            .contains("Give the visitor's name.")
    );
    let no_reason = w
        .post(
            &format!("/v1/gate/releases/{ID}/resolve"),
            &f.admin,
            &json!({"resolution": "released"}),
        )
        .await;
    assert_eq!(no_reason.status, StatusCode::BAD_REQUEST);
    assert!(no_reason.body.to_string().contains("Say why"));
    let not_an_id = w
        .post("/v1/gate/visits/not-an-id/leave", &f.officer, &json!({}))
        .await;
    assert_eq!(not_an_id.status, StatusCode::NOT_FOUND);
    // The sentences of the validation pipe.
    for (path, body, sentence) in [
        (
            "/v1/gate/visits",
            json!({"visitorName": "V"}),
            "Say what the visit is for.",
        ),
        (
            "/v1/gate/visits",
            json!({"visitorName": "x".repeat(81), "purpose": "P"}),
            "Keep the name under 80 characters.",
        ),
        (
            "/v1/gate/visits",
            json!({"visitorName": "V", "purpose": "P", "badgeNo": "x".repeat(13)}),
            "Keep the badge number under 12 characters.",
        ),
        ("/v1/gate/visits/arrive", json!({}), "Enter the pass."),
        (
            "/v1/gate/visits/arrive",
            json!({"pass": "x".repeat(41)}),
            "That is not a pass.",
        ),
        (
            "/v1/gate/appointments",
            json!({"visitorName": "V", "purpose": "P", "expectedOn": "2026-1-06"}),
            "Choose the day of the visit.",
        ),
        (
            "/v1/gate/appointments",
            json!({"visitorName": "V", "purpose": "P", "expectedOn": "2026-11-06", "expectedFrom": "7:00"}),
            "Use a time written as HH:MM.",
        ),
        (
            "/v1/gate/pickup/release",
            json!({"studentId": "nope", "name": "N", "idChecked": true}),
            "Choose {a person}.",
        ),
        (
            "/v1/gate/pickup/release",
            json!({"studentId": child, "name": "N"}),
            "Say whether you checked who they are.",
        ),
        (
            "/v1/gate/pickup/release",
            json!({"studentId": child, "grantId": "nope", "idChecked": true}),
            "Choose who is collecting from the list.",
        ),
        (
            "/v1/gate/pickup/release",
            json!({"studentId": child, "idChecked": true}),
            "Say who is collecting, or pick them from the list.",
        ),
    ] {
        let reply = w.post(path, &f.officer, &body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{path} {body}");
        assert_eq!(said(&reply), sentence, "{path} {body}");
    }
    for (body, sentence) in [
        (
            json!({"studentId": child, "effect": "maybe"}),
            "Say whether this person may collect them or is barred.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "weekdays": 0}),
            "Choose at least one day of the week.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "weekdays": 2.5}),
            "Choose the days of the week.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "validFrom": "2026-1-06"}),
            "Choose a real first day.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "validUntil": "2026-1-06"}),
            "Choose a real last day.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "validFrom": "2026-02-30"}),
            "Choose a real first day.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "fromTime": "9:00"}),
            "Use a time written as HH:MM.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "fromTime": "15:00", "untilTime": "14:00"}),
            "The end time must be after the start time.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "weekdays": 200}),
            "Choose at least one day of the week.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "P", "idHint": "x".repeat(121)}),
            "Keep this under 120 characters.",
        ),
        (
            json!({"studentId": child, "effect": "allow", "personName": "x".repeat(81)}),
            "Keep the name under 80 characters.",
        ),
    ] {
        let reply = w.post("/v1/pickups/permissions", &f.admin, &body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(said(&reply), sentence, "{body}");
    }
    for (path, sentence) in [
        (
            "/v1/gate/visits?show=none",
            "show must be one of the following values: inside, all",
        ),
        ("/v1/gate/visits?limit=0", "limit must not be less than 1"),
        (
            "/v1/gate/log?kind=made.up",
            "kind must be one of the following values: visit.in, visit.out, pass.issued, pass.used, pass.cancelled, release.released, release.held, release.refused, release.resolved, release.returned, permission.added, permission.revoked",
        ),
        (
            "/v1/gate/appointments?day=2026-1-6",
            "Use a date written as YYYY-MM-DD.",
        ),
        ("/v1/gate/pickup/lookup", "Type a name or number."),
    ] {
        let reply = w.get(path, &f.officer).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(said(&reply), sentence, "{path}");
    }
}

/// The school's own clock decides which day it is: the board, the day's passes and a pass's day. A
/// zone the database does not know is read as UTC (the legacy answered 500).
pub(crate) async fn the_clock_is_the_schools(f: &Fx) {
    let w = &f.world;
    for (zone, read_as) in [
        ("Pacific/Auckland", "Pacific/Auckland"),
        ("America/Los_Angeles", "America/Los_Angeles"),
        ("Asia/Kolkata", "Asia/Kolkata"),
        ("Mars/Base", "UTC"),
        ("", "UTC"),
    ] {
        sqlx::query("update workspace set timezone = $1 where id = $2")
            .bind(zone)
            .bind(A)
            .execute(&f.world.owner)
            .await
            .unwrap();
        let there: String = sqlx::query_scalar("select (now() at time zone $1)::date::text")
            .bind(read_as)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
        let board = w.get("/v1/gate/today", &f.officer).await;
        assert_eq!(board.body["day"], json!(there), "{zone}");
        assert_eq!(
            w.get("/v1/gate/appointments", &f.desk).await.body["day"],
            json!(there),
            "{zone}"
        );
        let issued = f
            .plan(&there, json!({"visitorName": format!("Visitor in {zone}")}))
            .await;
        let arrived = f.arrive(issued["pass"].as_str().unwrap(), json!({})).await;
        assert_eq!(
            arrived.status,
            StatusCode::CREATED,
            "{zone}: {}",
            arrived.body
        );
        assert_eq!(arrived.body["overstayed"], false);
        // Yesterday there is a day that has passed.
        let yesterday: String =
            sqlx::query_scalar("select ((now() at time zone $1)::date - 1)::text")
                .bind(read_as)
                .fetch_one(&f.world.owner)
                .await
                .unwrap();
        let refused = w
            .post(
                "/v1/gate/appointments",
                &f.desk,
                &json!({"visitorName": "V", "purpose": "P", "expectedOn": yesterday}),
            )
            .await;
        assert_eq!(
            said(&refused),
            "A visit cannot be planned for a past day.",
            "{zone}"
        );
    }
}

/// Moments are written in UTC whatever time zone the database session keeps, so a sign-out never
/// looks earlier than the sign-in (the legacy wrote them from the application for the same reason).
/// The API here connects with sessions that keep New Zealand time.
pub(crate) async fn stamps_are_utc_whatever_the_database_zone(f: &Fx) {
    use sqlx::postgres::PgPoolOptions;

    let pool = PgPoolOptions::new()
        .max_connections(8)
        .after_connect(|conn, _| {
            Box::pin(async move {
                sqlx::query("set time zone 'Pacific/Auckland'")
                    .execute(&mut *conn)
                    .await
                    .map(|_| ())
            })
        })
        .connect_with(f.world.app_pool.connect_options().as_ref().clone())
        .await
        .unwrap();
    let zone: String = sqlx::query_scalar("show time zone")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        zone, "Pacific/Auckland",
        "the sessions do keep another zone"
    );
    let zoned = super::World {
        owner: f.world.owner.clone(),
        app_pool: pool.clone(),
        router: api::app::app(api::state::AppState::new(
            pool,
            super::support::SECRET,
            false,
        )),
    };
    let zoned = &zoned;
    let replies = join_all(8, |i| async move {
        zoned
            .post(
                "/v1/gate/visits",
                &f.officer,
                &json!({"visitorName": format!("Visitor {i}"), "purpose": "P", "badgeNo": format!("Z{i}")}),
            )
            .await
    })
    .await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::CREATED),
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    for reply in &replies {
        let out = zoned
            .post(
                &format!(
                    "/v1/gate/visits/{}/leave",
                    reply.body["id"].as_str().unwrap()
                ),
                &f.officer,
                &json!({}),
            )
            .await;
        assert_eq!(out.status, StatusCode::OK, "{}", out.body);
    }
    let close = f
        .world
        .count(
            "select count(*) from gate_visit where arrived_at between (now() at time zone 'utc') - interval '1 minute'
               and (now() at time zone 'utc') + interval '1 minute' and left_at >= arrived_at",
        )
        .await;
    assert_eq!(
        close, 8,
        "every moment is UTC, and no one left before they came"
    );
    let lines = f
        .world
        .count(
            "select count(*) from gate_event where at between (now() at time zone 'utc') - interval '1 minute'
               and (now() at time zone 'utc') + interval '1 minute'",
        )
        .await;
    assert_eq!(lines, 16);
    // The reply says the same moment the table does.
    let log = zoned.get("/v1/gate/log?limit=1", &f.officer).await;
    let shown = log.body["events"][0]["at"].as_str().unwrap().to_owned();
    let stored: String = sqlx::query_scalar(
        "select to_char(at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') from gate_event order by seq desc limit 1",
    )
    .fetch_one(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(shown, stored);
}
