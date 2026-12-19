//! Homework end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case mirrors something the legacy homework code or `homework.e2e-spec.ts` promises.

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
    A, B, allow_inserts, class, day, learner, lesson, period, refuse_inserts, rls, section, send,
    subject,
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
    kids: Vec<String>,
    today: String,
    yesterday: String,
    next_week: String,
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
    let mut kids = Vec::new();
    for (n, first, sec) in [
        (1, "Asha", Some(&sec_a)),
        (2, "Bala", Some(&sec_a)),
        (3, "Chitra", Some(&sec_b)),
        (4, "Dev", None),
    ] {
        kids.push(learner(&w, A, n, first, &class, sec.map(String::as_str)).await);
    }
    let today = day(&w, 0).await;
    let yesterday = day(&w, -1).await;
    let next_week = day(&w, 7).await;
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
        kids,
        today,
        yesterday,
        next_week,
    }
}

async fn set(
    f: &Fx,
    cookie: &str,
    section: Option<&str>,
    subject: &str,
    due: &str,
) -> support::Reply {
    f.w.post("/v1/homework", cookie, &json!({"classId": f.class, "sectionId": section, "subjectId": subject, "title": "  Chapter 3 ", "instructions": "Read it", "dueOn": due})).await
}

fn mark(f: &Fx, who: usize, state: &str, extra: impl std::borrow::Borrow<Value>) -> Value {
    let mut m = json!({"studentId": f.kids[who], "state": state});
    for (k, v) in extra.borrow().as_object().unwrap() {
        m[k] = v.clone();
    }
    m
}

async fn record(f: &Fx, cookie: &str, id: &str, marks: &[Value]) -> support::Reply {
    f.w.post(
        &format!("/v1/homework/{id}/marks"),
        cookie,
        &json!({"marks": marks}),
    )
    .await
}

async fn who_may_set_work(f: &Fx) {
    let own = set(f, &f.t1, Some(&f.sec_a), &f.maths, &f.next_week).await;
    assert_eq!(own.status, StatusCode::CREATED, "{}", own.body);
    assert_eq!(own.body["homework"]["title"], "Chapter 3");
    assert_eq!(own.body["homework"]["mine"], true);
    assert_eq!(own.body["homework"]["can"]["edit"], true);
    let other_section = set(f, &f.t1, Some(&f.sec_b), &f.maths, &f.next_week).await;
    assert_eq!(
        (other_section.status, other_section.body["detail"].clone()),
        (
            StatusCode::FORBIDDEN,
            json!(
                "Only someone who teaches this {subject} to that {group}, by the timetable, or who oversees homework can set it."
            )
        )
    );
    let whole_class = set(f, &f.t2, None, &f.maths, &f.next_week).await;
    assert_eq!(
        whole_class.status,
        StatusCode::CREATED,
        "any teacher of the subject may set work for the whole class"
    );
    assert_eq!(
        set(f, &f.t1, Some(&f.sec_a), &f.english, &f.next_week)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        set(f, &f.staff, Some(&f.sec_a), &f.maths, &f.next_week)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        set(f, &f.admin, Some(&f.sec_b), &f.english, &f.next_week)
            .await
            .status,
        StatusCode::CREATED,
        "those who oversee set any"
    );
    let unknown = set(f, &f.admin, None, &academics::uid(99), &f.next_week).await;
    assert_eq!(unknown.body["detail"], "That {subject} was not found.");
    let bad_day = set(f, &f.admin, None, &f.maths, "next week").await;
    assert_eq!(bad_day.body["detail"], "Use a date written as YYYY-MM-DD.");
    let outsider = set(f, &f.owner_b, None, &f.maths, &f.next_week).await;
    assert_eq!(
        (outsider.status, outsider.body["detail"].clone()),
        (StatusCode::NOT_FOUND, json!("That {group} was not found."))
    );
    let id = own.body["homework"]["id"].as_str().unwrap();
    let changed =
        f.w.patch(
            &format!("/v1/homework/{id}"),
            &f.t1,
            &json!({"title": "Chapter 4", "dueOn": f.today}),
        )
        .await;
    assert_eq!(
        (
            changed.body["homework"]["title"].clone(),
            changed.body["homework"]["dueOn"].clone()
        ),
        (json!("Chapter 4"), json!(f.today))
    );
    let t2 =
        f.w.patch(
            &format!("/v1/homework/{id}"),
            &f.t2,
            &json!({"title": "Mine now"}),
        )
        .await;
    assert_eq!(t2.status, StatusCode::FORBIDDEN);
    assert_eq!(
        f.w.patch(
            &format!("/v1/homework/{id}"),
            &f.owner_b,
            &json!({"title": "x"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.patch(
            &format!("/v1/homework/{id}"),
            &f.t1,
            &json!({"title": null})
        )
        .await
        .body["detail"],
        "A required value is missing."
    );
}

async fn who_the_work_reaches(f: &Fx) {
    let section_work = set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.next_week).await;
    let names: Vec<_> = section_work.body["homework"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Asha Rao", "Bala Rao"]);
    assert_eq!(
        section_work.body["homework"]["rows"][0]["sectionName"],
        Value::Null
    );
    let class_work = set(f, &f.admin, None, &f.maths, &f.next_week).await;
    let rows = class_work.body["homework"]["rows"].as_array().unwrap();
    assert_eq!(
        rows.len(),
        4,
        "the whole class, the learner with no section included"
    );
    assert_eq!(
        (
            rows[0]["sectionName"].clone(),
            rows[3]["sectionName"].clone()
        ),
        (json!("A"), json!(null))
    );
    assert_eq!(class_work.body["homework"]["progress"]["students"], 4);
}

async fn late_missing_and_excused(f: &Fx) {
    let made = set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.yesterday).await;
    let id = made.body["homework"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        made.body["homework"]["progress"]["missing"], 2,
        "past due and nothing in"
    );
    let r = record(
        f,
        &f.t1,
        &id,
        &[
            mark(
                f,
                0,
                "submitted",
                json!({"handedOn": f.today, "note": "sorry"}),
            ),
            mark(f, 1, "excused", json!({"note": "ill"})),
        ],
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.body);
    let p = &r.body["homework"]["progress"];
    assert_eq!(
        (
            p["submitted"].clone(),
            p["late"].clone(),
            p["missing"].clone(),
            p["excused"].clone()
        ),
        (json!(1), json!(1), json!(0), json!(1))
    );
    assert_eq!(r.body["homework"]["rows"][0]["turn"], 1);
    assert_eq!(
        f.w.count("select count(*) from record_activity where kind = 'homework.submitted'")
            .await,
        1
    );
    // Correcting the day re-derives late and missing, because neither is stored.
    let later =
        f.w.patch(
            &format!("/v1/homework/{id}"),
            &f.t1,
            &json!({"dueOn": f.next_week}),
        )
        .await;
    let p = &later.body["homework"]["progress"];
    assert_eq!(
        (p["late"].clone(), p["missing"].clone()),
        (json!(0), json!(0))
    );
    // A return stamps its moment once; correcting the feedback leaves it; a re-submission is a turn.
    let returned = record(
        f,
        &f.t1,
        &id,
        &[mark(f, 0, "returned", json!({"feedback": "Good"}))],
    )
    .await;
    let at = returned.body["homework"]["rows"][0]["returnedAt"].clone();
    assert!(at.is_string());
    let fixed = record(
        f,
        &f.t1,
        &id,
        &[mark(f, 0, "returned", json!({"feedback": "Very good"}))],
    )
    .await;
    assert_eq!(fixed.body["homework"]["rows"][0]["returnedAt"], at);
    assert_eq!(fixed.body["homework"]["rows"][0]["feedback"], "Very good");
    assert_eq!(fixed.body["homework"]["rows"][0]["turn"], 1);
    let again = record(f, &f.t1, &id, &[mark(f, 0, "submitted", json!({}))]).await;
    assert_eq!(again.body["homework"]["rows"][0]["turn"], 2);
    let undone = record(f, &f.t1, &id, &[mark(f, 0, "assigned", json!({}))]).await;
    let row = &undone.body["homework"]["rows"][0];
    assert_eq!(
        (
            row["state"].clone(),
            row["handedOn"].clone(),
            row["turn"].clone()
        ),
        (json!("assigned"), json!(null), json!(2))
    );
}

async fn what_each_move_refuses(f: &Fx) {
    let made = set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.next_week).await;
    let id = made.body["homework"]["id"].as_str().unwrap().to_owned();
    for (m, status, said) in [
        (
            mark(f, 0, "submitted", json!({})),
            400,
            "Asha Rao: Record the day the work was handed in.",
        ),
        (
            mark(f, 0, "submitted", json!({"handedOn": f.next_week})),
            400,
            "Asha Rao: The hand-in day cannot be after today.",
        ),
        (
            mark(f, 0, "returned", json!({"handedOn": f.today})),
            400,
            "Asha Rao: Returning work needs feedback for the learner.",
        ),
        (
            mark(f, 0, "excused", json!({})),
            400,
            "Asha Rao: Excusing work needs a reason.",
        ),
        (
            mark(f, 0, "excused", json!({"note": null})),
            400,
            "Asha Rao: Excusing work needs a reason.",
        ),
        (
            mark(f, 0, "assigned", json!({"note": "x"})),
            400,
            "Asha Rao: Assigned work has no note to keep.",
        ),
        (
            mark(f, 3, "assigned", json!({})),
            400,
            "One of those {person.many} is not in this register.",
        ),
    ] {
        let r = record(f, &f.t1, &id, std::slice::from_ref(&m)).await;
        assert_eq!(
            (r.status.as_u16(), r.body["detail"].clone()),
            (status, json!(said)),
            "{m}"
        );
    }
    record(
        f,
        &f.t1,
        &id,
        &[mark(
            f,
            0,
            "returned",
            json!({"handedOn": f.today, "feedback": "Fine"}),
        )],
    )
    .await;
    let excused = record(
        f,
        &f.t1,
        &id,
        &[mark(f, 0, "excused", json!({"note": "ill"}))],
    )
    .await;
    assert_eq!(
        (excused.status, excused.code()),
        (StatusCode::CONFLICT, "returned-work")
    );
    let empty =
        f.w.post(
            &format!("/v1/homework/{id}/marks"),
            &f.t1,
            &json!({"marks": []}),
        )
        .await;
    assert_eq!(empty.body["detail"], "There are no marks to save.");
    assert_eq!(
        f.w.post(&format!("/v1/homework/{id}/marks"), &f.t1, &json!({}))
            .await
            .body["detail"],
        "Save at most 500 marks at a time."
    );
    assert_eq!(
        record(f, &f.t2, &id, &[mark(f, 0, "assigned", json!({}))])
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        record(f, &f.owner_b, &id, &[mark(f, 0, "assigned", json!({}))])
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // One bad mark leaves the others unsaved, and a failure on the timeline leaves nothing behind.
    let r = record(
        f,
        &f.t1,
        &id,
        &[
            mark(f, 1, "submitted", json!({"handedOn": f.today})),
            mark(f, 0, "excused", json!({"note": "x"})),
        ],
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(f.w.count("select count(*) from homework_submission where student_id = '00000000-0000-4000-a000-000000003002'").await, 0);
    refuse_inserts(&f.w, "record_activity").await;
    let failed = record(
        f,
        &f.t1,
        &id,
        &[mark(f, 1, "submitted", json!({"handedOn": f.today}))],
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    allow_inserts(&f.w, "record_activity").await;
    assert_eq!(f.w.count("select count(*) from homework_submission where student_id = '00000000-0000-4000-a000-000000003002'").await, 0);
}

async fn the_list_and_the_strip(f: &Fx) {
    set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.next_week).await;
    let old = set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.yesterday).await;
    let id = old.body["homework"]["id"].as_str().unwrap().to_owned();
    record(
        f,
        &f.t1,
        &id,
        &[mark(f, 0, "submitted", json!({"handedOn": f.today}))],
    )
    .await;
    let list = f.w.get("/v1/homework", &f.t1).await;
    assert_eq!(list.body["total"], 2);
    assert_eq!(
        list.body["assignments"][0]["dueOn"],
        f.yesterday.as_str(),
        "the earliest day first"
    );
    assert_eq!(list.body["assignments"][0]["mine"], true);
    let upcoming = f.w.get("/v1/homework?due=upcoming", &f.t1).await;
    assert_eq!(upcoming.body["total"], 1);
    assert_eq!(
        f.w.get("/v1/homework?due=past&q=chapter", &f.t1).await.body["total"],
        1
    );
    assert_eq!(
        f.w.get("/v1/homework?due=later", &f.t1).await.body["detail"],
        "Show work that is upcoming or past."
    );
    let strip = f.w.get("/v1/homework/counts", &f.t1).await;
    assert_eq!(
        (
            strip.body["open"].clone(),
            strip.body["missing"].clone(),
            strip.body["late"].clone()
        ),
        (json!(1), json!(1), json!(1))
    );
    let subjects = f.w.get("/v1/homework/subjects", &f.t1).await;
    assert_eq!(subjects.body["subjects"][0]["name"], "English");
    assert_eq!(
        f.w.get("/v1/homework", &f.staff).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(f.w.get("/v1/homework", &f.owner_b).await.body["total"], 0);
}

async fn removing_work(f: &Fx) {
    let empty = set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.next_week).await;
    let kept = set(f, &f.admin, Some(&f.sec_a), &f.maths, &f.next_week).await;
    let empty_id = empty.body["homework"]["id"].as_str().unwrap().to_owned();
    let kept_id = kept.body["homework"]["id"].as_str().unwrap().to_owned();
    record(
        f,
        &f.t1,
        &kept_id,
        &[mark(f, 0, "submitted", json!({"handedOn": f.today}))],
    )
    .await;
    assert_eq!(
        f.w.delete(&format!("/v1/homework/{empty_id}"), &f.t1)
            .await
            .status,
        StatusCode::FORBIDDEN,
        "removing is for those who oversee"
    );
    assert_eq!(
        f.w.delete(&format!("/v1/homework/{empty_id}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let refused =
        f.w.delete(&format!("/v1/homework/{kept_id}"), &f.admin)
            .await;
    assert_eq!(
        (refused.status, refused.body["detail"].clone()),
        (
            StatusCode::CONFLICT,
            json!("Work has come in for this assignment; it cannot be deleted.")
        )
    );
    let gone = send(
        &f.w,
        "DELETE",
        &format!("/v1/homework/{empty_id}"),
        &f.admin,
        None,
    )
    .await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    assert_eq!(
        f.w.get(&format!("/v1/homework/{empty_id}"), &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.get("/v1/homework/not-an-id", &f.admin).await.status,
        StatusCode::NOT_FOUND
    );
    let bare = f.w.without_rls();
    assert_eq!(
        bare.get(&format!("/v1/homework/{kept_id}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn homework_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_set_work);
    case!(who_the_work_reaches);
    case!(late_missing_and_excused);
    case!(what_each_move_refuses);
    case!(the_list_and_the_strip);
    case!(removing_work);
}
