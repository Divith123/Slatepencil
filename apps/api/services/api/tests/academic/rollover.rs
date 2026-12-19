//! Moving to the next academic year end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role with row-level security on. Each case mirrors something `year-invariants.e2e-spec.ts`
//! and `services.e2e-spec.ts` promise: the year that ends writes down who sat its exams before anyone
//! moves, the preview predicts exactly what the rollover does, a refused or half-failed rollover changes
//! nothing, and one year is running at a time.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/finance/mod.rs"]
mod finance_kit;

use finance_kit::{A, Fx, class, fail_on, fixture, learner, support, year};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};

const RLS: [&str; 1] = [include_str!(
    "../../../../crates/persistence/rls/parts/academic/rollover.sql"
)];

async fn fx(server: &TempPostgres) -> Fx {
    fixture(server, &RLS).await
}

/// A school with Class 4 and Class 5, two students in Class 4, a year running with a draft exam of
/// Class 4, and the next year waiting.
struct School {
    asha: String,
    ravi: String,
}

async fn school(f: &Fx) -> School {
    let w = &f.world;
    sqlx::query("update workspace set type = 'school' where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    class(w, A, "c4", "Class 4", 4, &[("s4a", "A")]).await;
    class(w, A, "c5", "Class 5", 5, &[("s5a", "A")]).await;
    let asha = learner(w, A, 1, "Asha", Some("c4"), Some("s4a"), "active").await;
    let ravi = learner(w, A, 2, "Ravi", Some("c4"), Some("s4a"), "active").await;
    year(
        w,
        A,
        "y-past",
        "Past",
        "2024-04-01",
        "2025-03-31",
        "current",
    )
    .await;
    year(
        w,
        A,
        "y-next",
        "Next",
        "2025-04-01",
        "2026-03-31",
        "upcoming",
    )
    .await;
    sqlx::query("insert into exam (id, workspace_id, class_id, name, academic_year_id) values ('e1', $1, 'c4', 'Mid-year', 'y-past')")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    School { asha, ravi }
}

fn climb(confirm: &str) -> Value {
    json!({
        "toYearId": "y-next",
        "confirm": confirm,
        "moves": [{"classId": "c4", "sectionId": "s4a", "to": {"kind": "move", "classId": "c5", "sectionId": "s5a"}}],
        "exceptions": []
    })
}

async fn fingerprint(f: &Fx) -> String {
    let w = &f.world;
    let rows: Vec<String> = sqlx::query_scalar(
        "select coalesce(string_agg(id || ':' || coalesce(class_id, '') || ':' || coalesce(section_id, '') || ':' || status, ',' order by id), '') from student
         union all select coalesce(string_agg(id || ':' || status || ':' || coalesce(closed_at::text, ''), ',' order by id), '') from academic_year
         union all select count(*)::text from student_year
         union all select count(*)::text from exam_student
         union all select count(*)::text from record_activity
         union all select count(*)::text from academic_year_event",
    )
    .fetch_all(&w.owner)
    .await
    .unwrap();
    rows.join("|")
}

async fn on_register(f: &Fx, id: &str) -> (Option<String>, String) {
    sqlx::query_as("select class_id, status from student where id = $1")
        .bind(id)
        .fetch_one(&f.world.owner)
        .await
        .unwrap()
}

async fn outcome_of(f: &Fx, id: &str) -> String {
    sqlx::query_scalar("select outcome from student_year where student_id = $1")
        .bind(id)
        .fetch_one(&f.world.owner)
        .await
        .unwrap()
}

fn said(reply: &support::Reply) -> String {
    reply.body["message"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    for denied in [&f.accountant, &f.teacher, &f.front_desk, &f.guardian] {
        assert_eq!(
            w.get("/v1/rollover", denied).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.post("/v1/rollover/preview", denied, &json!({}))
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.post("/v1/rollover", denied, &json!({})).await.status,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        w.call("GET", "/v1/rollover", None, &[], None).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(w.get("/v1/rollover", &f.owner).await.status, StatusCode::OK);
}

async fn the_setup_of_an_empty_institution(f: &Fx) {
    let setup = f.world.get("/v1/rollover", &f.owner).await;
    assert_eq!(setup.status, StatusCode::OK, "{}", setup.body);
    assert_eq!(
        setup.body,
        json!({"institutionType": "", "current": null, "upcoming": [], "units": [], "classes": []})
    );
}

async fn the_setup_offers_the_usual_climb(f: &Fx) {
    school(f).await;
    sqlx::query("update class_section set capacity = 30 where id = 's5a'")
        .execute(&f.world.owner)
        .await
        .unwrap();
    learner(&f.world, A, 3, "Senior", Some("c5"), Some("s5a"), "active").await;
    learner(&f.world, A, 4, "Gone", Some("c5"), Some("s5a"), "former").await;
    let setup = f.world.get("/v1/rollover", &f.owner).await;
    assert_eq!(setup.body["institutionType"], "school");
    assert_eq!(setup.body["current"]["name"], "Past");
    assert_eq!(setup.body["upcoming"].as_array().unwrap().len(), 1);
    assert_eq!(setup.body["upcoming"][0]["id"], "y-next");
    assert_eq!(setup.body["upcoming"][0]["startDate"], "2025-04-01");
    assert_eq!(
        setup.body["units"],
        json!([
            {"classId": "c4", "className": "Class 4", "sectionId": "s4a", "sectionName": "A", "students": 2,
             "destination": {"kind": "move", "classId": "c5", "sectionId": "s5a"}},
            {"classId": "c5", "className": "Class 5", "sectionId": "s5a", "sectionName": "A", "students": 1,
             "destination": {"kind": "graduate"}}
        ])
    );
    assert_eq!(
        setup.body["classes"],
        json!([
            {"id": "c4", "name": "Class 4", "sections": [{"id": "s4a", "name": "A", "capacity": null}]},
            {"id": "c5", "name": "Class 5", "sections": [{"id": "s5a", "name": "A", "capacity": 30}]}
        ])
    );
}

async fn a_preview_writes_nothing_and_says_what_would_happen(f: &Fx) {
    school(f).await;
    let before = fingerprint(f).await;
    let preview = f
        .world
        .post("/v1/rollover/preview", &f.owner, &climb("Next"))
        .await;
    assert_eq!(preview.status, StatusCode::OK, "{}", preview.body);
    assert_eq!(preview.body["problems"], json!([]));
    assert_eq!(
        (&preview.body["from"]["name"], &preview.body["to"]["name"]),
        (&json!("Past"), &json!("Next"))
    );
    assert_eq!(
        preview.body["totals"],
        json!({"promoted": 2, "repeated": 0, "graduated": 0, "left": 0, "students": 2})
    );
    let unit = &preview.body["units"][0];
    assert_eq!(
        (
            &unit["label"],
            &unit["goesTo"],
            &unit["counts"]["promoted"],
            &unit["students"]
        ),
        (
            &json!("Class 4 \u{b7} A"),
            &json!("Class 5 \u{b7} A"),
            &json!(2),
            &json!(2)
        )
    );
    assert_eq!(
        preview.body["warnings"],
        json!([
            "1 exam in Past is not published. Past will be closed, so their marks can only be finished after reopening it."
        ])
    );
    assert_eq!(
        fingerprint(f).await,
        before,
        "a preview changed the institution's records"
    );
}

async fn a_rollover_moves_everyone_and_writes_the_year_down(f: &Fx) {
    let s = school(f).await;
    let w = &f.world;
    let preview = w
        .post("/v1/rollover/preview", &f.owner, &climb("Next"))
        .await;
    let done = w.post("/v1/rollover", &f.owner, &climb("Next")).await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(
        done.body["counts"],
        json!({"promoted": 2, "repeated": 0, "graduated": 0, "left": 0})
    );
    assert_eq!(done.body["year"]["id"], "y-next");
    assert_eq!(
        preview.body["totals"]["promoted"], done.body["counts"]["promoted"],
        "the preview predicted it"
    );

    let classes: Vec<(String, Option<String>)> =
        sqlx::query_as("select class_id, section_id from student order by id")
            .fetch_all(&w.owner)
            .await
            .unwrap();
    assert!(
        classes
            .iter()
            .all(|(c, s)| c == "c5" && s.as_deref() == Some("s5a"))
    );
    let years: Vec<(String, String)> =
        sqlx::query_as("select id, status from academic_year order by id")
            .fetch_all(&w.owner)
            .await
            .unwrap();
    assert_eq!(
        years,
        [
            ("y-next".to_owned(), "current".to_owned()),
            ("y-past".to_owned(), "completed".to_owned())
        ]
    );
    assert_eq!(
        w.count("select count(*) from academic_year where closed_at is not null and id = 'y-past'")
            .await,
        1
    );

    // The ending year's exam keeps the students who sat it, though they have moved.
    let mut roster: Vec<String> = sqlx::query_scalar(
        "select student_id from exam_student where exam_id = 'e1' order by student_id",
    )
    .fetch_all(&w.owner)
    .await
    .unwrap();
    roster.sort();
    assert_eq!(roster, [s.asha.clone(), s.ravi.clone()]);

    // What class the student was in stays on the history, whatever happens to the class later.
    sqlx::query("update school_class set name = 'Renamed later' where id = 'c4'")
        .execute(&w.owner)
        .await
        .unwrap();
    let history: (String, String, String, String, Option<String>) = sqlx::query_as(
        "select class_name, section_name, outcome, moved_to, section_id from student_year where student_id = $1 and academic_year_id = 'y-past'",
    )
    .bind(&s.asha)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        history,
        (
            "Class 4".into(),
            "A".into(),
            "promoted".into(),
            "Class 5 \u{b7} A".into(),
            Some("s4a".into())
        )
    );

    // Each student's timeline says what became of them, in the same transaction.
    let line: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'student.moved_up'",
    )
    .bind(&s.asha)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        line,
        "moved up from Class 4 \u{b7} A to Class 5 \u{b7} A for Next"
    );
    let details: Value = sqlx::query_scalar(
        "select details from record_activity where target_id = $1 and kind = 'student.moved_up'",
    )
    .bind(&s.asha)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        details,
        json!({"from": "Past", "to": "Next", "outcome": "promoted"})
    );
    let event: String = sqlx::query_scalar("select reason from academic_year_event where academic_year_id = 'y-next' and action = 'made_current'")
        .fetch_one(&w.owner)
        .await
        .unwrap();
    assert_eq!(event, "Closed Past; 2 moved up, 0 stayed, 0 left");
}

async fn every_kind_of_ending(f: &Fx) {
    let s = school(f).await;
    let w = &f.world;
    let senior_a = learner(w, A, 3, "Senior A", Some("c5"), Some("s5a"), "active").await;
    let senior_b = learner(w, A, 4, "Senior B", Some("c5"), Some("s5a"), "active").await;
    let stayer = learner(w, A, 5, "Stayer", Some("c4"), Some("s4a"), "active").await;
    let leaver = learner(w, A, 6, "Leaver", Some("c4"), Some("s4a"), "active").await;
    let plan = json!({
        "toYearId": "y-next", "confirm": "Next",
        "moves": [
            {"classId": "c4", "sectionId": "s4a", "to": {"kind": "move", "classId": "c5", "sectionId": "s5a"}},
            {"classId": "c5", "sectionId": "s5a", "to": {"kind": "graduate"}}
        ],
        "exceptions": [{"studentId": stayer, "action": "repeat"}, {"studentId": leaver, "action": "leave"}]
    });
    let preview = w.post("/v1/rollover/preview", &f.owner, &plan).await;
    let done = w.post("/v1/rollover", &f.owner, &plan).await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(
        done.body["counts"],
        json!({"promoted": 2, "repeated": 1, "graduated": 2, "left": 1})
    );
    assert_eq!(
        preview.body["totals"],
        json!({"promoted": 2, "repeated": 1, "graduated": 2, "left": 1, "students": 6})
    );
    assert_eq!(
        on_register(f, &s.asha).await,
        (Some("c5".into()), "active".into())
    );
    assert_eq!(
        on_register(f, &stayer).await,
        (Some("c4".into()), "active".into())
    );
    assert_eq!(on_register(f, &leaver).await, (None, "former".into()));
    assert_eq!(on_register(f, &senior_a).await, (None, "former".into()));
    assert_eq!(on_register(f, &senior_b).await, (None, "former".into()));
    assert_eq!(outcome_of(f, &s.asha).await, "promoted");
    assert_eq!(outcome_of(f, &stayer).await, "repeated");
    assert_eq!(outcome_of(f, &leaver).await, "left");
    assert_eq!(outcome_of(f, &senior_a).await, "graduated");
    assert_eq!(w.count("select count(*) from student_year").await, 6);
    let line: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'student.moved_up'",
    )
    .bind(&leaver)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(line, "left Class 4 \u{b7} A at the end of Past");
}

async fn a_refused_plan_changes_nothing(f: &Fx) {
    school(f).await;
    let w = &f.world;
    let before = fingerprint(f).await;
    let incomplete =
        json!({"toYearId": "y-next", "confirm": "Next", "moves": [], "exceptions": []});
    let preview = w.post("/v1/rollover/preview", &f.owner, &incomplete).await;
    assert_eq!(
        preview.body["problems"],
        json!(["Choose where Class 4 \u{b7} A goes."])
    );
    assert_eq!(
        preview.body["units"][0]["goesTo"], "",
        "nothing is counted while the plan has a problem"
    );
    assert_eq!(preview.body["totals"]["students"], 0);
    let refused = w.post("/v1/rollover", &f.owner, &incomplete).await;
    assert_eq!(
        (refused.status, said(&refused)),
        (
            StatusCode::BAD_REQUEST,
            "Choose where Class 4 \u{b7} A goes.".to_owned()
        )
    );

    let nowhere = json!({
        "toYearId": "y-next", "confirm": "Next", "exceptions": [{"studentId": "ghost", "action": "leave"}],
        "moves": [{"classId": "c4", "sectionId": "s4a", "to": {"kind": "move", "classId": "gone", "sectionId": null}}]
    });
    let broken = w.post("/v1/rollover", &f.owner, &nowhere).await;
    assert_eq!(broken.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        said(&broken),
        "Class 4 \u{b7} A is sent to {a group} that does not exist. {A person} set aside is not on the register as a current {person}."
    );
    let wrong_name = w
        .post("/v1/rollover", &f.owner, &climb("the wrong name"))
        .await;
    assert_eq!(
        (wrong_name.status, said(&wrong_name)),
        (
            StatusCode::BAD_REQUEST,
            "Type the name of the new year, Next, to confirm.".to_owned()
        )
    );
    let unconfirmed = w
        .post(
            "/v1/rollover",
            &f.owner,
            &json!({"toYearId": "y-next", "moves": []}),
        )
        .await;
    assert_eq!(unconfirmed.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        fingerprint(f).await,
        before,
        "a refused rollover changed something"
    );
    let status: String = sqlx::query_scalar("select status from academic_year where id = 'y-past'")
        .fetch_one(&w.owner)
        .await
        .unwrap();
    assert_eq!(status, "current");
}

async fn the_body_is_judged_before_the_register(f: &Fx) {
    school(f).await;
    let w = &f.world;
    for (body, sentence) in [
        (json!({}), "moves must contain no more than 2000 elements"),
        (
            json!({"moves": [5]}),
            "each value in nested property moves must be either object or array",
        ),
        (
            json!({"moves": [{"classId": "c4", "to": {"kind": "stay"}}]}),
            "A group is sent somewhere that is not a place, staying put or leaving.",
        ),
        (
            json!({"moves": [{"classId": "c4"}]}),
            "A move is missing the group it is for, or where it goes.",
        ),
        (
            json!({"moves": [], "exceptions": [{"studentId": "s", "action": "x"}]}),
            "{A person} set aside needs to stay or to leave.",
        ),
    ] {
        let reply = w.post("/v1/rollover/preview", &f.owner, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence.to_owned()),
            "{body}"
        );
    }
    let no_year = w
        .post("/v1/rollover/preview", &f.owner, &json!({"moves": []}))
        .await;
    assert_eq!(said(&no_year), "Choose the year to start.");
    // Once the year is known, a plan that names no place is a problem the preview lists, not a refusal.
    let preview = w
        .post(
            "/v1/rollover/preview",
            &f.owner,
            &json!({"toYearId": "y-next", "moves": [{"classId": "c4", "to": {"kind": "move"}}]}),
        )
        .await;
    assert_eq!(preview.status, StatusCode::OK);
    assert_eq!(
        preview.body["problems"],
        json!(["A group is sent somewhere that is not a place, staying put or leaving."])
    );
    assert_eq!(preview.body["units"], json!([]));
}

async fn the_year_must_be_one_that_can_start(f: &Fx) {
    school(f).await;
    let w = &f.world;
    let plan = |year: &str| json!({"toYearId": year, "confirm": "Next", "moves": []});
    let unknown = w.post("/v1/rollover", &f.owner, &plan("y-nowhere")).await;
    assert_eq!(
        (unknown.status, said(&unknown)),
        (
            StatusCode::NOT_FOUND,
            "That {academicYear} was not found.".to_owned()
        )
    );
    let running = w.post("/v1/rollover", &f.owner, &plan("y-past")).await;
    assert_eq!(
        (running.status, said(&running)),
        (
            StatusCode::CONFLICT,
            "Past is not an upcoming year, so it cannot be started.".to_owned()
        )
    );
    year(
        w,
        A,
        "y-earlier",
        "Earlier",
        "2023-04-01",
        "2024-03-31",
        "upcoming",
    )
    .await;
    let before = w
        .post("/v1/rollover/preview", &f.owner, &plan("y-earlier"))
        .await;
    assert_eq!(
        (before.status, said(&before)),
        (
            StatusCode::CONFLICT,
            "Earlier starts before Past, which is running.".to_owned()
        )
    );

    // With no year running, the preview says so and the rollover is refused.
    sqlx::query("update academic_year set status = 'completed' where id = 'y-past'")
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("delete from academic_year where id = 'y-earlier'")
        .execute(&w.owner)
        .await
        .unwrap();
    let preview = w
        .post("/v1/rollover/preview", &f.owner, &climb("Next"))
        .await;
    assert_eq!(
        preview.body["problems"],
        json!(["There is no {academicYear} running to end. Start one first."])
    );
    assert_eq!(
        (&preview.body["from"]["id"], &preview.body["to"]["id"]),
        (&json!("y-next"), &json!("y-next"))
    );
    let refused = w.post("/v1/rollover", &f.owner, &climb("Next")).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::CONFLICT, "no-year-running")
    );
}

async fn a_failure_halfway_changes_nothing(f: &Fx) {
    school(f).await;
    let before = fingerprint(f).await;
    fail_on(&f.world, "student", "class_id", "c5").await;
    let reply = f.world.post("/v1/rollover", &f.owner, &climb("Next")).await;
    assert_eq!(
        reply.status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "{}",
        reply.body
    );
    assert!(!reply.body.to_string().contains("forced failure"));
    assert_eq!(
        fingerprint(f).await,
        before,
        "the year ended, or someone moved, or a line was written"
    );
    assert_eq!(
        f.world.count("select count(*) from exam_student").await,
        0,
        "the roster was not written down"
    );
}

async fn two_rollovers_at_once_start_the_year_once(f: &Fx) {
    school(f).await;
    let replies = support::join_all(4, |_| async {
        f.world.post("/v1/rollover", &f.owner, &climb("Next")).await
    })
    .await;
    let ok = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    assert_eq!(
        ok,
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| (r.status, &r.body["message"]))
            .collect::<Vec<_>>()
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status != StatusCode::OK)
            .all(|r| r.status == StatusCode::CONFLICT)
    );
    assert_eq!(
        f.world.count("select count(*) from student_year").await,
        2,
        "each student is written down once"
    );
    assert_eq!(
        f.world
            .count("select count(*) from academic_year where status = 'current'")
            .await,
        1
    );
}

async fn another_institution_sees_nothing(f: &Fx) {
    school(f).await;
    let before = fingerprint(f).await;
    let theirs = f
        .world
        .post("/v1/rollover", &f.owner_b, &climb("Next"))
        .await;
    assert_eq!(
        (theirs.status, said(&theirs)),
        (
            StatusCode::NOT_FOUND,
            "That {academicYear} was not found.".to_owned()
        )
    );
    let preview = f
        .world
        .post("/v1/rollover/preview", &f.owner_b, &climb("Next"))
        .await;
    assert_eq!(preview.status, StatusCode::NOT_FOUND);
    let setup = f.world.get("/v1/rollover", &f.owner_b).await;
    assert_eq!(setup.body["units"], json!([]));
    let bare = f.world.without_rls();
    assert_eq!(
        bare.post("/v1/rollover", &f.owner_b, &climb("Next"))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.get("/v1/rollover", &f.owner_b).await.body["classes"],
        json!([])
    );
    assert_eq!(fingerprint(f).await, before);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn rollover_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:path) => {{
            let f = fx(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_do_what);
    case!(the_setup_of_an_empty_institution);
    case!(the_setup_offers_the_usual_climb);
    case!(a_preview_writes_nothing_and_says_what_would_happen);
    case!(a_rollover_moves_everyone_and_writes_the_year_down);
    case!(every_kind_of_ending);
    case!(a_refused_plan_changes_nothing);
    case!(the_body_is_judged_before_the_register);
    case!(the_year_must_be_one_that_can_start);
    case!(a_failure_halfway_changes_nothing);
    case!(two_rollovers_at_once_start_the_year_once);
    case!(another_institution_sees_nothing);
}
