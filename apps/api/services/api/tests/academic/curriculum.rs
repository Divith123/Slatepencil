//! The curriculum end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Each case mirrors something the legacy curriculum code or `curriculum.e2e-spec.ts`
//! promises.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/academic/mod.rs"]
mod academics;
#[path = "../support/mod.rs"]
mod support;

use academics::{
    A, B, allow_inserts, class, day, lesson, period, put, refuse_inserts, rls, section, send,
    subject, uid,
};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::World;

struct Fx {
    w: World,
    admin: String,
    t1: String,
    t2: String,
    staff: String,
    owner_b: String,
    class: String,
    sec_a: String,
    sec_b: String,
    maths: String,
    english: String,
    year: String,
    yesterday: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let w = World::new(server).await;
    rls(&w).await;
    let (founder_a, _) = w.person("founder-a").await;
    let (founder_b, owner_b) = w.person("founder-b").await;
    w.workspace(A, &founder_a).await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    let (_, admin) = w.staff_member(A, "admin", "admin").await;
    let (t1_id, t1) = w.staff_member(A, "t1", "teacher").await;
    let (t2_id, t2) = w.staff_member(A, "t2", "teacher").await;
    let (_, staff) = w.staff_member(A, "staff", "staff").await;
    let class = class(&w, A, 1, "Class 5", 0).await;
    let sec_a = section(&w, &class, 1, "A").await;
    let sec_b = section(&w, &class, 2, "B").await;
    let maths = subject(&w, A, 1, "Maths").await;
    let english = subject(&w, A, 2, "English").await;
    let p1 = period(&w, A, 1, "Period 1", "08:00", "08:40", false).await;
    lesson(
        &w,
        A,
        1,
        (&class, Some(&sec_a)),
        ("mon", &p1, &maths),
        Some(&t1_id),
        "",
    )
    .await;
    lesson(
        &w,
        A,
        2,
        (&class, Some(&sec_b)),
        ("mon", &p1, &maths),
        Some(&t2_id),
        "",
    )
    .await;
    let year = uid(8000);
    sqlx::query("insert into academic_year (id, workspace_id, name, start_date, end_date, status) values ($1, $2, '2026-27', (now() at time zone 'UTC')::date - 100, (now() at time zone 'UTC')::date + 200, 'current')")
        .bind(&year)
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let yesterday = day(&w, -1).await;
    Fx {
        w,
        admin,
        t1,
        t2,
        staff,
        owner_b,
        class,
        sec_a,
        sec_b,
        maths,
        english,
        year,
        yesterday,
    }
}

async fn syllabus(f: &Fx, cookie: &str, subject: &str) -> support::Reply {
    f.w.post(
        "/v1/curriculum",
        cookie,
        &json!({"classId": f.class, "subjectId": subject}),
    )
    .await
}

fn topic(title: &str, planned_by: Option<&str>) -> Value {
    json!({"title": title, "outcomes": "Can add", "plannedBy": planned_by, "lessons": 3})
}

async fn draft(f: &Fx, cookie: &str, id: &str, units: &Value) -> support::Reply {
    put(
        &f.w,
        &format!("/v1/curriculum/{id}/draft"),
        cookie,
        &json!({"units": units, "note": " first plan "}),
    )
    .await
}

async fn published(f: &Fx) -> (String, Vec<String>) {
    let made = syllabus(f, &f.t1, &f.maths).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let id = made.body["syllabus"]["id"].as_str().unwrap().to_owned();
    let units = json!([{"title": "Number", "topics": [topic("Fractions", Some(&f.yesterday)), topic("Decimals", None)]}, {"title": "Shape", "topics": [topic("Angles", Some(&f.yesterday))]}]);
    let saved = draft(f, &f.t1, &id, &units).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    let publish =
        f.w.post(&format!("/v1/curriculum/{id}/publish"), &f.t1, &json!({}))
            .await;
    assert_eq!(publish.status, StatusCode::OK, "{}", publish.body);
    let lineages = publish.body["syllabus"]["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["lineage"].as_str().unwrap().to_owned())
        .collect();
    (id, lineages)
}

async fn who_plans_and_marks(f: &Fx) {
    let w = &f.w;
    let own = syllabus(f, &f.t1, &f.maths).await;
    assert_eq!(own.status, StatusCode::CREATED, "{}", own.body);
    assert_eq!(
        (
            own.body["syllabus"]["can"]["plan"].clone(),
            own.body["syllabus"]["hasDraft"].clone(),
            own.body["syllabus"]["published"].clone()
        ),
        (json!(true), json!(true), json!(null))
    );
    let strange = syllabus(f, &f.t1, &f.english).await;
    assert_eq!(
        (strange.status, strange.body["detail"].clone()),
        (
            StatusCode::FORBIDDEN,
            json!(
                "Only someone who teaches it, by the timetable, or who oversees teaching can add it."
            )
        )
    );
    assert_eq!(
        syllabus(f, &f.staff, &f.maths).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        syllabus(f, &f.admin, &f.english).await.status,
        StatusCode::CREATED
    );
    let twice = syllabus(f, &f.t2, &f.maths).await;
    assert_eq!(
        (twice.status, twice.body["detail"].clone()),
        (
            StatusCode::CONFLICT,
            json!("That {group} already has a syllabus for this {subject} this year.")
        )
    );
    let no_subject = w
        .post(
            "/v1/curriculum",
            &f.admin,
            &json!({"classId": f.class, "subjectId": uid(77)}),
        )
        .await;
    assert_eq!(no_subject.body["detail"], "That {subject} was not found.");
    let year = w
        .post(
            "/v1/curriculum",
            &f.admin,
            &json!({"classId": f.class, "subjectId": f.maths, "yearId": uid(78)}),
        )
        .await;
    assert_eq!(
        (year.status, year.body["detail"].clone()),
        (
            StatusCode::NOT_FOUND,
            json!("That {academicYear} was not found.")
        )
    );
    let sections = own.body["syllabus"]["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0]["teachers"], json!(["Person t1"]));
    assert_eq!(
        w.get("/v1/curriculum", &f.staff).await.status,
        StatusCode::OK
    );
    let listed = w.get("/v1/curriculum", &f.t1).await;
    assert_eq!(
        (
            listed.body["year"]["name"].clone(),
            listed.body["syllabi"].as_array().unwrap().len()
        ),
        (json!("2026-27"), 2)
    );
    assert_eq!(
        listed.body["syllabi"][1]["mine"], true,
        "Maths, which t1 teaches"
    );
    assert_eq!(
        listed.body["toPlan"],
        json!([]),
        "everything taught already has a syllabus"
    );
}

async fn the_plan_in_versions(f: &Fx) {
    let w = &f.w;
    let (id, lineages) = published(f).await;
    assert_eq!(lineages.len(), 3);
    let one = w.get(&format!("/v1/curriculum/{id}"), &f.t1).await;
    assert_eq!(
        (
            one.body["syllabus"]["published"].clone(),
            one.body["syllabus"]["hasDraft"].clone()
        ),
        (json!(1), json!(false))
    );
    assert_eq!(one.body["syllabus"]["topics"][0]["unit"], "Number");
    assert_eq!(one.body["syllabus"]["versions"][0]["status"], "published");
    // A new draft starts as the next version; a topic kept by lineage keeps it, anything else is new.
    let units = json!([{"title": "Number", "topics": [{"lineage": lineages[0], "title": "Fractions!", "outcomes": "", "plannedBy": null, "lessons": 2}, {"lineage": uid(555), "title": "Invented", "outcomes": "", "plannedBy": null, "lessons": 0}]}]);
    let second = draft(f, &f.t1, &id, &units).await;
    let draft_topics = second.body["syllabus"]["draft"]["topics"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(
        (
            draft_topics[0]["lineage"].clone(),
            draft_topics[1]["lineage"] != json!(uid(555))
        ),
        (json!(lineages[0]), true)
    );
    assert_eq!(second.body["syllabus"]["versions"][0]["version"], 2);
    // A draft is for those who plan.
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}/versions/2"), &f.staff)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}/versions/2"), &f.t1)
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}/versions/1"), &f.staff)
            .await
            .body["topics"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}/versions/9"), &f.staff)
            .await
            .body["detail"],
        "That version was not found."
    );
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}/versions/abc"), &f.staff)
            .await
            .body["detail"],
        "Validation failed (numeric string is expected)"
    );
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}"), &f.staff).await.body["syllabus"]["draft"],
        json!(null)
    );
    // Two people publishing at once: one wins, the other finds no draft.
    let results = support::join_all(2, |_| async {
        w.post(&format!("/v1/curriculum/{id}/publish"), &f.t1, &json!({}))
            .await
            .status
    })
    .await;
    let mut got: Vec<u16> = results.iter().map(http::StatusCode::as_u16).collect();
    got.sort_unstable();
    assert_eq!(got, [200, 409]);
    let after = w.get(&format!("/v1/curriculum/{id}"), &f.t1).await;
    assert_eq!(after.body["syllabus"]["published"], 2);
    let statuses: Vec<_> = after.body["syllabus"]["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["status"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(statuses, ["published", "superseded"]);
    let none = w
        .post(&format!("/v1/curriculum/{id}/publish"), &f.t1, &json!({}))
        .await;
    assert_eq!(none.body["detail"], "There is no draft to publish.");
    let discard = w.delete(&format!("/v1/curriculum/{id}/draft"), &f.t1).await;
    assert_eq!(discard.body["detail"], "There is no draft to discard.");
    // An empty plan cannot be published; a draft thrown away leaves the plan in force.
    draft(f, &f.t1, &id, &json!([])).await;
    assert_eq!(
        w.post(&format!("/v1/curriculum/{id}/publish"), &f.t1, &json!({}))
            .await
            .body["detail"],
        "Add at least one topic before publishing."
    );
    let thrown = w.delete(&format!("/v1/curriculum/{id}/draft"), &f.t1).await;
    assert_eq!(
        (
            thrown.body["syllabus"]["published"].clone(),
            thrown.body["syllabus"]["hasDraft"].clone()
        ),
        (json!(2), json!(false))
    );
    let bad = draft(f, &f.t1, &id, &json!([{"title": " ", "topics": [{"title": "", "outcomes": "", "plannedBy": null, "lessons": 1}, {"lineage": uid(5), "title": "A", "outcomes": "", "plannedBy": null, "lessons": 1}, {"lineage": uid(5), "title": "B", "outcomes": "", "plannedBy": null, "lessons": 1}]}])).await;
    assert_eq!(
        bad.body["detail"],
        "Unit 1 needs a title. Unit 1, topic 1 needs a title. Unit 1, topic 3 repeats another topic."
    );
    assert_eq!(
        draft(f, &f.t2, &id, &json!([])).await.status,
        StatusCode::OK,
        "t2 teaches the subject to section B, so plans it too"
    );
    assert_eq!(
        draft(f, &f.staff, &id, &json!([])).await.status,
        StatusCode::FORBIDDEN
    );
    refuse_inserts(w, "syllabus_topic").await;
    let failed = draft(
        f,
        &f.t1,
        &id,
        &json!([{"title": "U", "topics": [topic("T", None)]}]),
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    allow_inserts(w, "syllabus_topic").await;
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}"), &f.t1).await.body["syllabus"]["topics"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "the plan that was there stays"
    );
}

async fn progress_and_coverage(f: &Fx) {
    let w = &f.w;
    let (id, lineages) = published(f).await;
    let before = w.get(&format!("/v1/curriculum/{id}"), &f.t1).await;
    let a = &before.body["syllabus"]["sections"][0];
    assert_eq!(
        (
            a["progress"]["total"].clone(),
            a["progress"]["due"].clone(),
            a["progress"]["behind"].clone(),
            a["canMark"].clone()
        ),
        (json!(3), json!(2), json!(2), json!(true))
    );
    assert_eq!(
        before.body["syllabus"]["sections"][1]["canMark"], false,
        "t1 does not teach section B"
    );
    let mark = |lineage: &str, section: &str, covered: bool| json!({"lineage": lineage, "sectionId": section, "covered": covered});
    let done = put(
        w,
        &format!("/v1/curriculum/{id}/coverage"),
        &f.t1,
        &mark(&lineages[0], &f.sec_a, true),
    )
    .await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    let a = &done.body["syllabus"]["sections"][0];
    assert_eq!(
        (
            a["progress"]["covered"].clone(),
            a["progress"]["behind"].clone(),
            a["covered"][0]["markedByName"].clone()
        ),
        (json!(1), json!(1), json!("Person t1"))
    );
    let other = put(
        w,
        &format!("/v1/curriculum/{id}/coverage"),
        &f.t1,
        &mark(&lineages[0], &f.sec_b, true),
    )
    .await;
    assert_eq!(
        (other.status, other.body["detail"].clone()),
        (
            StatusCode::FORBIDDEN,
            json!(
                "Topics are marked by the person who teaches it to that {section}, or who oversees teaching."
            )
        )
    );
    assert_eq!(
        put(
            w,
            &format!("/v1/curriculum/{id}/coverage"),
            &f.admin,
            &mark(&lineages[0], &f.sec_b, true)
        )
        .await
        .status,
        StatusCode::OK
    );
    let nothing = put(
        w,
        &format!("/v1/curriculum/{id}/coverage"),
        &f.t1,
        &mark(&uid(900), &f.sec_a, true),
    )
    .await;
    assert_eq!(
        (nothing.status, nothing.code()),
        (StatusCode::CONFLICT, "topic-not-in-plan")
    );
    let no_section = put(
        w,
        &format!("/v1/curriculum/{id}/coverage"),
        &f.t1,
        &json!({"lineage": lineages[0], "sectionId": null, "covered": true}),
    )
    .await;
    assert_eq!(
        no_section.body["detail"],
        "That {section} is not part of this {group}."
    );
    let tomorrow = day(w, 1).await;
    let later = put(w, &format!("/v1/curriculum/{id}/coverage"), &f.t1, &json!({"lineage": lineages[1], "sectionId": f.sec_a, "covered": true, "coveredOn": tomorrow})).await;
    assert_eq!(
        later.body["detail"],
        "A topic cannot be marked taught on a day to come."
    );
    let before_year = put(w, &format!("/v1/curriculum/{id}/coverage"), &f.t1, &json!({"lineage": lineages[1], "sectionId": f.sec_a, "covered": true, "coveredOn": "2000-01-01"})).await;
    assert_eq!(
        before_year.body["detail"],
        "Choose a day inside the {academicYear}."
    );
    let taken_back = put(
        w,
        &format!("/v1/curriculum/{id}/coverage"),
        &f.t1,
        &mark(&lineages[0], &f.sec_a, false),
    )
    .await;
    assert_eq!(
        taken_back.body["syllabus"]["sections"][0]["progress"]["covered"],
        0
    );
    // A mark carries across a new version by lineage.
    put(
        w,
        &format!("/v1/curriculum/{id}/coverage"),
        &f.t1,
        &mark(&lineages[0], &f.sec_a, true),
    )
    .await;
    let units = json!([{"title": "Number", "topics": [{"lineage": lineages[0], "title": "Fractions", "outcomes": "", "plannedBy": null, "lessons": 1}]}]);
    draft(f, &f.t1, &id, &units).await;
    let next = w
        .post(&format!("/v1/curriculum/{id}/publish"), &f.t1, &json!({}))
        .await;
    assert_eq!(
        next.body["syllabus"]["sections"][0]["progress"]["covered"],
        1
    );
}

async fn a_closed_year_and_other_institutions(f: &Fx) {
    let w = &f.w;
    let (id, _) = published(f).await;
    assert_eq!(
        w.get(&format!("/v1/curriculum/{id}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.delete(&format!("/v1/curriculum/{id}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get("/v1/curriculum", &f.owner_b).await.body["year"],
        json!(null)
    );
    assert_eq!(
        w.get(&format!("/v1/curriculum?yearId={}", f.year), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let bare = w.without_rls();
    assert_eq!(
        bare.get(&format!("/v1/curriculum/{id}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    sqlx::query("update academic_year set closed_at = now() where id = $1")
        .bind(&f.year)
        .execute(&w.owner)
        .await
        .unwrap();
    let units = json!([{"title": "U", "topics": [topic("T", None)]}]);
    for reply in [
        draft(f, &f.t1, &id, &units).await,
        w.post(&format!("/v1/curriculum/{id}/publish"), &f.t1, &json!({}))
            .await,
        w.delete(&format!("/v1/curriculum/{id}"), &f.admin).await,
        syllabus(f, &f.admin, &f.english).await,
    ] {
        assert_eq!(
            (reply.status, reply.body["detail"].clone()),
            (
                StatusCode::CONFLICT,
                json!("This {academicYear} is closed. Reopen it to make changes.")
            )
        );
    }
    let closed = w.get(&format!("/v1/curriculum/{id}"), &f.t1).await;
    assert_eq!(
        (
            closed.body["syllabus"]["can"]["plan"].clone(),
            closed.body["syllabus"]["year"]["locked"].clone()
        ),
        (json!(false), json!(true))
    );
    sqlx::query("update academic_year set closed_at = null where id = $1")
        .bind(&f.year)
        .execute(&w.owner)
        .await
        .unwrap();
    let gone = send(w, "DELETE", &format!("/v1/curriculum/{id}"), &f.admin, None).await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    assert_eq!(
        w.count("select count(*) from syllabus_topic").await,
        0,
        "the plan goes with its syllabus"
    );
    assert_eq!(
        w.delete(&format!("/v1/curriculum/{id}"), &f.t1)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn curriculum_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_plans_and_marks);
    case!(the_plan_in_versions);
    case!(progress_and_coverage);
    case!(a_closed_year_and_other_institutions);
}
