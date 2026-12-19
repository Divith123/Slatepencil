//! Academic years and terms end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. Each case mirrors something the legacy academic code promises.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const SOME_ID: &str = "3f2c1a9e-0000-4000-8000-000000000001";

struct Fx {
    world: World,
    admin: String,
    teacher: String,
    guardian: String,
    owner_b: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    sqlx::query("update workspace set working_week = '[\"mon\",\"tue\",\"wed\",\"thu\",\"fri\"]', saturday_off = 'second', country_code = 'IN' where id = $1")
        .bind(A)
        .execute(&world.owner)
        .await
        .unwrap();
    let (_, admin) = world.staff_member(A, "admin", "admin").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    Fx {
        world,
        admin,
        teacher,
        guardian,
        owner_b,
    }
}

/// The date `days` from today at the institution (UTC in these tests), `YYYY-MM-DD`.
async fn day(f: &Fx, days: i32) -> String {
    sqlx::query_scalar("select ((now() at time zone 'utc')::date + $1::int)::text")
        .bind(days)
        .fetch_one(&f.world.owner)
        .await
        .unwrap()
}

fn year_id(reply: &Reply) -> String {
    reply.body["year"]["id"].as_str().unwrap().to_owned()
}

fn said(reply: &Reply) -> (StatusCode, String) {
    (
        reply.status,
        reply.body["detail"].as_str().unwrap_or_default().to_owned(),
    )
}

async fn add_year(f: &Fx, from: i32, to: i32) -> String {
    let reply = f
        .world
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, from).await, "endDate": day(f, to).await}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    year_id(&reply)
}

async fn status_of(f: &Fx, id: &str) -> String {
    sqlx::query_scalar("select status from academic_year where id = $1")
        .bind(id)
        .fetch_one(&f.world.owner)
        .await
        .unwrap()
}

async fn ask(w: &World, method: &str, path: &str, body: &Value, cookie: &str) -> Reply {
    w.call(
        method,
        path,
        Some(cookie),
        &[],
        (!body.is_null()).then_some(body),
    )
    .await
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    let routes: [(&str, String, Value); 14] = [
        ("GET", "/v1/academic-years".into(), json!(null)),
        ("POST", "/v1/academic-years".into(), json!({})),
        ("GET", "/v1/academic-years/suggestion".into(), json!(null)),
        ("GET", format!("/v1/academic-years/{SOME_ID}"), json!(null)),
        ("PATCH", format!("/v1/academic-years/{SOME_ID}"), json!({})),
        (
            "POST",
            format!("/v1/academic-years/{SOME_ID}/make-current"),
            json!({}),
        ),
        (
            "GET",
            format!("/v1/academic-years/{SOME_ID}/closure-checks"),
            json!(null),
        ),
        (
            "POST",
            format!("/v1/academic-years/{SOME_ID}/close"),
            json!({}),
        ),
        (
            "POST",
            format!("/v1/academic-years/{SOME_ID}/reopen"),
            json!({}),
        ),
        (
            "POST",
            format!("/v1/academic-years/{SOME_ID}/archive"),
            json!({}),
        ),
        (
            "POST",
            format!("/v1/academic-years/{SOME_ID}/restore"),
            json!({}),
        ),
        (
            "POST",
            format!("/v1/academic-years/{SOME_ID}/periods"),
            json!({}),
        ),
        (
            "PATCH",
            format!("/v1/academic-years/{SOME_ID}/periods/{SOME_ID}"),
            json!({}),
        ),
        (
            "DELETE",
            format!("/v1/academic-years/{SOME_ID}/periods/{SOME_ID}"),
            json!(null),
        ),
    ];
    for (method, path, body) in &routes {
        for cookie in [&f.teacher, &f.guardian] {
            let reply = ask(w, method, path, body, cookie).await;
            assert_eq!(
                (reply.status, reply.code()),
                (StatusCode::FORBIDDEN, "forbidden"),
                "{method} {path}"
            );
        }
        assert_eq!(
            ask(w, method, path, body, "garbage").await.status,
            StatusCode::UNAUTHORIZED,
            "{method} {path}"
        );
        assert_ne!(
            ask(w, method, path, body, &f.admin).await.status,
            StatusCode::FORBIDDEN,
            "{method} {path}: the admin may"
        );
    }
}

async fn adding_a_year(f: &Fx) {
    let w = &f.world;
    let first = w.post("/v1/academic-years", &f.admin, &json!({"startDate": day(f, -30).await, "endDate": day(f, 300).await, "name": "  Session   One "})).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let y = &first.body["year"];
    assert_eq!(
        (y["status"].as_str(), y["name"].as_str()),
        (Some("current"), Some("Session One")),
        "the first year to cover today is the current one"
    );
    assert_eq!(
        y["workingWeek"],
        json!(["mon", "tue", "wed", "thu", "fri"]),
        "the institution's week is the default"
    );
    assert_eq!(
        (
            y["saturdayOff"].clone(),
            y["counts"].clone(),
            y["activePeriod"].clone()
        ),
        (
            json!("second"),
            json!({"periods": 0, "events": 0}),
            Value::Null
        )
    );
    let stamp = y["createdAt"].as_str().unwrap();
    assert!(
        stamp.len() == 24 && stamp.ends_with('Z') && stamp.as_bytes()[10] == b'T',
        "{stamp}"
    );

    // A second year that covers today waits; names are made from the dates when none is given.
    let second = w.post("/v1/academic-years", &f.admin, &json!({"startDate": "2031-04-01", "endDate": "2032-03-31", "workingWeek": ["sat", "mon", "sat"], "saturdayOff": "first-third"})).await;
    let y = &second.body["year"];
    assert_eq!(
        (y["status"].as_str(), y["name"].as_str()),
        (Some("upcoming"), Some("2031\u{2013}32"))
    );
    assert_eq!(
        (y["workingWeek"].clone(), y["saturdayOff"].clone()),
        (json!(["sat", "mon"]), json!("first-third"))
    );
    let within = w.post("/v1/academic-years", &f.admin, &json!({"startDate": "2033-01-01", "endDate": "2033-12-31", "workingWeek": null, "saturdayOff": "bogus", "name": ""})).await;
    let y = &within.body["year"];
    assert_eq!(
        (
            y["name"].clone(),
            y["workingWeek"].clone(),
            y["saturdayOff"].clone()
        ),
        (json!("2033"), json!([]), json!("second")),
        "null clears the week; an unknown rule falls back to the default; an empty name is made from the dates"
    );
    let covering = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, -5).await, "endDate": day(f, 5).await}),
        )
        .await;
    assert_eq!(
        covering.body["year"]["status"], "upcoming",
        "there is already a current year"
    );

    // Whatever was refused left nothing behind.
    let before = w.count("select count(*) from academic_year").await;
    for (body, message) in [
        (json!({}), "Start date is not a valid date."),
        (
            json!({"startDate": "2026-02-30", "endDate": "2027-01-01"}),
            "Start date is not a valid date.",
        ),
        (
            json!({"startDate": "2026-01-01", "endDate": "2026-13-01"}),
            "End date is not a valid date.",
        ),
        (
            json!({"startDate": "0000-01-01", "endDate": "2026-01-01"}),
            "Start date is not a valid date.",
        ),
        (
            json!({"startDate": "2026-05-01", "endDate": "2026-05-01"}),
            "End date must be after the start date.",
        ),
        (
            json!({"startDate": "2026-05-02", "endDate": "2026-05-01"}),
            "End date must be after the start date.",
        ),
        (
            json!({"startDate": "2026-01-01", "endDate": "2026-12-31", "name": 5}),
            "name must be shorter than or equal to 60 characters",
        ),
        (
            json!({"startDate": "2026-01-01", "endDate": "2026-12-31", "name": "x".repeat(61)}),
            "name must be shorter than or equal to 60 characters",
        ),
        (
            json!({"startDate": "2026-01-01", "endDate": "2026-12-31", "name": "\u{1F600}".repeat(31)}),
            "{AcademicYear} name is too long.",
        ),
        (
            json!({"startDate": "2026-01-01", "endDate": "2026-12-31", "workingWeek": ["mon", "xyz"]}),
            "each value in workingWeek must be one of the following values: mon, tue, wed, thu, fri, sat, sun",
        ),
        (
            json!({"startDate": "2026-01-01", "endDate": "2026-12-31", "saturdayOff": 5}),
            "saturdayOff must be shorter than or equal to 20 characters",
        ),
    ] {
        let reply = w.post("/v1/academic-years", &f.admin, &body).await;
        assert_eq!(
            said(&reply),
            (StatusCode::BAD_REQUEST, message.to_owned()),
            "{body}"
        );
    }
    assert_eq!(w.count("select count(*) from academic_year").await, before);

    let events = w
        .count("select count(*) from academic_year_event where action = 'created'")
        .await;
    assert_eq!(events, before, "every year added has its entry");
    let detail = w
        .get(&format!("/v1/academic-years/{}", year_id(&first)), &f.admin)
        .await;
    assert_eq!(detail.body["year"]["activity"][0]["action"], "created");
    assert_eq!(
        detail.body["year"]["activity"][0]["actorName"],
        "Person admin"
    );
}

async fn years_added_at_once(f: &Fx) {
    let (start, end) = (day(f, -10).await, day(f, 10).await);
    let replies = support::join_all(6, |_| async {
        f.world
            .post(
                "/v1/academic-years",
                &f.admin,
                &json!({"startDate": start, "endDate": end}),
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
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.body["year"]["status"] == "current")
            .count(),
        1,
        "one current year, however many were added at once"
    );
    assert_eq!(
        f.world
            .count("select count(*) from academic_year where status = 'current'")
            .await,
        1
    );
}

async fn the_year_to_offer(f: &Fx) {
    let w = &f.world;
    let first = w.get("/v1/academic-years/suggestion", &f.admin).await;
    assert_eq!(first.status, StatusCode::OK);
    let (start, end, today) = (
        first.body["startDate"].as_str().unwrap().to_owned(),
        first.body["endDate"].as_str().unwrap().to_owned(),
        day(f, 0).await,
    );
    assert!(
        start[5..].starts_with("04-01") && end[5..].starts_with("03-31"),
        "India's year runs April to March: {start} {end}"
    );
    assert!(
        start <= today && today <= end,
        "the year offered holds today"
    );
    sqlx::query("update workspace set country_code = '' where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let plain = w.get("/v1/academic-years/suggestion", &f.admin).await;
    assert_eq!(
        (
            plain.body["startDate"].as_str().unwrap()[5..].to_owned(),
            plain.body["endDate"].as_str().unwrap()[5..].to_owned()
        ),
        ("01-01".to_owned(), "12-31".to_owned())
    );
    let one = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": "2031-04-01", "endDate": "2032-03-31"}),
        )
        .await;
    assert_eq!(one.status, StatusCode::CREATED);
    let after = w.get("/v1/academic-years/suggestion", &f.admin).await;
    assert_eq!(
        after.body,
        json!({"name": "2032\u{2013}33", "startDate": "2032-04-01", "endDate": "2033-03-31"}),
        "the twelve months after the latest year"
    );
}

async fn reading(f: &Fx) {
    let w = &f.world;
    let old = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": "2020-01-01", "endDate": "2020-12-31"}),
        )
        .await;
    let new = add_year(f, -30, 300).await;
    let old = year_id(&old);
    sqlx::query("insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date, status) values ('p1', $1, 'Term 1', 'term', 1, $2::date, $3::date, 'active')")
        .bind(&new).bind(day(f, -30).await).bind(day(f, 30).await).execute(&w.owner).await.unwrap();
    sqlx::query("insert into academic_calendar_event (id, academic_year_id, title, start_date, end_date) values ('e2', $1, 'Sports day', $2::date, $2::date), ('e1', $1, 'Assembly', $3::date, $3::date)")
        .bind(&new).bind(day(f, 20).await).bind(day(f, 10).await).execute(&w.owner).await.unwrap();

    let list = w.get("/v1/academic-years", &f.admin).await;
    let years = list.body["years"].as_array().unwrap();
    assert_eq!(
        years
            .iter()
            .map(|y| y["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [new.as_str(), old.as_str()],
        "newest first"
    );
    assert_eq!(years[0]["counts"], json!({"periods": 1, "events": 2}));
    assert_eq!(years[0]["activePeriod"]["name"], "Term 1");
    assert_eq!(
        years[0]["activePeriod"]["startDate"],
        day(f, -30).await,
        "the list names the running term's dates"
    );
    assert_eq!(years[1]["activePeriod"], Value::Null);

    let detail = w
        .get(&format!("/v1/academic-years/{new}"), &f.admin)
        .await
        .body["year"]
        .clone();
    assert_eq!(detail["periods"][0]["type"], "term");
    assert_eq!(detail["periods"][0]["academicYearId"], new.as_str());
    assert_eq!(
        detail["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["title"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["Assembly", "Sports day"],
        "by start day"
    );
    assert_eq!(detail["events"][0]["audience"], "everyone");
    assert_eq!(detail["counts"], json!({"periods": 1, "events": 2}));
    assert_eq!(detail["activePeriod"]["id"], "p1");

    assert!(
        w.get("/v1/academic-years", &f.owner_b).await.body["years"]
            .as_array()
            .unwrap()
            .is_empty(),
        "another institution sees none"
    );
    assert_eq!(
        said(
            &w.get(&format!("/v1/academic-years/{new}"), &f.owner_b)
                .await
        ),
        (
            StatusCode::NOT_FOUND,
            "That {academicYear} was not found.".to_owned()
        )
    );
    assert_eq!(
        said(&w.get("/v1/academic-years/nope", &f.admin).await),
        (
            StatusCode::NOT_FOUND,
            "That record was not found.".to_owned()
        )
    );
    assert_eq!(
        w.get(&format!("/v1/academic-years/{SOME_ID}"), &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

async fn changing_a_year(f: &Fx) {
    let w = &f.world;
    let id = add_year(f, -30, 300).await;
    let url = format!("/v1/academic-years/{id}");

    let renamed = w.patch(&url, &f.admin, &json!({"name": "  New   name ", "workingWeek": ["sun", "mon", "sun"], "saturdayOff": "none"})).await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.body);
    let y = &renamed.body["year"];
    assert_eq!(
        (
            y["name"].clone(),
            y["workingWeek"].clone(),
            y["saturdayOff"].clone()
        ),
        (json!("New name"), json!(["sun", "mon"]), json!("none"))
    );
    assert_eq!(
        y["counts"],
        json!({"periods": 0, "events": 0}),
        "a change answers with the year alone"
    );
    assert_eq!(y["startDate"], day(f, -30).await);
    let moved = w
        .patch(&url, &f.admin, &json!({"endDate": day(f, 400).await}))
        .await;
    assert_eq!(moved.body["year"]["endDate"], day(f, 400).await);
    assert_eq!(
        moved.body["year"]["name"], "New name",
        "what was not sent stays"
    );
    assert_eq!(
        w.patch(&url, &f.admin, &json!({"workingWeek": null}))
            .await
            .body["year"]["workingWeek"],
        json!([])
    );

    for (body, message) in [
        (
            json!({"startDate": day(f, 500).await}),
            "End date must be after the start date.",
        ),
        (
            json!({"endDate": "2026-02-30"}),
            "End date is not a valid date.",
        ),
        (
            json!({"startDate": null}),
            "Start date is not a valid date.",
        ),
        (json!({"name": null}), "{AcademicYear} name is required."),
        (json!({"name": "   "}), "{AcademicYear} name is required."),
        (
            json!({"saturdayOff": "bogus"}),
            "Saturday rule is not recognised.",
        ),
        (
            json!({"saturdayOff": null}),
            "Saturday rule is not recognised.",
        ),
        (
            json!({"name": 5}),
            "name must be shorter than or equal to 60 characters",
        ),
    ] {
        assert_eq!(
            said(&w.patch(&url, &f.admin, &body).await),
            (StatusCode::BAD_REQUEST, message.to_owned()),
            "{body}"
        );
    }
    assert_eq!(
        w.patch(&url, &f.owner_b, &json!({"name": "Mine"}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(w.get(&url, &f.admin).await.body["year"]["name"], "New name");
}

async fn making_a_year_current(f: &Fx) {
    let w = &f.world;
    let current = add_year(f, -30, 300).await;
    let next = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, 301).await, "endDate": day(f, 600).await}),
        )
        .await;
    let next = year_id(&next);
    let after = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, 601).await, "endDate": day(f, 900).await}),
        )
        .await;
    let after = year_id(&after);

    // An exam of the running year, with the students of its class at the moment the year ends.
    let student = w.student(A, 1).await;
    let class: String = sqlx::query_scalar("select class_id from student where id = $1")
        .bind(&student)
        .fetch_one(&w.owner)
        .await
        .unwrap();
    sqlx::query("insert into exam (id, workspace_id, class_id, name, academic_year_id) values ('x1', $1, $2, 'Term 1', $3)").bind(A).bind(&class).bind(&current).execute(&w.owner).await.unwrap();

    let made = w
        .post(
            &format!("/v1/academic-years/{next}/make-current"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    assert_eq!(made.body["year"]["status"], "current");
    assert_eq!(made.body["year"]["activity"][0]["action"], "made_current");
    assert_eq!(
        made.body["year"]["activity"][0]["reason"],
        format!("Closed {}", name_of(f, &current).await)
    );
    assert_eq!(
        status_of(f, &current).await,
        "completed",
        "the year that was running is closed"
    );
    let closed: Option<String> =
        sqlx::query_scalar("select closed_at::text from academic_year where id = $1")
            .bind(&current)
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert!(closed.is_some());
    assert_eq!(
        w.count("select count(*) from exam_student where exam_id = 'x1'")
            .await,
        1,
        "who sat the exam is written down as the year ends"
    );

    let again = w
        .post(
            &format!("/v1/academic-years/{next}/make-current"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        again.status,
        StatusCode::OK,
        "making the current year current is not an error"
    );
    assert_eq!(
        w.count("select count(*) from academic_year_event where action = 'made_current'")
            .await,
        1,
        "and writes nothing"
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{current}/make-current"),
                &f.admin,
                &json!({})
            )
            .await
        ),
        (
            StatusCode::CONFLICT,
            "Only an upcoming {academicYear} can be made current.".to_owned()
        )
    );
    assert_eq!(
        w.post(
            &format!("/v1/academic-years/{after}/make-current"),
            &f.owner_b,
            &json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // Two requests for two different years at once: one wins and the other is told to try again. The
    // history entry is slowed down so the two overlap, as they would under load.
    sqlx::query("create function slow() returns trigger language plpgsql as $$ begin perform pg_sleep(0.6); return new; end $$").execute(&w.owner).await.unwrap();
    sqlx::query("create trigger slow before insert on academic_year_event for each row execute function slow()").execute(&w.owner).await.unwrap();
    let third = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, 901).await, "endDate": day(f, 1200).await}),
        )
        .await;
    let third = year_id(&third);
    let (p, q) = (
        format!("/v1/academic-years/{after}/make-current"),
        format!("/v1/academic-years/{third}/make-current"),
    );
    let paths = [p, q];
    let replies = support::join_all(2, |i| {
        let at = paths[i].clone();
        async move { w.post(&at, &f.admin, &json!({})).await }
    })
    .await;
    let ok = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    let told = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT && r.code() == "year-race")
        .count();
    assert_eq!(
        (ok, told),
        (1, 1),
        "{:?}",
        replies
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        w.count("select count(*) from academic_year where status = 'current'")
            .await,
        1
    );
}

async fn name_of(f: &Fx, id: &str) -> String {
    sqlx::query_scalar("select name from academic_year where id = $1")
        .bind(id)
        .fetch_one(&f.world.owner)
        .await
        .unwrap()
}

async fn nothing_is_half_done(f: &Fx) {
    let w = &f.world;
    let current = add_year(f, -30, 300).await;
    let next = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, 301).await, "endDate": day(f, 600).await}),
        )
        .await;
    let next = year_id(&next);
    sqlx::query("create function refuse() returns trigger language plpgsql as $$ begin raise exception 'the history cannot be written'; end $$").execute(&w.owner).await.unwrap();
    sqlx::query("create trigger refuse before insert on academic_year_event for each row execute function refuse()").execute(&w.owner).await.unwrap();

    let failed = w
        .post(
            &format!("/v1/academic-years/{next}/make-current"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        !failed.body.to_string().contains("history cannot"),
        "the database's words stay in the log"
    );
    assert_eq!(
        (status_of(f, &current).await, status_of(f, &next).await),
        ("current".to_owned(), "upcoming".to_owned()),
        "the switch was undone with the entry that failed"
    );
    let added = w
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": "2040-01-01", "endDate": "2040-12-31"}),
        )
        .await;
    assert_eq!(added.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        w.count("select count(*) from academic_year where start_date = '2040-01-01'")
            .await,
        0,
        "no year without its entry"
    );
}

async fn closing_a_year(f: &Fx) {
    let w = &f.world;
    // A year that ended: a term done, a calendar entry, an exam for a class with one student.
    let id = add_year(f, -400, -35).await;
    sqlx::query("insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date, status) values ('p1', $1, 'Term 1', 'term', 1, $2::date, $3::date, 'completed')")
        .bind(&id).bind(day(f, -400).await).bind(day(f, -200).await).execute(&w.owner).await.unwrap();
    sqlx::query("insert into academic_calendar_event (id, academic_year_id, title, start_date, end_date) values ('e1', $1, 'Holiday', $2::date, $2::date)")
        .bind(&id).bind(day(f, -300).await).execute(&w.owner).await.unwrap();
    let student = w.student(A, 1).await;
    let class: String = sqlx::query_scalar("select class_id from student where id = $1")
        .bind(&student)
        .fetch_one(&w.owner)
        .await
        .unwrap();
    sqlx::query("insert into exam (id, workspace_id, class_id, name, academic_year_id) values ('x1', $1, $2, 'Final', $3)").bind(A).bind(&class).bind(&id).execute(&w.owner).await.unwrap();

    let checks = w
        .get(&format!("/v1/academic-years/{id}/closure-checks"), &f.admin)
        .await;
    assert_eq!(checks.status, StatusCode::OK);
    assert_eq!(checks.body["canClose"], true);
    assert_eq!(
        (
            checks.body["status"].clone(),
            checks.body["reopened"].clone()
        ),
        (json!("upcoming"), json!(false))
    );
    let items: Vec<(String, bool, String, String)> = checks.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["id"].as_str().unwrap().to_owned(),
                i["ok"].as_bool().unwrap(),
                i["severity"].as_str().unwrap().to_owned(),
                i["detail"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        items,
        vec![
            (
                "end-date".to_owned(),
                true,
                "blocker".to_owned(),
                format!("Ended {}", day(f, -35).await)
            ),
            (
                "terms".to_owned(),
                true,
                "blocker".to_owned(),
                "1 of 1 completed".to_owned()
            ),
            (
                "working-days".to_owned(),
                true,
                "warning".to_owned(),
                "5 working days a week".to_owned()
            ),
            (
                "calendar".to_owned(),
                true,
                "warning".to_owned(),
                "1 events added".to_owned()
            ),
            (
                "another-current".to_owned(),
                true,
                "warning".to_owned(),
                "A current year is already in place".to_owned()
            ),
        ]
    );
    assert_eq!(
        checks.body["items"][0]["label"],
        "The {academicYear} has reached its end date"
    );

    let closed = w
        .post(
            &format!("/v1/academic-years/{id}/close"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(closed.status, StatusCode::OK, "{}", closed.body);
    let y = &closed.body["year"];
    assert_eq!(y["status"], "completed");
    assert!(y["closedAt"].is_string() && y["reopenedAt"].is_null());
    assert_eq!(y["activity"][0]["action"], "closed");
    assert_eq!(
        w.count("select count(*) from exam_student where exam_id = 'x1'")
            .await,
        1
    );
    let locked = w
        .patch(
            &format!("/v1/academic-years/{id}"),
            &f.admin,
            &json!({"name": "Edited"}),
        )
        .await;
    assert_eq!(
        said(&locked),
        (
            StatusCode::CONFLICT,
            "This {academicYear} is closed. Reopen it to make changes.".to_owned()
        )
    );

    // Reopen, let the class move on, close again: the list of who sat the exam stays as it was.
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/reopen"),
                &f.admin,
                &json!({})
            )
            .await
        ),
        (StatusCode::BAD_REQUEST, "Reason is required.".to_owned())
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/reopen"),
                &f.admin,
                &json!({"reason": "x".repeat(241)})
            )
            .await
        ),
        (StatusCode::BAD_REQUEST, "Reason is too long.".to_owned())
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/reopen"),
                &f.admin,
                &json!({"reason": "x".repeat(401)})
            )
            .await
        ),
        (
            StatusCode::BAD_REQUEST,
            "reason must be shorter than or equal to 400 characters".to_owned()
        )
    );
    let reopened = w
        .post(
            &format!("/v1/academic-years/{id}/reopen"),
            &f.admin,
            &json!({"reason": "  A mark was   wrong "}),
        )
        .await;
    assert_eq!(reopened.status, StatusCode::OK, "{}", reopened.body);
    assert!(reopened.body["year"]["reopenedAt"].is_string());
    assert_eq!(
        (
            reopened.body["year"]["activity"][0]["action"].clone(),
            reopened.body["year"]["activity"][0]["reason"].clone()
        ),
        (json!("reopened"), json!("A mark was wrong"))
    );
    assert_eq!(
        w.patch(
            &format!("/v1/academic-years/{id}"),
            &f.admin,
            &json!({"name": "Edited"})
        )
        .await
        .status,
        StatusCode::OK,
        "a reopened year can be corrected"
    );
    let other = w
        .post("/v1/classes", &f.admin, &json!({"names": "Class 99"}))
        .await
        .body["created"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("update student set class_id = $1")
        .bind(&other)
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id) values ('00000000-0000-4000-8000-0000000000aa', $1, 'Late', 'Joiner', $2)").bind(A).bind(&class).execute(&w.owner).await.unwrap();
    let again = w
        .post(
            &format!("/v1/academic-years/{id}/close"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    assert!(again.body["year"]["reopenedAt"].is_null());
    assert_eq!(
        w.count("select count(*) from exam_student where exam_id = 'x1'")
            .await,
        1,
        "closing again does not write the list again"
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/reopen"),
                &f.admin,
                &json!({"reason": "r"})
            )
            .await
        )
        .0,
        StatusCode::OK
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/restore"),
                &f.admin,
                &json!({})
            )
            .await
        ),
        (
            StatusCode::CONFLICT,
            "Only an archived year can be restored.".to_owned()
        )
    );

    let archived = w
        .post(
            &format!("/v1/academic-years/{id}/archive"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (
            archived.status,
            archived.body["year"]["status"].clone(),
            archived.body["year"]["reopenedAt"].clone()
        ),
        (StatusCode::OK, json!("archived"), Value::Null)
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/close"),
                &f.admin,
                &json!({})
            )
            .await
        ),
        (
            StatusCode::CONFLICT,
            "An archived year cannot be closed.".to_owned()
        )
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/archive"),
                &f.admin,
                &json!({})
            )
            .await
        ),
        (
            StatusCode::CONFLICT,
            "Only a completed {academicYear} can be archived.".to_owned()
        )
    );
    assert_eq!(
        said(
            &w.post(
                &format!("/v1/academic-years/{id}/reopen"),
                &f.admin,
                &json!({"reason": "r"})
            )
            .await
        ),
        (
            StatusCode::CONFLICT,
            "Only a closed {academicYear} can be reopened.".to_owned()
        )
    );
    let restored = w
        .post(
            &format!("/v1/academic-years/{id}/restore"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (restored.status, restored.body["year"]["status"].clone()),
        (StatusCode::OK, json!("completed"))
    );
    let actions: Vec<String> = restored.body["year"]["activity"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["action"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(actions[..2], ["restored", "archived"]);
    for action in ["close", "reopen", "archive", "restore"] {
        assert_eq!(
            w.post(
                &format!("/v1/academic-years/{id}/{action}"),
                &f.owner_b,
                &json!({"reason": "r"})
            )
            .await
            .status,
            StatusCode::NOT_FOUND,
            "{action}"
        );
    }
}

async fn not_ready_to_close(f: &Fx) {
    let w = &f.world;
    let id = add_year(f, -30, 300).await;
    sqlx::query("insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date, status) values ('p1', $1, 'Term 1', 'term', 1, $2::date, $3::date, 'active')")
        .bind(&id).bind(day(f, -30).await).bind(day(f, 30).await).execute(&w.owner).await.unwrap();
    let checks = w
        .get(&format!("/v1/academic-years/{id}/closure-checks"), &f.admin)
        .await
        .body;
    assert_eq!(checks["canClose"], false);
    let by_id = |key: &str| {
        checks["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == key)
            .unwrap()
            .clone()
    };
    assert_eq!(
        (
            by_id("end-date")["ok"].clone(),
            by_id("end-date")["detail"].clone()
        ),
        (
            json!(false),
            json!(format!("Ends {}, which is still ahead", day(f, 300).await))
        )
    );
    assert_eq!(by_id("terms")["detail"], "1 of 1 still running");
    assert_eq!(by_id("calendar")["detail"], "No calendar events yet");
    assert_eq!(
        (
            by_id("another-current")["ok"].clone(),
            by_id("another-current")["detail"].clone()
        ),
        (
            json!(false),
            json!("Closing this year leaves no current {academicYear}")
        )
    );
    let blocked = w
        .post(
            &format!("/v1/academic-years/{id}/close"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(said(&blocked), (StatusCode::CONFLICT, "Not ready to close: The {academicYear} has reached its end date, All {term.many} are completed.".to_owned()));
    assert_eq!(status_of(f, &id).await, "current");

    // A year that ends today has reached its end date.
    let today_end = add_year(f, -10, 0).await;
    let c = w
        .get(
            &format!("/v1/academic-years/{today_end}/closure-checks"),
            &f.admin,
        )
        .await
        .body;
    assert_eq!(
        (c["items"][0]["ok"].clone(), c["items"][0]["detail"].clone()),
        (json!(true), json!(format!("Ended {}", day(f, 0).await)))
    );

    // No terms at all is a warning, not a blocker.
    let bare = add_year(f, -400, -300).await;
    let c = w
        .get(
            &format!("/v1/academic-years/{bare}/closure-checks"),
            &f.admin,
        )
        .await
        .body;
    let terms = c["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "terms")
        .unwrap()
        .clone();
    assert_eq!(
        (
            terms["severity"].clone(),
            terms["ok"].clone(),
            terms["detail"].clone()
        ),
        (
            json!("warning"),
            json!(false),
            json!("No {term.many} have been created for this year")
        )
    );
    assert_eq!(c["canClose"], true);
}

async fn terms(f: &Fx) {
    let w = &f.world;
    let id = add_year(f, -30, 300).await;
    let url = format!("/v1/academic-years/{id}/periods");
    let (s1, e1, s2, e2) = (
        day(f, -30).await,
        day(f, 100).await,
        day(f, 101).await,
        day(f, 300).await,
    );

    let one = w
        .post(
            &url,
            &f.admin,
            &json!({"name": "  Term   1 ", "startDate": s1, "endDate": e1}),
        )
        .await;
    assert_eq!(one.status, StatusCode::CREATED, "{}", one.body);
    let p = &one.body["period"];
    assert_eq!(
        (
            p["name"].clone(),
            p["type"].clone(),
            p["sequence"].clone(),
            p["status"].clone(),
            p["academicYearId"].clone()
        ),
        (
            json!("Term 1"),
            json!("term"),
            json!(1),
            json!("upcoming"),
            json!(id)
        )
    );
    let two = w.post(&url, &f.admin, &json!({"name": "Term 2", "startDate": s2, "endDate": e2, "type": "semester", "sequence": "9"})).await;
    assert_eq!(
        (
            two.body["period"]["sequence"].clone(),
            two.body["period"]["type"].clone()
        ),
        (json!(2), json!("semester")),
        "the number is the next one, whatever was sent"
    );

    for (body, message) in [
        (
            json!({"startDate": s1, "endDate": e1}),
            "Term name is required.",
        ),
        (
            json!({"name": "T", "endDate": e1}),
            "Term start date is not a valid date.",
        ),
        (
            json!({"name": "T", "startDate": s1}),
            "Term end date is not a valid date.",
        ),
        (
            json!({"name": "T", "startDate": e1, "endDate": s1}),
            "End date must be on or after the start date.",
        ),
        (
            json!({"name": "T", "startDate": day(f, -31).await, "endDate": e1}),
            "Term start date must fall within the {academicYear}.",
        ),
        (
            json!({"name": "T", "startDate": s1, "endDate": day(f, 301).await}),
            "Term end date must fall within the {academicYear}.",
        ),
        (
            json!({"name": "T", "startDate": s1, "endDate": e1, "type": "decade"}),
            "That kind of {term} is not recognised.",
        ),
        (
            json!({"name": "T", "startDate": s1, "endDate": e1, "type": 5}),
            "type must be shorter than or equal to 20 characters",
        ),
        (
            json!({"name": "T", "startDate": s1, "endDate": e1, "sequence": "x"}),
            "sequence must be an integer number",
        ),
        (
            json!({"name": "x".repeat(61), "startDate": s1, "endDate": e1}),
            "name must be shorter than or equal to 60 characters",
        ),
    ] {
        assert_eq!(
            said(&w.post(&url, &f.admin, &body).await),
            (StatusCode::BAD_REQUEST, message.to_owned()),
            "{body}"
        );
    }
    assert_eq!(w.count("select count(*) from academic_period").await, 2);
    assert_eq!(
        w.post(
            &url,
            &f.owner_b,
            &json!({"name": "T", "startDate": s1, "endDate": e1})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // Added at once, every term gets its own number.
    let bodies: Vec<Value> = (0..8)
        .map(|i| json!({"name": format!("Extra {i}"), "startDate": s1, "endDate": e1}))
        .collect();
    let racing = support::join_all(8, |i| w.post(&url, &f.admin, &bodies[i])).await;
    assert!(
        racing.iter().all(|r| r.status == StatusCode::CREATED),
        "{:?}",
        racing
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        w.count("select count(distinct sequence) from academic_period")
            .await,
        10
    );

    // Starting a term completes the one that was running; the delete takes it away.
    let (p1, p2) = (
        one.body["period"]["id"].as_str().unwrap().to_owned(),
        two.body["period"]["id"].as_str().unwrap().to_owned(),
    );
    let start = |p: String| {
        let at = format!("{url}/{p}");
        async move { w.patch(&at, &f.admin, &json!({"status": "active"})).await }
    };
    assert_eq!(start(p1.clone()).await.body["period"]["status"], "active");
    assert_eq!(start(p2.clone()).await.body["period"]["status"], "active");
    assert_eq!(
        w.count("select count(*) from academic_period where status = 'active'")
            .await,
        1
    );
    assert_eq!(
        w.count(&format!(
            "select count(*) from academic_period where id = '{p1}' and status = 'completed'"
        ))
        .await,
        1
    );
    let both = support::join_all(2, |i| start(if i == 0 { p1.clone() } else { p2.clone() })).await;
    assert!(both.iter().all(|r| r.status == StatusCode::OK));
    assert_eq!(
        w.count("select count(*) from academic_period where status = 'active'")
            .await,
        1,
        "never two running terms"
    );

    let edited = w
        .patch(
            &format!("{url}/{p1}"),
            &f.admin,
            &json!({"name": "First", "type": "quarter", "endDate": day(f, 50).await}),
        )
        .await;
    assert_eq!(
        (
            edited.body["period"]["name"].clone(),
            edited.body["period"]["type"].clone(),
            edited.body["period"]["endDate"].clone()
        ),
        (json!("First"), json!("quarter"), json!(day(f, 50).await))
    );
    for (body, message) in [
        (
            json!({"status": "paused"}),
            "That {term} status is not recognised.",
        ),
        (
            json!({"status": null}),
            "That {term} status is not recognised.",
        ),
        (
            json!({"type": null}),
            "That kind of {term} is not recognised.",
        ),
        (
            json!({"startDate": day(f, 200).await}),
            "End date must be on or after the start date.",
        ),
        (json!({"name": ""}), "Term name is required."),
    ] {
        assert_eq!(
            said(&w.patch(&format!("{url}/{p1}"), &f.admin, &body).await),
            (StatusCode::BAD_REQUEST, message.to_owned()),
            "{body}"
        );
    }
    assert_eq!(
        said(
            &w.patch(&format!("{url}/{SOME_ID}"), &f.admin, &json!({}))
                .await
        ),
        (
            StatusCode::NOT_FOUND,
            "That {term} was not found.".to_owned()
        )
    );
    assert_eq!(
        w.patch(&format!("{url}/{p1}"), &f.owner_b, &json!({"name": "Mine"}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let other = add_year(f, 301, 600).await;
    assert_eq!(
        w.delete(
            &format!("/v1/academic-years/{other}/periods/{p1}"),
            &f.admin
        )
        .await
        .status,
        StatusCode::NOT_FOUND,
        "a term is found only inside its own year"
    );

    let removed = w.delete(&format!("{url}/{p2}"), &f.admin).await;
    assert_eq!(
        (removed.status, removed.body),
        (StatusCode::OK, json!({"status": "ok"}))
    );
    assert_eq!(
        w.delete(&format!("{url}/{p2}"), &f.admin).await.status,
        StatusCode::NOT_FOUND
    );

    // A closed year keeps its terms as they are.
    sqlx::query("update academic_year set status = 'completed', closed_at = now() at time zone 'utc' where id = $1").bind(&id).execute(&w.owner).await.unwrap();
    let locked = "This {academicYear} is closed. Reopen it to make changes.".to_owned();
    assert_eq!(
        said(
            &w.post(
                &url,
                &f.admin,
                &json!({"name": "T", "startDate": s1, "endDate": e1})
            )
            .await
        ),
        (StatusCode::CONFLICT, locked.clone())
    );
    assert_eq!(
        said(
            &w.patch(&format!("{url}/{p1}"), &f.admin, &json!({"name": "T"}))
                .await
        ),
        (StatusCode::CONFLICT, locked.clone())
    );
    assert_eq!(
        said(&w.delete(&format!("{url}/{p1}"), &f.admin).await),
        (StatusCode::CONFLICT, locked)
    );
}

async fn the_application_isolates_on_its_own(f: &Fx) {
    let bare = f.world.without_rls();
    let id = add_year_with(&bare, f, -30, 300).await;
    let period = bare
        .post(
            &format!("/v1/academic-years/{id}/periods"),
            &f.admin,
            &json!({"name": "T", "startDate": day(f, -30).await, "endDate": day(f, 30).await}),
        )
        .await;
    let pid = period.body["period"]["id"].as_str().unwrap().to_owned();
    let url = format!("/v1/academic-years/{id}");
    let theirs = &f.owner_b;
    assert_eq!(
        bare.get("/v1/academic-years", theirs).await.body["years"],
        json!([])
    );
    for reply in [
        bare.get(&url, theirs).await,
        bare.patch(&url, theirs, &json!({"name": "Mine"})).await,
        bare.get(&format!("{url}/closure-checks"), theirs).await,
        bare.post(&format!("{url}/make-current"), theirs, &json!({}))
            .await,
        bare.post(&format!("{url}/close"), theirs, &json!({})).await,
        bare.post(
            &format!("{url}/periods"),
            theirs,
            &json!({"name": "T", "startDate": day(f, -30).await, "endDate": day(f, 30).await}),
        )
        .await,
        bare.patch(
            &format!("{url}/periods/{pid}"),
            theirs,
            &json!({"name": "Mine"}),
        )
        .await,
        bare.delete(&format!("{url}/periods/{pid}"), theirs).await,
    ] {
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.body);
    }
    assert_eq!(
        name_of(f, &id).await,
        bare.get(&url, &f.admin).await.body["year"]["name"]
            .as_str()
            .unwrap()
    );
    assert_eq!(bare.count("select count(*) from academic_period").await, 1);
}

async fn add_year_with(world: &World, f: &Fx, from: i32, to: i32) -> String {
    let reply = world
        .post(
            "/v1/academic-years",
            &f.admin,
            &json!({"startDate": day(f, from).await, "endDate": day(f, to).await}),
        )
        .await;
    year_id(&reply)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn academic_years_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_do_what);
    case!(adding_a_year);
    case!(years_added_at_once);
    case!(the_year_to_offer);
    case!(reading);
    case!(changing_a_year);
    case!(making_a_year_current);
    case!(nothing_is_half_done);
    case!(closing_a_year);
    case!(not_ready_to_close);
    case!(terms);
    case!(the_application_isolates_on_its_own);
}
