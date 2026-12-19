//! The question bank end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. Each case repeats a scenario of the legacy `questions.e2e-spec.ts`: versions
//! that keep their history, a second person's approval, papers that keep the exact versions they
//! drew, answer keys that stay with those who write papers, and one institution never reaching
//! another's bank.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::needless_pass_by_value,
    clippy::many_single_char_names
)]

#[path = "../kits/academic/mod.rs"]
mod academics;
#[path = "../support/mod.rs"]
mod support;

use academics::{A, B, send, subject};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

const C: &str = "w-cccccccc";

struct Fx {
    w: World,
    owner: String,
    admin: String,
    teacher: String,
    other_teacher: String,
    staff: String,
    owner_b: String,
    solo: String,
    maths: String,
    solo_subject: String,
}

async fn rls(w: &World) {
    for sql in [
        include_str!("../../../../crates/persistence/rls/parts/academic/timetable.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/rollover.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/exams.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/questions.sql"),
    ] {
        sqlx::raw_sql(sql).execute(&w.owner).await.unwrap();
    }
}

async fn fixture(server: &TempPostgres) -> Fx {
    let w = World::new(server).await;
    rls(&w).await;
    let (founder_a, _) = w.person("founder-a").await;
    let (founder_b, owner_b) = w.person("founder-b").await;
    let (founder_c, _) = w.person("founder-c").await;
    w.workspace(A, &founder_a).await;
    w.workspace(B, &founder_b).await;
    w.workspace(C, &founder_c).await;
    w.member(B, &founder_b, "owner").await;
    let (_, owner) = w.staff_member(A, "owner", "owner").await;
    let (_, admin) = w.staff_member(A, "admin", "admin").await;
    let (_, teacher) = w.staff_member(A, "t1", "teacher").await;
    let (_, other_teacher) = w.staff_member(A, "t2", "teacher").await;
    let (_, staff) = w.staff_member(A, "staff", "staff").await;
    let (_, solo) = w.staff_member(C, "solo", "owner").await;
    let maths = subject(&w, A, 1, "Mathematics").await;
    let solo_subject = subject(&w, C, 2, "Art").await;
    Fx {
        w,
        owner,
        admin,
        teacher,
        other_teacher,
        staff,
        owner_b,
        solo,
        maths,
        solo_subject,
    }
}

fn detail(r: &Reply) -> String {
    r.body["detail"].as_str().unwrap_or_default().to_owned()
}

fn fields(stem: &str, over: Value) -> Value {
    let mut body = json!({
        "stem": stem, "explanation": "", "difficulty": "easy", "tags": ["algebra"], "marks": 1,
        "options": [{"text": "A", "correct": true}, {"text": "B", "correct": false}, {"text": "C", "correct": false}],
    });
    for (k, v) in over.as_object().unwrap() {
        body[k] = v.clone();
    }
    body
}

async fn create(f: &Fx, cookie: &str, stem: &str, over: Value) -> Reply {
    let mut body = fields(stem, over);
    body["subjectId"] = json!(f.maths);
    f.w.post("/v1/questions", cookie, &body).await
}

fn qid(r: &Reply) -> String {
    r.body["question"]["id"].as_str().unwrap().to_owned()
}

async fn act(f: &Fx, cookie: &str, id: &str, action: &str) -> Reply {
    f.w.post(&format!("/v1/questions/{id}/{action}"), cookie, &json!({}))
        .await
}

/// Written by a teacher, approved by the administrator.
async fn approved(f: &Fx, stem: &str, over: Value) -> String {
    let made = create(f, &f.teacher, stem, over).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let id = qid(&made);
    assert_eq!(
        act(f, &f.teacher, &id, "submit").await.status,
        StatusCode::OK
    );
    let done = act(f, &f.admin, &id, "approve").await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    id
}

async fn bank(f: &Fx) {
    for n in [1, 2, 3] {
        approved(f, &format!("Algebra {n}"), json!({"tags": ["algebra"]})).await;
    }
    approved(
        f,
        "Geometry 1",
        json!({"tags": ["geometry"], "difficulty": "medium"}),
    )
    .await;
}

fn rules() -> Value {
    json!([{"tag": "algebra", "difficulty": "easy", "count": 2}, {"tag": "geometry", "difficulty": null, "count": 1}])
}

async fn blueprint(f: &Fx, cookie: &str, name: &str, rules: Value) -> Reply {
    f.w.post(
        "/v1/question-blueprints",
        cookie,
        &json!({"subjectId": f.maths, "name": name, "rules": rules}),
    )
    .await
}

fn bid(r: &Reply) -> String {
    r.body["blueprint"]["id"].as_str().unwrap().to_owned()
}

async fn approve_blueprint(f: &Fx, id: &str) -> Reply {
    f.w.post(
        &format!("/v1/question-blueprints/{id}/approve"),
        &f.admin,
        &json!({}),
    )
    .await
}

async fn draw(f: &Fx, cookie: &str, id: &str, body: Value) -> Reply {
    f.w.post(
        &format!("/v1/question-blueprints/{id}/papers"),
        cookie,
        &body,
    )
    .await
}

fn stems(r: &Reply) -> Vec<String> {
    let mut stems: Vec<String> = r.body["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["latest"]["stem"].as_str().unwrap().to_owned())
        .collect();
    stems.sort();
    stems
}

async fn from_draft_to_approved(f: &Fx) {
    let half = create(
        f,
        &f.teacher,
        "Half written",
        json!({"options": [{"text": "only one", "correct": true}]}),
    )
    .await;
    assert_eq!(half.status, StatusCode::CREATED, "{}", half.body);
    let id = qid(&half);
    assert_eq!(
        half.body["question"]["latest"],
        json!({"version": 1, "status": "draft", "stem": "Half written"})
    );
    let refused = act(f, &f.teacher, &id, "submit").await;
    assert_eq!(
        (refused.status, detail(&refused)),
        (
            StatusCode::BAD_REQUEST,
            "Give between 2 and 6 choices.".into()
        )
    );

    let put = |cookie: &str, id: &str, body: Value| {
        let (cookie, id) = (cookie.to_owned(), id.to_owned());
        async move { academics::put(&f.w, &format!("/v1/questions/{id}/draft"), &cookie, &body).await }
    };
    assert_eq!(
        put(&f.teacher, &id, fields("What is 2 + 2?", json!({})))
            .await
            .status,
        StatusCode::OK
    );
    let sent = act(f, &f.teacher, &id, "submit").await;
    assert_eq!(sent.body["question"]["latest"]["status"], "in-review");
    assert_eq!(sent.body["question"]["approvedVersion"], Value::Null);
    let locked = put(&f.teacher, &id, fields("Changed", json!({}))).await;
    assert_eq!(
        (locked.status, detail(&locked)),
        (
            StatusCode::CONFLICT,
            "This question is waiting for review. Ask for it to be returned first.".into()
        )
    );
    assert_eq!(
        act(f, &f.teacher, &id, "submit").await.body["detail"],
        "This version is already waiting for review."
    );
    assert_eq!(
        act(f, &f.teacher, &id, "approve").await.status,
        StatusCode::FORBIDDEN,
        "teachers do not oversee the bank"
    );

    let done = act(f, &f.admin, &id, "approve").await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    let q = &done.body["question"];
    assert_eq!(q["approvedVersion"], 1);
    assert_eq!(
        (
            q["versions"][0]["status"].clone(),
            q["versions"][0]["reviewedByName"].clone()
        ),
        (json!("approved"), json!("Person admin"))
    );
    let kinds: Vec<_> = q["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kinds, ["created", "submitted", "approved"]);
    assert_eq!(
        act(f, &f.admin, &id, "approve").await.body["detail"],
        "There is nothing waiting: write a new version first."
    );

    let maker = create(f, &f.admin, "Q", json!({})).await;
    let m = qid(&maker);
    act(f, &f.admin, &m, "submit").await;
    let own = act(f, &f.admin, &m, "approve").await;
    assert_eq!(
        (own.status, detail(&own)),
        (
            StatusCode::FORBIDDEN,
            "Another person must approve this; the one who wrote it cannot.".into()
        )
    );
    assert_eq!(
        act(f, &f.owner, &m, "approve").await.body["question"]["approvedVersion"],
        1,
        "a founder is another approver"
    );

    let solo =
        f.w.post("/v1/questions", &f.solo, &{
            let mut b = fields("Q", json!({}));
            b["subjectId"] = json!(f.solo_subject);
            b
        })
        .await;
    let s = qid(&solo);
    act(f, &f.solo, &s, "submit").await;
    let self_approved = act(f, &f.solo, &s, "approve").await;
    assert_eq!(
        self_approved.status,
        StatusCode::OK,
        "{}",
        self_approved.body
    );
    assert_eq!(
        self_approved.body["question"]["versions"][0]["selfApproved"],
        true
    );
    let last = self_approved.body["question"]["events"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert!(last["note"].as_str().unwrap().contains("founder"), "{last}");

    let by_founder = create(f, &f.owner, "Q by the founder", json!({})).await;
    let fo = qid(&by_founder);
    act(f, &f.owner, &fo, "submit").await;
    assert_eq!(
        act(f, &f.owner, &fo, "approve").await.status,
        StatusCode::FORBIDDEN,
        "once another person holds the right"
    );
    assert_eq!(
        act(f, &f.admin, &fo, "approve").await.status,
        StatusCode::OK
    );
}

async fn send_back_and_revise(f: &Fx) {
    let q = qid(&create(f, &f.teacher, "Q", json!({})).await);
    act(f, &f.teacher, &q, "submit").await;
    let bad =
        f.w.post(
            &format!("/v1/questions/{q}/return"),
            &f.admin,
            &json!({"note": "  "}),
        )
        .await;
    assert_eq!(detail(&bad), "Say what needs to change.");
    assert_eq!(
        f.w.post(&format!("/v1/questions/{q}/return"), &f.admin, &json!({}))
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        f.w.post(
            &format!("/v1/questions/{q}/return"),
            &f.teacher,
            &json!({"note": "x"})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    let returned =
        f.w.post(
            &format!("/v1/questions/{q}/return"),
            &f.admin,
            &json!({"note": "Option B is also right."}),
        )
        .await;
    assert_eq!(returned.body["question"]["latest"]["status"], "draft");
    assert_eq!(
        returned.body["question"]["versions"][0]["reviewNote"],
        "Option B is also right."
    );
    let again =
        f.w.post(
            &format!("/v1/questions/{q}/return"),
            &f.admin,
            &json!({"note": "x"}),
        )
        .await;
    assert_eq!(detail(&again), "Only a version in review can be returned.");
    let rewritten = academics::put(
        &f.w,
        &format!("/v1/questions/{q}/draft"),
        &f.teacher,
        &fields("Q, clearer", json!({})),
    )
    .await;
    assert_eq!(
        rewritten.body["question"]["versions"][0]["reviewNote"], "",
        "a rewrite clears the note"
    );
    act(f, &f.teacher, &q, "submit").await;
    assert_eq!(
        act(f, &f.admin, &q, "approve").await.body["question"]["approvedVersion"],
        1
    );

    let first = approved(f, "Version one", json!({})).await;
    let revising = academics::put(
        &f.w,
        &format!("/v1/questions/{first}/draft"),
        &f.teacher,
        &fields("Version two", json!({})),
    )
    .await;
    let q = &revising.body["question"];
    assert_eq!(
        q["approvedVersion"], 1,
        "the approved version stays in force"
    );
    let pairs = |q: &Value| -> Vec<(i64, String)> {
        q["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| {
                (
                    v["version"].as_i64().unwrap(),
                    v["status"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    assert_eq!(
        pairs(q),
        [(2, "draft".to_owned()), (1, "approved".to_owned())]
    );
    act(f, &f.teacher, &first, "submit").await;
    let after = act(f, &f.admin, &first, "approve").await;
    assert_eq!(after.body["question"]["approvedVersion"], 2);
    assert_eq!(
        pairs(&after.body["question"]),
        [(2, "approved".to_owned()), (1, "superseded".to_owned())]
    );
    assert_eq!(after.body["question"]["versions"][1]["stem"], "Version one");

    let other = academics::put(
        &f.w,
        &format!("/v1/questions/{first}/draft"),
        &f.other_teacher,
        &fields("Hijack", json!({})),
    )
    .await;
    assert_eq!(
        other.status,
        StatusCode::OK,
        "no draft is open, so the next version starts"
    );
    let hijack = academics::put(
        &f.w,
        &format!("/v1/questions/{first}/draft"),
        &f.teacher,
        &fields("Hijack", json!({})),
    )
    .await;
    assert_eq!(
        (hijack.status, detail(&hijack)),
        (
            StatusCode::FORBIDDEN,
            "Only the one who is writing this draft, or those who oversee the bank, may change it."
                .into()
        )
    );
    let fixed = academics::put(
        &f.w,
        &format!("/v1/questions/{first}/draft"),
        &f.admin,
        &fields("Fixed by an overseer", json!({})),
    )
    .await;
    assert_eq!(fixed.status, StatusCode::OK);
    assert_eq!(
        f.w.delete(&format!("/v1/questions/{first}/draft"), &f.teacher)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    let discarded =
        f.w.delete(&format!("/v1/questions/{first}/draft"), &f.other_teacher)
            .await;
    assert_eq!(
        discarded.body,
        json!({"removed": false}),
        "the approved version stays"
    );
    let none =
        f.w.delete(&format!("/v1/questions/{first}/draft"), &f.other_teacher)
            .await;
    assert_eq!(
        (none.status, detail(&none)),
        (StatusCode::CONFLICT, "There is no draft to discard.".into())
    );
    let lone = qid(&create(f, &f.teacher, "Lone", json!({})).await);
    assert_eq!(
        f.w.delete(&format!("/v1/questions/{lone}/draft"), &f.teacher)
            .await
            .body,
        json!({"removed": true})
    );
    assert_eq!(
        f.w.get(&format!("/v1/questions/{lone}"), &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    let gone = qid(&create(f, &f.teacher, "Unwanted", json!({})).await);
    assert_eq!(
        f.w.delete(&format!("/v1/questions/{gone}"), &f.teacher)
            .await
            .status,
        StatusCode::FORBIDDEN,
        "only those who oversee remove"
    );
    assert_eq!(
        f.w.delete(&format!("/v1/questions/{gone}"), &f.admin)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        f.w.get(&format!("/v1/questions/{gone}"), &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let kept =
        f.w.delete(&format!("/v1/questions/{first}"), &f.admin)
            .await;
    assert_eq!(
        (kept.status, detail(&kept)),
        (
            StatusCode::CONFLICT,
            "This question has been approved, so it is kept. Retire it instead.".into()
        )
    );

    let old = approved(f, "Old", json!({})).await;
    assert_eq!(
        act(f, &f.admin, &old, "retire").await.body["question"]["status"],
        "retired"
    );
    assert_eq!(
        detail(&act(f, &f.admin, &old, "retire").await),
        "This question is already retired."
    );
    let retired = academics::put(
        &f.w,
        &format!("/v1/questions/{old}/draft"),
        &f.teacher,
        &fields("New", json!({})),
    )
    .await;
    assert_eq!(
        (retired.status, detail(&retired)),
        (
            StatusCode::CONFLICT,
            "This question is retired. Put it back in use to revise it.".into()
        )
    );
    assert_eq!(
        act(f, &f.admin, &old, "reinstate").await.body["question"]["status"],
        "active"
    );
    assert_eq!(
        detail(&act(f, &f.admin, &old, "reinstate").await),
        "This question is already in use."
    );
    let back = academics::put(
        &f.w,
        &format!("/v1/questions/{old}/draft"),
        &f.teacher,
        &fields("New", json!({})),
    )
    .await;
    assert_eq!(
        back.body["question"]["latest"],
        json!({"version": 2, "status": "draft", "stem": "New"})
    );
    let kinds: Vec<_> = back.body["question"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        kinds,
        [
            "created",
            "submitted",
            "approved",
            "retired",
            "reinstated",
            "drafted"
        ]
    );
    assert_eq!(
        act(f, &f.teacher, &old, "retire").await.status,
        StatusCode::FORBIDDEN
    );
}

async fn races(f: &Fx) {
    let q = qid(&create(f, &f.teacher, "Q", json!({})).await);
    act(f, &f.teacher, &q, "submit").await;
    sqlx::raw_sql("create function slow_version() returns trigger language plpgsql as $$ begin perform pg_sleep(0.2); return new; end $$; create trigger slow_version before update on question_version for each row execute function slow_version();").execute(&f.w.owner).await.unwrap();
    let on = &q;
    let results = support::join_all(2, |i| async move {
        act(f, if i == 0 { &f.admin } else { &f.owner }, on, "approve").await
    })
    .await;
    let won = results
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    assert_eq!(
        (
            won,
            results
                .iter()
                .filter(|r| r.status == StatusCode::CONFLICT)
                .count()
        ),
        (1, 1),
        "one approves, the other is told it is done"
    );
    assert_eq!(f.w.count(&format!("select count(*) from question_version where question_id = '{q}' and status = 'approved'")).await, 1);
    sqlx::raw_sql("drop trigger slow_version on question_version")
        .execute(&f.w.owner)
        .await
        .unwrap();

    let approved_id = q;
    sqlx::raw_sql("create function slow_insert() returns trigger language plpgsql as $$ begin perform pg_sleep(0.2); return new; end $$; create trigger slow_insert before insert on question_version for each row execute function slow_insert();").execute(&f.w.owner).await.unwrap();
    let drafts = support::join_all(4, |i| {
        let approved_id = approved_id.clone();
        async move {
            academics::put(
                &f.w,
                &format!("/v1/questions/{approved_id}/draft"),
                &f.admin,
                &fields(&format!("Draft {i}"), json!({})),
            )
            .await
        }
    })
    .await;
    assert!(
        drafts.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        drafts.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from question_version where question_id = '{approved_id}'"
        ))
        .await,
        2,
        "four people saving at once start one draft, not four"
    );
    let duplicate = sqlx::query("insert into question_version (id, workspace_id, question_id, version, status, created_by_name) select 'dup', workspace_id, question_id, 99, 'draft', 'x' from question_version where question_id = $1 limit 1").bind(&approved_id).execute(&f.w.owner).await;
    assert!(duplicate.is_err(), "the database allows one open version");
}

async fn finding_questions(f: &Fx) {
    approved(
        f,
        "Solve for x",
        json!({"tags": ["algebra"], "difficulty": "hard"}),
    )
    .await;
    approved(
        f,
        "Area of a circle",
        json!({"tags": ["geometry"], "difficulty": "easy"}),
    )
    .await;
    let waiting = qid(&create(f, &f.teacher, "Waiting one", json!({"tags": ["Algebra"]})).await);
    act(f, &f.teacher, &waiting, "submit").await;
    let list = |q: &str| {
        let q = q.to_owned();
        async move { f.w.get(&format!("/v1/questions{q}"), &f.admin).await }
    };
    assert_eq!(
        stems(&list("?tag=algebra").await),
        ["Solve for x", "Waiting one"]
    );
    assert_eq!(stems(&list("?difficulty=hard").await), ["Solve for x"]);
    assert_eq!(stems(&list("?q=circle").await), ["Area of a circle"]);
    assert_eq!(stems(&list("?show=review").await), ["Waiting one"]);
    assert_eq!(stems(&list("?q=%25").await), Vec::<String>::new());
    assert_eq!(
        stems(&list("?show=mine").await),
        Vec::<String>::new(),
        "the administrator wrote none of them"
    );
    let mine = f.w.get("/v1/questions?show=mine", &f.teacher).await;
    assert_eq!(stems(&mine).len(), 3);
    assert_eq!(list("?status=retired").await.body["total"], 0);
    assert_eq!(
        list("?show=weird").await.body["detail"],
        "show must be one of the following values: review, mine"
    );
    assert_eq!(
        list("?subjectId=nope").await.body["detail"],
        "Choose {a subject}."
    );
    assert_eq!(
        list(&format!("?subjectId={}", f.maths)).await.body["total"],
        3
    );
    assert_eq!(
        list(&format!("?subjectId={}", academics::uid(9)))
            .await
            .body["total"],
        0
    );

    let drafting = create(f, &f.teacher, "Drafting", json!({})).await;
    let gone = approved(f, "Gone", json!({})).await;
    act(f, &f.admin, &gone, "retire").await;
    create(f, &f.teacher, "Another draft", json!({})).await;
    let one = list("?limit=2&offset=0").await;
    let two = list("?limit=2&offset=2").await;
    let three = list("?limit=2&offset=4").await;
    let lens: Vec<_> = [&one, &two, &three]
        .iter()
        .map(|p| p.body["questions"].as_array().unwrap().len())
        .collect();
    assert_eq!(lens, [2, 2, 2]);
    let four = list("?limit=2&offset=6").await;
    assert_eq!(four.body["questions"].as_array().unwrap().len(), 0);
    assert_eq!(one.body["total"], 6);
    let mut ids: Vec<String> = [&one, &two, &three]
        .iter()
        .flat_map(|p| {
            p.body["questions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| q["id"].as_str().unwrap().to_owned())
        })
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 6, "paging neither repeats nor loses a question");
    assert!(ids.contains(&qid(&drafting)));
    assert_eq!(
        one.body["counts"],
        json!({"approved": 2, "inReview": 1, "drafts": 2, "retired": 1})
    );
    let review = list("?show=review&limit=1").await;
    assert_eq!(
        (review.body["total"].clone(), review.body["counts"].clone()),
        (json!(1), one.body["counts"].clone())
    );
    assert_eq!(
        list("?limit=0").await.body["detail"],
        "limit must not be less than 1"
    );

    let tags = f.w.get("/v1/questions/tags", &f.admin).await;
    assert_eq!(
        tags.body["tags"],
        json!([
            {"tag": "algebra", "questions": 5, "ready": 1},
            {"tag": "geometry", "questions": 1, "ready": 1},
        ]),
        "{}",
        tags.body
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/questions/tags?subjectId={}", academics::uid(9)),
            &f.admin
        )
        .await
        .body["tags"],
        json!([])
    );
    assert_eq!(
        f.w.get("/v1/questions/tags", &f.owner_b).await.body["tags"],
        json!([])
    );
}

async fn viewers_and_keys(f: &Fx) {
    let q = approved(f, "Which?", json!({})).await;
    assert_eq!(
        f.w.get(&format!("/v1/questions/{q}"), &f.staff)
            .await
            .status,
        StatusCode::FORBIDDEN,
        "roles that do not write papers do not read the bank"
    );
    let written = f.w.get(&format!("/v1/questions/{q}"), &f.teacher).await;
    let options = written.body["question"]["versions"][0]["options"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(options.iter().filter(|o| o["correct"] == true).count(), 1);

    let created = qid(&create(f, &f.teacher, "Mine", json!({})).await);
    let view = |cookie: &str| {
        let cookie = cookie.to_owned();
        let created = created.clone();
        async move {
            let v =
                f.w.get(&format!("/v1/questions/{created}"), &cookie)
                    .await
                    .body["question"]["versions"][0]
                    .clone();
            (v["ownWork"].clone(), v["mayChange"].clone())
        }
    };
    assert_eq!(view(&f.teacher).await, (json!(true), json!(true)));
    assert_eq!(view(&f.other_teacher).await, (json!(false), json!(false)));
    assert_eq!(view(&f.admin).await, (json!(false), json!(true)));
    act(f, &f.teacher, &created, "submit").await;
    assert_eq!(view(&f.admin).await.0, json!(false));

    let same = fields(
        "Same ids",
        json!({"options": [{"id": "3f2c1a9e-0000-4000-8000-000000000001", "text": "A", "correct": true}, {"id": "3f2c1a9e-0000-4000-8000-000000000001", "text": "B", "correct": false}]}),
    );
    let mut body = same;
    body["subjectId"] = json!(f.maths);
    let dup = f.w.post("/v1/questions", &f.teacher, &body).await;
    assert_eq!(
        (dup.status, detail(&dup)),
        (
            StatusCode::BAD_REQUEST,
            "Two choices cannot share one id.".into()
        )
    );
    assert_eq!(
        f.w.count("select count(*) from question_version where stem = 'Same ids'")
            .await,
        0,
        "nothing was left behind"
    );
    let unknown_subject =
        f.w.post("/v1/questions", &f.teacher, &{
            let mut b = fields("x", json!({}));
            b["subjectId"] = json!(academics::uid(404));
            b
        })
        .await;
    assert_eq!(
        (unknown_subject.status, detail(&unknown_subject)),
        (
            StatusCode::NOT_FOUND,
            "That {subject} was not found.".into()
        )
    );
    let invalid =
        f.w.post(
            "/v1/questions",
            &f.teacher,
            &json!({"subjectId": f.maths, "stem": "x"}),
        )
        .await;
    assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
    let id_options =
        f.w.get(&format!("/v1/questions/{created}"), &f.teacher)
            .await
            .body["question"]["versions"][0]["options"]
            .clone();
    assert!(
        id_options
            .as_array()
            .unwrap()
            .iter()
            .all(|o| o["id"].as_str().is_some_and(|i| i.len() == 36)),
        "new choices get ids of their own"
    );
}

async fn tenants_never_meet(f: &Fx) {
    let q = approved(f, "Private", json!({})).await;
    let bp = bid(&blueprint(
        f,
        &f.teacher,
        "Test",
        json!([{"tag": null, "difficulty": null, "count": 1}]),
    )
    .await);
    let bare = f.w.without_rls();
    for w in [&f.w, &bare] {
        for (method, path, body) in [
            ("GET", format!("/v1/questions/{q}"), None),
            (
                "POST",
                format!("/v1/questions/{q}/approve"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/questions/{q}/return"),
                Some(json!({"note": "x"})),
            ),
            ("POST", format!("/v1/questions/{q}/retire"), Some(json!({}))),
            (
                "POST",
                format!("/v1/questions/{q}/reinstate"),
                Some(json!({})),
            ),
            ("POST", format!("/v1/questions/{q}/submit"), Some(json!({}))),
            (
                "PUT",
                format!("/v1/questions/{q}/draft"),
                Some(fields("x", json!({}))),
            ),
            ("DELETE", format!("/v1/questions/{q}/draft"), None),
            ("DELETE", format!("/v1/questions/{q}"), None),
            ("GET", format!("/v1/question-blueprints/{bp}"), None),
            ("GET", format!("/v1/question-blueprints/{bp}/papers"), None),
            (
                "GET",
                format!("/v1/question-blueprints/{bp}/exam-papers"),
                None,
            ),
            (
                "PUT",
                format!("/v1/question-blueprints/{bp}"),
                Some(json!({"name": "x", "rules": []})),
            ),
            (
                "POST",
                format!("/v1/question-blueprints/{bp}/approve"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/question-blueprints/{bp}/retire"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/question-blueprints/{bp}/copy"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/question-blueprints/{bp}/papers"),
                Some(json!({"name": "P"})),
            ),
            ("DELETE", format!("/v1/question-blueprints/{bp}"), None),
            (
                "GET",
                format!("/v1/question-blueprints/papers/{}", academics::uid(5)),
                None,
            ),
        ] {
            let r = send(w, method, &path, &f.owner_b, body.as_ref()).await;
            assert_eq!(
                r.status,
                StatusCode::NOT_FOUND,
                "{method} {path}: {}",
                r.body
            );
        }
        assert_eq!(
            send(w, "GET", "/v1/questions", &f.owner_b, None).await.body["total"],
            0
        );
        assert_eq!(
            send(w, "GET", "/v1/question-blueprints", &f.owner_b, None)
                .await
                .body["blueprints"],
            json!([])
        );
        assert_eq!(
            send(w, "GET", "/v1/question-blueprints/papers", &f.owner_b, None)
                .await
                .body["total"],
            0
        );
    }
    let theirs =
        f.w.post("/v1/questions", &f.owner_b, &{
            let mut b = fields("x", json!({}));
            b["subjectId"] = json!(f.maths);
            b
        })
        .await;
    assert_eq!(
        theirs.status,
        StatusCode::NOT_FOUND,
        "another institution's subject"
    );
}

async fn blueprints_and_drawn_papers(f: &Fx) {
    bank(f).await;
    let made = blueprint(f, &f.teacher, "Term test", rules()).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let id = bid(&made);
    let bp = &made.body["blueprint"];
    assert_eq!(
        (
            bp["status"].clone(),
            bp["questions"].clone(),
            bp["drawable"].clone()
        ),
        (json!("draft"), json!(3), json!(true))
    );
    assert_eq!(
        bp["rules"][0],
        json!({"tag": "algebra", "difficulty": "easy", "count": 2, "available": 3})
    );
    assert_eq!(bp["rules"][1]["available"], 1);
    assert_eq!(
        (bp["ownWork"].clone(), bp["mayChange"].clone()),
        (json!(true), json!(true))
    );
    let early = draw(f, &f.teacher, &id, json!({"name": "Paper 1"})).await;
    assert_eq!(
        (early.status, detail(&early)),
        (
            StatusCode::CONFLICT,
            "Papers are drawn from an approved blueprint.".into()
        )
    );
    let own =
        f.w.post(
            &format!("/v1/question-blueprints/{id}/approve"),
            &f.teacher,
            &json!({}),
        )
        .await;
    assert_eq!(
        own.status,
        StatusCode::FORBIDDEN,
        "teachers do not oversee the bank"
    );
    assert_eq!(
        approve_blueprint(f, &id).await.body["blueprint"]["status"],
        "approved"
    );
    assert_eq!(
        detail(&approve_blueprint(f, &id).await),
        "Only a draft blueprint can be approved."
    );
    let frozen = academics::put(
        &f.w,
        &format!("/v1/question-blueprints/{id}"),
        &f.teacher,
        &json!({"name": "Changed", "rules": rules()}),
    )
    .await;
    assert_eq!(
        (frozen.status, detail(&frozen)),
        (
            StatusCode::CONFLICT,
            "An approved blueprint does not change. Make a copy to change it.".into()
        )
    );

    let first = draw(f, &f.teacher, &id, json!({"name": "A", "seed": "term-1"})).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let again = draw(f, &f.teacher, &id, json!({"name": "B", "seed": "term-1"})).await;
    let versions = |r: &Reply| -> Vec<String> {
        r.body["paper"]["questions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| q["versionId"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        versions(&first),
        versions(&again),
        "the same seed draws the same paper"
    );
    let paper = &first.body["paper"];
    assert_eq!(paper["questions"].as_array().unwrap().len(), 3);
    assert!(
        paper["questions"]
            .as_array()
            .unwrap()
            .iter()
            .take(2)
            .all(|q| q["difficulty"] == "easy")
    );
    assert_eq!(
        (
            paper["totalMarks"].clone(),
            paper["questionCount"].clone(),
            paper["subjectName"].clone(),
            paper["seed"].clone()
        ),
        (json!(3), json!(3), json!("Mathematics"), json!("term-1"))
    );
    assert!(paper["institution"]["name"].is_string());
    assert!(
        paper["questions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|q| q["options"]
                .as_array()
                .unwrap()
                .iter()
                .all(|o| o.get("correct").is_none())),
        "no answer key unless asked for"
    );
    let auto = draw(f, &f.teacher, &id, json!({"name": "C"})).await;
    assert_eq!(
        auto.body["paper"]["seed"].as_str().unwrap().len(),
        8,
        "a seed is made when none is given"
    );

    // Revising a drawn question changes the bank, never the paper that was already drawn.
    let drawn = paper["questions"][0].clone();
    let qid = drawn["questionId"].as_str().unwrap();
    academics::put(
        &f.w,
        &format!("/v1/questions/{qid}/draft"),
        &f.teacher,
        &fields("Rewritten completely", json!({})),
    )
    .await;
    act(f, &f.teacher, qid, "submit").await;
    act(f, &f.admin, qid, "approve").await;
    let paper_id = paper["id"].as_str().unwrap();
    let reread =
        f.w.get(
            &format!("/v1/question-blueprints/papers/{paper_id}"),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            reread.body["paper"]["questions"][0]["versionId"].clone(),
            reread.body["paper"]["questions"][0]["stem"].clone(),
            reread.body["paper"]["questions"][0]["version"].clone()
        ),
        (drawn["versionId"].clone(), drawn["stem"].clone(), json!(1))
    );
    let detail_of = f.w.get(&format!("/v1/questions/{qid}"), &f.admin).await;
    let q = &detail_of.body["question"];
    let mut expected: Vec<String> = [(&first, "A"), (&again, "B"), (&auto, "C")]
        .iter()
        .filter(|(r, _)| versions(r).contains(&drawn["versionId"].as_str().unwrap().to_owned()))
        .map(|(_, name)| format!("{name}|Term test|1"))
        .collect();
    expected.sort();
    assert!(expected.len() >= 2, "the same seed drew it twice");
    assert_eq!(
        (q["approvedVersion"].clone(), q["uses"].clone()),
        (json!(2), json!(expected.len()))
    );
    let mut used: Vec<String> = q["usedIn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| {
            format!(
                "{}|{}|{}",
                u["drawName"].as_str().unwrap(),
                u["blueprintName"].as_str().unwrap(),
                u["version"]
            )
        })
        .collect();
    used.sort();
    assert_eq!(used, expected);
    assert_eq!(
        q["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "drawn")
            .count(),
        expected.len()
    );

    let keyed =
        f.w.get(
            &format!("/v1/question-blueprints/papers/{paper_id}?key=true"),
            &f.teacher,
        )
        .await;
    assert!(
        keyed.body["paper"]["questions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|q| q["options"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|o| o["correct"] == true)
                .count()
                == 1)
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/question-blueprints/papers/{paper_id}?key=false"),
            &f.teacher
        )
        .await
        .status,
        StatusCode::BAD_REQUEST
    );
    let listed =
        f.w.get(&format!("/v1/question-blueprints/{id}/papers"), &f.teacher)
            .await;
    assert!(!listed.body.to_string().contains("\"correct\""));
    assert_eq!(listed.body["total"], 3);
    let all =
        f.w.get("/v1/question-blueprints/papers?limit=1", &f.admin)
            .await;
    assert_eq!(
        (
            all.body["total"].clone(),
            all.body["papers"].as_array().unwrap().len()
        ),
        (json!(3), 1)
    );
    assert_eq!(
        f.w.get(
            &format!(
                "/v1/question-blueprints/papers?subjectId={}",
                academics::uid(9)
            ),
            &f.admin
        )
        .await
        .body["total"],
        0
    );

    let copy =
        f.w.post(
            &format!("/v1/question-blueprints/{id}/copy"),
            &f.teacher,
            &json!({}),
        )
        .await;
    assert_eq!(
        (
            copy.status,
            copy.body["blueprint"]["name"].clone(),
            copy.body["blueprint"]["status"].clone()
        ),
        (StatusCode::OK, json!("Term test (copy)"), json!("draft"))
    );
    let copy2 =
        f.w.post(
            &format!("/v1/question-blueprints/{id}/copy"),
            &f.teacher,
            &json!({}),
        )
        .await;
    assert_eq!(copy2.body["blueprint"]["name"], "Term test (copy 2)");
    let removed =
        f.w.delete(&format!("/v1/question-blueprints/{id}"), &f.teacher)
            .await;
    assert_eq!(
        (removed.status, detail(&removed)),
        (
            StatusCode::CONFLICT,
            "Only a draft blueprint can be removed. Retire an approved one instead.".into()
        )
    );
    assert_eq!(
        f.w.delete(
            &format!("/v1/question-blueprints/{}", bid(&copy)),
            &f.other_teacher
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        f.w.delete(
            &format!("/v1/question-blueprints/{}", bid(&copy)),
            &f.teacher
        )
        .await
        .status,
        StatusCode::NO_CONTENT
    );
    let edited = academics::put(&f.w, &format!("/v1/question-blueprints/{}", bid(&copy2)), &f.admin, &json!({"name": "Term test v2", "rules": [{"tag": " ALGEBRA ", "difficulty": "easy", "count": 1}]})).await;
    assert_eq!(edited.status, StatusCode::OK, "{}", edited.body);
    assert_eq!(
        edited.body["blueprint"]["rules"][0]["tag"], "algebra",
        "tags are kept in their normal form"
    );
    assert_eq!(
        f.w.post(
            &format!("/v1/question-blueprints/{id}/retire"),
            &f.teacher,
            &json!({})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        f.w.post(
            &format!("/v1/question-blueprints/{id}/retire"),
            &f.admin,
            &json!({})
        )
        .await
        .body["blueprint"]["status"],
        "retired"
    );
    assert_eq!(
        detail(
            &f.w.post(
                &format!("/v1/question-blueprints/{id}/retire"),
                &f.admin,
                &json!({})
            )
            .await
        ),
        "Only an approved blueprint can be retired."
    );
    assert_eq!(
        draw(f, &f.teacher, &id, json!({"name": "P"})).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        f.w.get("/v1/question-blueprints?subjectId=nope", &f.admin)
            .await
            .body["detail"],
        "Choose {a subject}."
    );
    let names: Vec<String> =
        f.w.get(
            &format!("/v1/question-blueprints?subjectId={}", f.maths),
            &f.admin,
        )
        .await
        .body["blueprints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["name"].as_str().unwrap().to_owned())
            .collect();
    assert_eq!(names, ["Term test", "Term test v2"]);
}

async fn blueprint_edges(f: &Fx) {
    bank(f).await;
    let dupe = blueprint(f, &f.teacher, "Same", rules()).await;
    assert_eq!(dupe.status, StatusCode::CREATED);
    let second = blueprint(f, &f.teacher, "same", rules()).await;
    assert_eq!(
        (second.status, detail(&second)),
        (
            StatusCode::CONFLICT,
            "A blueprint with that name already exists for this {subject}.".into()
        )
    );
    assert_eq!(
        blueprint(f, &f.admin, "Empty", json!([])).await.status,
        StatusCode::CREATED,
        "a draft may be unfinished"
    );
    let empty = bid(&blueprint(f, &f.admin, "Empty too", json!([])).await);
    assert_eq!(
        f.w.post(
            &format!("/v1/question-blueprints/{empty}/approve"),
            &f.owner,
            &json!({})
        )
        .await
        .body["detail"],
        "Add at least one rule."
    );
    let mine = bid(&blueprint(f, &f.admin, "Mine", rules()).await);
    let own =
        f.w.post(
            &format!("/v1/question-blueprints/{mine}/approve"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (own.status, detail(&own)),
        (
            StatusCode::FORBIDDEN,
            "Another person must approve this; the one who wrote it cannot.".into()
        )
    );
    let mine_view = |cookie: &str| {
        let (cookie, mine) = (cookie.to_owned(), mine.clone());
        async move {
            let b =
                f.w.get(&format!("/v1/question-blueprints/{mine}"), &cookie)
                    .await
                    .body["blueprint"]
                    .clone();
            (b["ownWork"].clone(), b["mayChange"].clone())
        }
    };
    assert_eq!(mine_view(&f.admin).await, (json!(true), json!(true)));
    assert_eq!(mine_view(&f.teacher).await, (json!(false), json!(false)));
    assert_eq!(mine_view(&f.owner).await, (json!(false), json!(true)));
    let other = academics::put(
        &f.w,
        &format!("/v1/question-blueprints/{mine}"),
        &f.teacher,
        &json!({"name": "Hijack", "rules": rules()}),
    )
    .await;
    assert_eq!(other.status, StatusCode::FORBIDDEN);
    assert_eq!(
        blueprint(
            f,
            &f.teacher,
            "Bad",
            json!([{"tag": null, "difficulty": null, "count": 0}])
        )
        .await
        .body["detail"],
        "Each rule draws at least one question."
    );
    assert_eq!(
        f.w.post(
            "/v1/question-blueprints",
            &f.teacher,
            &json!({"subjectId": academics::uid(9), "name": "x", "rules": []})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    let short = bid(&blueprint(
        f,
        &f.teacher,
        "Too many",
        json!([{"tag": "algebra", "difficulty": null, "count": 9}]),
    )
    .await);
    approve_blueprint(f, &short).await;
    let refused = draw(f, &f.teacher, &short, json!({"name": "P"})).await;
    assert_eq!(
        (refused.status, detail(&refused)),
        (
            StatusCode::CONFLICT,
            "Rule 1 asks for 9 questions but only 3 are approved.".into()
        )
    );
    assert_eq!(
        f.w.get(&format!("/v1/question-blueprints/{short}/papers"), &f.admin)
            .await
            .body["papers"],
        json!([])
    );
    assert_eq!(
        f.w.get(&format!("/v1/question-blueprints/{short}"), &f.admin)
            .await
            .body["blueprint"]["drawable"],
        false
    );
    assert_eq!(
        draw(f, &f.teacher, &short, json!({"name": ""})).await.body["detail"],
        "Name the paper."
    );
    assert_eq!(
        draw(
            f,
            &f.teacher,
            &short,
            json!({"name": "P", "paperId": academics::uid(8)})
        )
        .await
        .status,
        StatusCode::NOT_FOUND,
        "the paper is checked before the rules are drawn"
    );
}

async fn the_pool_and_competing_rules(f: &Fx) {
    let kept = approved(f, "Kept", json!({"tags": ["x"]})).await;
    let retired = approved(f, "Retired", json!({"tags": ["x"]})).await;
    act(f, &f.admin, &retired, "retire").await;
    create(f, &f.teacher, "Draft only", json!({"tags": ["x"]})).await;
    let waiting = qid(&create(f, &f.teacher, "Waiting", json!({"tags": ["x"]})).await);
    act(f, &f.teacher, &waiting, "submit").await;
    let id = bid(&blueprint(
        f,
        &f.teacher,
        "Pool",
        json!([{"tag": "x", "difficulty": null, "count": 1}]),
    )
    .await);
    let read =
        f.w.get(&format!("/v1/question-blueprints/{id}"), &f.admin)
            .await;
    assert_eq!(read.body["blueprint"]["rules"][0]["available"], 1);
    approve_blueprint(f, &id).await;
    let paper = draw(f, &f.teacher, &id, json!({"name": "P"})).await;
    assert_eq!(
        paper.body["paper"]["questions"][0]["questionId"], kept,
        "only approved questions in use"
    );
    act(f, &f.admin, &retired, "reinstate").await;
    assert_eq!(
        f.w.get(&format!("/v1/question-blueprints/{id}"), &f.admin)
            .await
            .body["blueprint"]["rules"][0]["available"],
        2
    );

    let rare = approved(f, "Rare one", json!({"tags": ["rare"]})).await;
    let common = approved(f, "Common one", json!({"tags": ["common"]})).await;
    let compete = bid(&blueprint(f, &f.teacher, "Compete", json!([{"tag": "rare", "difficulty": null, "count": 1}, {"tag": "rare", "difficulty": null, "count": 1}])).await);
    assert_eq!(
        f.w.get(&format!("/v1/question-blueprints/{compete}"), &f.admin)
            .await
            .body["blueprint"]["drawable"],
        false,
        "one rare question cannot fill two rules"
    );
    let competing = bid(&blueprint(f, &f.teacher, "Competing", json!([{"tag": null, "difficulty": null, "count": 1}, {"tag": "rare", "difficulty": null, "count": 1}])).await);
    assert_eq!(
        f.w.get(&format!("/v1/question-blueprints/{competing}"), &f.admin)
            .await
            .body["blueprint"]["drawable"],
        true
    );
    approve_blueprint(f, &competing).await;
    for seed in ["a", "b", "c", "d", "e", "f"] {
        let drawn = draw(
            f,
            &f.teacher,
            &competing,
            json!({"name": format!("P {seed}"), "seed": seed}),
        )
        .await;
        let ids: Vec<_> = drawn.body["paper"]["questions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| q["questionId"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(ids.len(), 2, "seed {seed}: {}", drawn.body);
        assert!(
            ids.contains(&rare),
            "the rare question goes where it is needed"
        );
        assert_ne!(ids[0], ids[1]);
    }
    let _ = common;
}

async fn papers_made_for_an_exam(f: &Fx) {
    for n in [1, 2, 3] {
        approved(f, &format!("Q{n}"), json!({"tags": ["t"], "marks": 2})).await;
    }
    let id = bid(&blueprint(
        f,
        &f.teacher,
        "Sized",
        json!([{"tag": "t", "difficulty": null, "count": 3}]),
    )
    .await);
    approve_blueprint(f, &id).await;
    let class = academics::class(&f.w, A, 1, "Class 5", 0).await;
    let exam =
        f.w.post(
            "/v1/exams",
            &f.admin,
            &json!({"name": "Term 1", "classIds": [class], "subjectIds": [f.maths], "maxMarks": 6}),
        )
        .await;
    assert_eq!(exam.status, StatusCode::CREATED, "{}", exam.body);
    let exam_id = exam.body["exams"][0]["id"].as_str().unwrap().to_owned();
    let exam_paper = exam.body["exams"][0]["papers"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let choices =
        f.w.get(
            &format!("/v1/question-blueprints/{id}/exam-papers"),
            &f.teacher,
        )
        .await;
    assert_eq!(
        choices.body["papers"][0],
        json!({"paperId": exam_paper, "examId": exam_id, "examName": "Term 1", "className": "Class 5", "maxMarks": 6, "examDate": null, "drawn": 0})
    );
    let linked = draw(
        f,
        &f.teacher,
        &id,
        json!({"name": "Linked", "paperId": exam_paper}),
    )
    .await;
    assert_eq!(linked.status, StatusCode::CREATED, "{}", linked.body);
    draw(f, &f.teacher, &id, json!({"name": "Loose"})).await;
    assert_eq!(
        linked.body["paper"]["exam"],
        json!({"paperId": exam_paper, "examId": exam_id, "examName": "Term 1", "className": "Class 5", "maxMarks": 6, "examDate": null})
    );
    assert_eq!(
        (
            linked.body["paper"]["questionCount"].clone(),
            linked.body["paper"]["totalMarks"].clone()
        ),
        (json!(3), json!(6))
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/question-blueprints/{id}/exam-papers"),
            &f.teacher
        )
        .await
        .body["papers"][0]["drawn"],
        1
    );
    let listed =
        f.w.get(&format!("/v1/question-blueprints/{id}/papers"), &f.admin)
            .await;
    let mut names: Vec<_> = listed.body["papers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["Linked", "Loose"]);
    let loose = listed.body["papers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "Loose")
        .unwrap();
    assert_eq!(loose["exam"], Value::Null);
    let other = draw(
        f,
        &f.teacher,
        &id,
        json!({"name": "Wrong", "paperId": academics::uid(77)}),
    )
    .await;
    assert_eq!(
        (other.status, detail(&other)),
        (StatusCode::NOT_FOUND, "That paper was not found.".into())
    );
    let science = subject(&f.w, A, 3, "Science").await;
    let foreign =
        f.w.post(
            &format!("/v1/exams/{exam_id}/papers"),
            &f.admin,
            &json!({"subjectId": science}),
        )
        .await;
    let science_paper = foreign.body["exam"]["papers"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let wrong_subject = draw(
        f,
        &f.teacher,
        &id,
        json!({"name": "Wrong", "paperId": science_paper}),
    )
    .await;
    assert_eq!(
        (wrong_subject.status, detail(&wrong_subject)),
        (
            StatusCode::BAD_REQUEST,
            "That paper is for a different {subject}.".into()
        )
    );
    assert_eq!(f.w.count("select count(*) from paper_draw").await, 2);
    let gone =
        f.w.post("/v1/exams/delete", &f.admin, &json!({"ids": [exam_id]}))
            .await;
    assert_eq!(gone.body, json!({"deleted": 1}));
    assert_eq!(
        f.w.count("select count(*) from paper_draw where exam_paper_id is null")
            .await,
        2,
        "papers drawn for a deleted exam stay, unlinked"
    );
}

async fn a_failed_draw_leaves_nothing(f: &Fx) {
    bank(f).await;
    let id = bid(&blueprint(f, &f.teacher, "Term test", rules()).await);
    approve_blueprint(f, &id).await;
    academics::refuse_inserts(&f.w, "paper_draw_question").await;
    let failed = draw(f, &f.teacher, &id, json!({"name": "A"})).await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(f.w.count("select count(*) from paper_draw").await, 0);
    assert_eq!(
        f.w.count("select count(*) from question_event where kind = 'drawn'")
            .await,
        0
    );
    academics::allow_inserts(&f.w, "paper_draw_question").await;
    assert_eq!(
        draw(f, &f.teacher, &id, json!({"name": "A"})).await.status,
        StatusCode::CREATED
    );
}

async fn a_failed_write_changes_nothing(f: &Fx) {
    let id = approved(f, "Original", json!({})).await;
    let revised = academics::put(
        &f.w,
        &format!("/v1/questions/{id}/draft"),
        &f.teacher,
        &fields("Revised", json!({})),
    )
    .await;
    assert_eq!(revised.status, StatusCode::OK, "{}", revised.body);
    assert_eq!(
        act(f, &f.teacher, &id, "submit").await.status,
        StatusCode::OK
    );
    sqlx::raw_sql("create function refuse_event() returns trigger language plpgsql as $$ begin if new.kind in ('approved', 'retired') then raise exception 'forced'; end if; return new; end $$; create trigger refuse_event before insert on question_event for each row execute function refuse_event();").execute(&f.w.owner).await.unwrap();

    let failed = act(f, &f.admin, &id, "approve").await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    let versions: Vec<(i32, String)> = sqlx::query_as(
        "select version, status from question_version where question_id = $1 order by version",
    )
    .bind(&id)
    .fetch_all(&f.w.owner)
    .await
    .unwrap();
    assert_eq!(
        versions,
        [(1, "approved".to_owned()), (2, "in-review".to_owned())],
        "the version in force stays in force until the next is approved"
    );
    assert_eq!(
        f.w.count(&format!(
            "select approved_version from question where id = '{id}'"
        ))
        .await,
        1
    );

    let retired = act(f, &f.admin, &id, "retire").await;
    assert_eq!(retired.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from question where id = '{id}' and status = 'active'"
        ))
        .await,
        1,
        "a question whose retirement cannot be recorded is still in use"
    );
}

async fn copies_stop_at_twenty(f: &Fx) {
    let made = blueprint(f, &f.teacher, "Copy me", rules()).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let id = bid(&made);
    let mut names = Vec::new();
    for n in 1..=20 {
        let copy =
            f.w.post(
                &format!("/v1/question-blueprints/{id}/copy"),
                &f.teacher,
                &json!({}),
            )
            .await;
        assert_eq!(copy.status, StatusCode::OK, "copy {n}: {}", copy.body);
        names.push(copy.body["blueprint"]["name"].as_str().unwrap().to_owned());
    }
    assert_eq!(names[0], "Copy me (copy)");
    assert_eq!(names[1], "Copy me (copy 2)");
    assert_eq!(names[19], "Copy me (copy 20)");
    let one_too_many =
        f.w.post(
            &format!("/v1/question-blueprints/{id}/copy"),
            &f.teacher,
            &json!({}),
        )
        .await;
    assert_eq!(
        (one_too_many.status, detail(&one_too_many)),
        (
            StatusCode::CONFLICT,
            "Rename the copies you have before making another.".to_owned()
        )
    );
    assert_eq!(
        f.w.count("select count(*) from paper_blueprint where name like 'Copy me%'")
            .await,
        21,
        "the refused copy left nothing behind"
    );
}

/// Every route of the module in the route map asks who you are and what you may do.
async fn every_route_asks_who_you_are(f: &Fx) {
    let map: Value = serde_json::from_str(include_str!("../../route-map.json")).unwrap();
    let routes: Vec<&Value> = map["routes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["module"] == "questions")
        .collect();
    assert_eq!(routes.len(), 25, "the route map lists 25 routes");
    let id = academics::uid(1);
    let (_, parent) = f.w.staff_member(A, "route-parent", "guardian").await;
    let (_, nobody) = f.w.person("route-nobody").await;
    for route in routes {
        let (method, template) = (
            route["method"].as_str().unwrap(),
            route["path"].as_str().unwrap(),
        );
        let path = template.replace("{id}", &id).replace("{paperId}", &id);
        let body = (method != "GET").then(|| json!({}));
        let who = format!("{method} {path}");
        let anonymous = f.w.call(method, &path, None, &[], body.as_ref()).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED, "{who}");
        let guardian = send(&f.w, method, &path, &parent, body.as_ref()).await;
        assert_eq!(
            guardian.status,
            StatusCode::FORBIDDEN,
            "{who}: a parent is not staff"
        );
        let stranger = send(&f.w, method, &path, &nobody, body.as_ref()).await;
        assert_eq!(
            stranger.status,
            StatusCode::NOT_FOUND,
            "{who}: someone who works nowhere has no institution to ask"
        );
        let staff = send(&f.w, method, &path, &f.staff, body.as_ref()).await;
        assert_eq!(
            staff.status,
            StatusCode::FORBIDDEN,
            "{who}: staff hold no question permission"
        );
        let deletes = route["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p == "questions.delete");
        let teacher = send(&f.w, method, &path, &f.teacher, body.as_ref()).await;
        assert_eq!(
            teacher.status == StatusCode::FORBIDDEN,
            deletes,
            "{who}: a teacher may view and edit but not delete"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_question_bank_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(from_draft_to_approved);
    case!(send_back_and_revise);
    case!(races);
    case!(finding_questions);
    case!(viewers_and_keys);
    case!(tenants_never_meet);
    case!(blueprints_and_drawn_papers);
    case!(blueprint_edges);
    case!(the_pool_and_competing_rules);
    case!(papers_made_for_an_exam);
    case!(a_failed_draw_leaves_nothing);
    case!(a_failed_write_changes_nothing);
    case!(copies_stop_at_twenty);
    case!(every_route_asks_who_you_are);
}
