//! Exams end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case mirrors something the legacy exam code promises: what an exam is set up with, how marks
//! are understood, what a result is, who may publish, and what a published result keeps.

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

use academics::{A, B, class, learner, lesson, period, section, send, subject};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

struct Fx {
    w: World,
    admin: String,
    teacher: String,
    staff: String,
    owner_b: String,
    class5: String,
    class6: String,
    sec_a: String,
    sec_b: String,
    maths: String,
    english: String,
    kids: Vec<String>,
}

async fn rls(w: &World) {
    for sql in [
        include_str!("../../../../crates/persistence/rls/parts/academic/timetable.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/rollover.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/exams.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/questions.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/report_cards.sql"),
    ] {
        sqlx::raw_sql(sql).execute(&w.owner).await.unwrap();
    }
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
    let (_, teacher) = w.staff_member(A, "teacher", "teacher").await;
    let (_, staff) = w.staff_member(A, "staff", "staff").await;
    let class5 = class(&w, A, 1, "Class 5", 0).await;
    let class6 = class(&w, A, 2, "Class 6", 1).await;
    let sec_a = section(&w, &class5, 1, "A").await;
    let sec_b = section(&w, &class5, 2, "B").await;
    let maths = subject(&w, A, 1, "Maths").await;
    let english = subject(&w, A, 2, "English").await;
    let p1 = period(&w, A, 1, "Period 1", "08:00", "08:40", false).await;
    lesson(&w, A, 1, (&class5, None), ("mon", &p1, &maths), None, "").await;
    let mut kids = Vec::new();
    for (n, first, sec) in [
        (1, "Asha", Some(&sec_a)),
        (2, "Bala", Some(&sec_a)),
        (3, "Chitra", Some(&sec_b)),
        (4, "Dev", None),
    ] {
        kids.push(learner(&w, A, n, first, &class5, sec.map(String::as_str)).await);
    }
    kids.push(learner(&w, A, 5, "Eka", &class6, None).await);
    Fx {
        w,
        admin,
        teacher,
        staff,
        owner_b,
        class5,
        class6,
        sec_a,
        sec_b,
        maths,
        english,
        kids,
    }
}

fn detail(r: &Reply) -> String {
    r.body["detail"].as_str().unwrap_or_default().to_owned()
}

async fn get(f: &Fx, cookie: &str, path: &str) -> Reply {
    f.w.get(path, cookie).await
}

async fn exam_for(f: &Fx, name: &str, classes: &[&str], extra: Value) -> Reply {
    let mut body = json!({"name": name, "classIds": classes});
    for (k, v) in extra.as_object().unwrap() {
        body[k] = v.clone();
    }
    f.w.post("/v1/exams", &f.admin, &body).await
}

/// "Term 1" for Class 5 with a paper each in Maths and English; returns its id and the two paper ids.
async fn term_one(f: &Fx) -> (String, String, String) {
    let made = exam_for(
        f,
        "Term 1",
        &[&f.class5],
        json!({"subjectIds": [f.maths, f.english]}),
    )
    .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let exam = &made.body["exams"][0];
    let papers = exam["papers"].as_array().unwrap();
    let paper = |subject: &str| {
        papers.iter().find(|p| p["subjectId"] == subject).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    (
        exam["id"].as_str().unwrap().to_owned(),
        paper(&f.maths),
        paper(&f.english),
    )
}

async fn save(f: &Fx, cookie: &str, exam: &str, entries: Value) -> Reply {
    f.w.post(
        &format!("/v1/exams/{exam}/marks"),
        cookie,
        &json!({"entries": entries}),
    )
    .await
}

fn cell(paper: &str, student: &str, value: Value) -> Value {
    json!({"paperId": paper, "studentId": student, "value": value})
}

/// Every student of Class 5 gets `values[i]` in `paper`.
async fn fill(f: &Fx, exam: &str, paper: &str, values: [Value; 4]) {
    let entries: Vec<Value> = values
        .iter()
        .enumerate()
        .map(|(i, v)| cell(paper, &f.kids[i], v.clone()))
        .collect();
    let saved = save(f, &f.admin, exam, Value::Array(entries)).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
}

async fn activity(f: &Fx, exam: &str) -> Vec<(String, Value)> {
    sqlx::query_as::<_, (String, sqlx::types::Json<Value>)>(
        "select kind, details from record_activity where target_type = 'exam' and target_id = $1 order by created_at, id",
    )
    .bind(exam)
    .fetch_all(&f.w.owner)
    .await
    .unwrap()
    .into_iter()
    .map(|(k, d)| (k, d.0))
    .collect()
}

async fn setting_up_exams(f: &Fx) {
    let refused = exam_for(f, "Term 1", &[&f.class5], json!({})).await;
    assert_eq!(
        refused.status,
        StatusCode::CREATED,
        "admins hold exams.edit"
    );
    let staff =
        f.w.post(
            "/v1/exams",
            &f.staff,
            &json!({"name": "X", "classIds": [f.class5]}),
        )
        .await;
    assert_eq!(staff.status, StatusCode::FORBIDDEN);
    assert_eq!(
        f.w.get("/v1/exams", &f.staff).await.status,
        StatusCode::FORBIDDEN
    );

    let made = exam_for(
        f,
        "Midterm",
        &[&f.class5, &f.class6],
        json!({"maxMarks": 50, "startDate": "05/01/2026", "endDate": "2026-01-09"}),
    )
    .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let exams = made.body["exams"].as_array().unwrap();
    assert_eq!(exams.len(), 2);
    assert_eq!(exams[0]["className"], "Class 5", "groups in class order");
    assert_eq!(exams[0]["startDate"], "2026-01-05");
    assert_eq!(exams[0]["status"], "draft");
    assert_eq!(exams[0]["gradeScale"], "letter");
    assert_eq!(exams[0]["locked"], false);
    let papers = exams[0]["papers"].as_array().unwrap();
    assert_eq!(
        papers.len(),
        1,
        "the subject the group is taught on its timetable"
    );
    assert_eq!(papers[0]["subjectName"], "Maths");
    assert_eq!(
        (
            papers[0]["maxMarks"].clone(),
            papers[0]["passMarks"].clone()
        ),
        (json!(50), json!(20))
    );
    assert_eq!(
        exams[0]["progress"],
        json!({"papers": 1, "students": 4, "entered": 0, "expected": 4})
    );
    assert_eq!(
        exams[1]["papers"],
        json!([]),
        "a group with no timetable has no papers yet"
    );
    assert_eq!(exams[1]["progress"]["students"], 1);
    assert_eq!(
        f.w.count("select count(*) from academic_year where status = 'current'")
            .await,
        1,
        "the year is started by the first exam"
    );

    let again = exam_for(f, "midterm", &[&f.class5], json!({})).await;
    assert_eq!(
        (again.status, detail(&again).as_str()),
        (
            StatusCode::CONFLICT,
            "{A group} already has {an exam} called midterm this year."
        )
    );
    let before = f.w.count("select count(*) from exam").await;
    let atomic = exam_for(f, "Fresh", &[&f.class5, &f.class6, &f.class5], json!({})).await;
    assert_eq!(
        atomic.status,
        StatusCode::CREATED,
        "a repeated group in the request is one group"
    );
    let clash = exam_for(f, "Midterm", &[&f.class6], json!({})).await;
    assert_eq!(clash.status, StatusCode::CONFLICT);
    assert_eq!(
        f.w.count("select count(*) from exam").await,
        before + 2,
        "a refused request made nothing"
    );

    let words = |r: &Reply| (r.status, detail(r));
    let bad = |body: Value| async move { f.w.post("/v1/exams", &f.admin, &body).await };
    assert_eq!(
        words(&bad(json!({"name": "A"})).await),
        (
            StatusCode::BAD_REQUEST,
            "Choose at least one {group} to set the {exam} for.".into()
        )
    );
    assert_eq!(
        words(&bad(json!({"name": "A", "classIds": []})).await).1,
        "Choose at least one {group} to set the {exam} for."
    );
    assert_eq!(
        words(&bad(json!({"name": "A", "classIds": "x"})).await).1,
        "classIds must contain no more than 200 elements",
        "the pipe judges the last decorator first"
    );
    assert_eq!(
        words(&bad(json!({"name": "A", "classIds": [5]})).await).1,
        "Choose groups you have set up."
    );
    assert_eq!(
        words(&bad(json!({"name": "A", "classIds": [academics::uid(999)]})).await).1,
        "Choose groups you have set up."
    );
    assert_eq!(
        words(&bad(json!({"name": "  ", "classIds": [f.class5]})).await).1,
        "Give the {exam} a name."
    );
    assert_eq!(
        words(&bad(json!({"name": "x".repeat(121), "classIds": [f.class5]})).await).1,
        "name must be shorter than or equal to 120 characters"
    );
    assert_eq!(words(&bad(json!({"name": "B", "classIds": [f.class5], "startDate": "2026-02-01", "endDate": "2026-01-01"})).await).1, "The {exam} cannot end before it starts.");
    assert_eq!(
        words(&bad(json!({"name": "B", "classIds": [f.class5], "startDate": "2026-02-31"})).await)
            .1,
        "Enter a valid date."
    );
    for max in [json!(0), json!(1001), json!("12,5"), json!(2.5)] {
        let r = bad(json!({"name": "B", "classIds": [f.class5], "maxMarks": max})).await;
        assert_eq!(
            detail(&r),
            "The marks available are a whole number from 1 to 1000.",
            "{max}"
        );
    }
    assert_eq!(
        words(&bad(json!({"name": "B", "classIds": [f.class5], "maxMarks": "abc"})).await).1,
        "Enter the marks as a number."
    );
    assert_eq!(
        words(&bad(json!({"name": "B", "classIds": [f.class5], "gradeScale": "bogus"})).await).1,
        "Choose a grading scale from the list."
    );
    assert_eq!(
        words(
            &bad(json!({"name": "B", "classIds": [f.class5], "gradeScale": "constructor"})).await
        )
        .1,
        "Choose a grading scale from the list."
    );
    assert_eq!(
        words(
            &bad(json!({"name": "B", "classIds": [f.class5], "subjectIds": [academics::uid(998)]}))
                .await
        )
        .1,
        "Choose {subject.many} you have set up."
    );

    let long = exam_for(
        f,
        &"y".repeat(100),
        &[&f.class6],
        json!({"gradeScale": "gpa4"}),
    )
    .await;
    assert_eq!(
        long.body["exams"][0]["name"].as_str().unwrap().len(),
        80,
        "a name is kept to 80 characters"
    );
    let named = exam_for(
        f,
        "Quiz",
        &[&f.class5],
        json!({"gradeScale": "gpa4", "subjectIds": [f.english, f.maths, f.english]}),
    )
    .await;
    let p = named.body["exams"][0]["papers"].as_array().unwrap();
    assert_eq!(p.len(), 2, "a subject named twice is one paper");
    assert_eq!(p[0]["passMarks"], 60, "grade-point scales pass at 60");
    let teacher =
        f.w.post(
            "/v1/exams",
            &f.teacher,
            &json!({"name": "Teacher's", "classIds": [f.class5]}),
        )
        .await;
    assert_eq!(
        teacher.status,
        StatusCode::CREATED,
        "teachers hold exams.edit"
    );
    let outsider =
        f.w.post(
            "/v1/exams",
            &f.owner_b,
            &json!({"name": "Spy", "classIds": [f.class5]}),
        )
        .await;
    assert_eq!(
        (outsider.status, detail(&outsider)),
        (
            StatusCode::BAD_REQUEST,
            "Choose groups you have set up.".into()
        )
    );
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from exam where workspace_id = '{B}'"
        ))
        .await,
        0
    );
}

async fn reading_exams(f: &Fx) {
    let (a, ..) = term_one(f).await;
    let two = exam_for(
        f,
        "Annual",
        &[&f.class5, &f.class6],
        json!({"startDate": "2026-03-01"}),
    )
    .await;
    assert_eq!(two.status, StatusCode::CREATED);
    let published_id = two.body["exams"][1]["id"].as_str().unwrap().to_owned();
    sqlx::query("update exam set status = 'published' where id = $1")
        .bind(&published_id)
        .execute(&f.w.owner)
        .await
        .unwrap();

    let all = get(f, &f.teacher, "/v1/exams").await;
    assert_eq!(all.status, StatusCode::OK);
    assert_eq!(all.body["total"], 3);
    let names: Vec<_> = all.body["exams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            format!(
                "{}/{}",
                e["className"].as_str().unwrap(),
                e["name"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        names,
        ["Class 5/Annual", "Class 5/Term 1", "Class 6/Annual"],
        "by group, then name"
    );
    let by = |q: &str| {
        let q = q.to_owned();
        async move {
            get(f, &f.admin, &format!("/v1/exams{q}")).await.body["exams"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    e["name"].as_str().unwrap().to_owned() + "@" + e["className"].as_str().unwrap()
                })
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(
        by("?sort=-name").await,
        ["Term 1@Class 5", "Annual@Class 6", "Annual@Class 5"]
    );
    assert_eq!(
        by("?sort=name").await,
        ["Annual@Class 5", "Annual@Class 6", "Term 1@Class 5"]
    );
    assert_eq!(
        by("?sort=-start").await,
        ["Annual@Class 6", "Annual@Class 5", "Term 1@Class 5"],
        "an exam with no start date goes last, ties break by group the same way round"
    );
    assert_eq!(
        by("?sort=status").await[0],
        "Annual@Class 5",
        "drafts come first"
    );
    assert_eq!(
        by("?sort=bogus").await.len(),
        3,
        "an unknown order is the group order"
    );
    assert_eq!(
        by(&format!("?classId={}", f.class6)).await,
        ["Annual@Class 6"]
    );
    assert_eq!(by("?status=published").await, ["Annual@Class 6"]);
    assert_eq!(
        by("?status=weird").await.len(),
        3,
        "an unknown status filters nothing"
    );
    assert_eq!(by("?q=ter").await, ["Term 1@Class 5"]);
    assert_eq!(
        by("?q=%25").await.len(),
        0,
        "a percent sign is a character, not a wildcard"
    );
    assert_eq!(by("?yearId=current").await.len(), 3);
    assert_eq!(by("?yearId=nope").await.len(), 0);
    assert_eq!(by("?limit=1&offset=1").await, ["Term 1@Class 5"]);
    let paged = get(f, &f.admin, "/v1/exams?limit=1").await;
    assert_eq!(
        (
            paged.body["exams"].as_array().unwrap().len(),
            paged.body["total"].clone()
        ),
        (1, json!(3))
    );
    assert_eq!(
        get(f, &f.admin, "/v1/exams?limit=0").await.body["detail"],
        "limit must not be less than 1"
    );
    assert_eq!(
        get(f, &f.admin, &format!("/v1/exams?q={}", "x".repeat(81)))
            .await
            .body["detail"],
        "Search for at most 80 characters."
    );

    let one = get(f, &f.teacher, &format!("/v1/exams/{a}")).await;
    assert_eq!(one.body["exam"]["papers"].as_array().unwrap().len(), 2);
    assert_eq!(
        one.body["exam"]["papers"][0]["subjectName"], "Maths",
        "papers in the order they were added"
    );
    assert_eq!(
        get(f, &f.owner_b, &format!("/v1/exams/{a}")).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(f, &f.admin, "/v1/exams/not-an-id").await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(f, &f.admin, &format!("/v1/exams/{}", academics::uid(77)))
            .await
            .body["detail"],
        "That {exam} was not found."
    );
    assert_eq!(get(f, &f.owner_b, "/v1/exams").await.body["total"], 0);

    let years = get(f, &f.admin, "/v1/exams/years").await;
    assert_eq!(years.body["years"].as_array().unwrap().len(), 1);
    assert_eq!(years.body["years"][0]["exams"], 3);
    assert_eq!(years.body["currentId"], years.body["years"][0]["id"]);
    let scales = get(f, &f.admin, "/v1/exams/scales").await;
    let ids: Vec<_> = scales.body["scales"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids, ["letter", "points10", "gpa4", "percent"]);
    assert_eq!(
        scales.body["scales"][2]["bands"][1],
        json!({"from": 90, "grade": "A-", "points": 3.7})
    );
    assert_eq!(scales.body["scales"][3]["bands"], json!([]));
    let subjects = get(f, &f.admin, "/v1/exams/subjects").await;
    assert_eq!(
        subjects.body["subjects"],
        json!([{"id": f.english, "name": "English", "code": ""}, {"id": f.maths, "name": "Maths", "code": ""}])
    );
    assert_eq!(
        get(f, &f.owner_b, "/v1/exams/subjects").await.body["subjects"],
        json!([])
    );
    assert_eq!(
        get(f, &f.staff, "/v1/exams/scales").await.status,
        StatusCode::FORBIDDEN
    );
}

async fn changing_an_exam(f: &Fx) {
    let (a, m, _) = term_one(f).await;
    exam_for(f, "Other", &[&f.class5], json!({})).await;
    let patch = |id: &str, cookie: &str, body: Value| {
        let (id, cookie) = (id.to_owned(), cookie.to_owned());
        async move { f.w.patch(&format!("/v1/exams/{id}"), &cookie, &body).await }
    };
    let changed = patch(&a, &f.teacher, json!({"name": "  Term   One ", "startDate": "2026-04-01", "endDate": "2026-04-09", "gradeScale": "points10"})).await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    assert_eq!(changed.body["exam"]["name"], "Term One");
    assert_eq!(changed.body["exam"]["gradeScale"], "points10");
    assert_eq!(
        changed.body["exam"]["papers"][0]["passMarks"], 40,
        "pass marks do not follow the scale after the fact"
    );
    assert_eq!(
        patch(&a, &f.staff, json!({"name": "x"})).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        patch(&a, &f.owner_b, json!({"name": "x"})).await.status,
        StatusCode::NOT_FOUND
    );
    let dup = patch(&a, &f.admin, json!({"name": "OTHER"})).await;
    assert_eq!(
        (dup.status, detail(&dup)),
        (
            StatusCode::CONFLICT,
            "This {group} already has {an exam} called OTHER this year.".into()
        )
    );
    assert_eq!(
        patch(&a, &f.admin, json!({"name": "  "})).await.body["detail"],
        "Give the {exam} a name."
    );
    assert_eq!(
        patch(&a, &f.admin, json!({"name": null})).await.body["detail"],
        "Give the {exam} a name."
    );
    assert_eq!(
        patch(&a, &f.admin, json!({"endDate": "2026-03-01"}))
            .await
            .body["detail"],
        "The {exam} cannot end before it starts."
    );
    assert_eq!(
        patch(&a, &f.admin, json!({"startDate": "2026-05-01"}))
            .await
            .body["detail"],
        "The {exam} cannot end before it starts."
    );
    assert_eq!(
        patch(&a, &f.admin, json!({"gradeScale": "nope"}))
            .await
            .body["detail"],
        "Choose a grading scale from the list."
    );
    assert_eq!(
        patch(&a, &f.admin, json!({"gradeScale": ""})).await.body["exam"]["gradeScale"],
        "letter",
        "empty is the default"
    );
    let cleared = patch(&a, &f.admin, json!({"startDate": null, "endDate": ""})).await;
    assert_eq!(
        (
            cleared.body["exam"]["startDate"].clone(),
            cleared.body["exam"]["endDate"].clone()
        ),
        (json!(null), json!(null))
    );
    assert_eq!(
        patch(&a, &f.admin, json!({})).await.status,
        StatusCode::OK,
        "nothing to change is not an error"
    );

    fill(f, &a, &m, [json!(50), json!(60), json!(70), json!(80)]).await;
    let english =
        f.w.get(&format!("/v1/exams/{a}"), &f.admin).await.body["exam"]["papers"][1]["id"]
            .as_str()
            .unwrap()
            .to_owned();
    fill(
        f,
        &a,
        &english,
        [json!(50), json!(60), json!(70), json!(80)],
    )
    .await;
    let published =
        f.w.post(&format!("/v1/exams/{a}/publish"), &f.admin, &json!({}))
            .await;
    assert_eq!(published.status, StatusCode::OK, "{}", published.body);
    let locked = patch(&a, &f.admin, json!({"name": "Late"})).await;
    assert_eq!(
        (locked.status, detail(&locked)),
        (
            StatusCode::CONFLICT,
            "The results are published. Take them back to a draft before changing anything.".into()
        )
    );
}

async fn papers_of_an_exam(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    let add = |body: Value| {
        let a = a.clone();
        async move {
            f.w.post(&format!("/v1/exams/{a}/papers"), &f.admin, &body)
                .await
        }
    };
    let science = subject(&f.w, A, 3, "Science").await;
    let added = add(
        json!({"subjectId": science, "maxMarks": "40", "passMarks": 15, "examDate": "10/02/2026"}),
    )
    .await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.body);
    let papers = added.body["exam"]["papers"].as_array().unwrap();
    assert_eq!(papers.len(), 3);
    assert_eq!(papers[2]["subjectName"], "Science", "added at the end");
    assert_eq!(
        (
            papers[2]["maxMarks"].clone(),
            papers[2]["passMarks"].clone(),
            papers[2]["examDate"].clone()
        ),
        (json!(40), json!(15), json!("2026-02-10"))
    );
    let dup = add(json!({"subjectId": science})).await;
    assert_eq!(
        (dup.status, detail(&dup)),
        (
            StatusCode::CONFLICT,
            "That {subject} is already in this {exam}.".into()
        )
    );
    assert_eq!(
        add(json!({"subjectId": academics::uid(55)})).await.body["detail"],
        "Choose {subject.many} you have set up."
    );
    assert_eq!(
        add(json!({"subjectId": science, "maxMarks": 0}))
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    let history = subject(&f.w, A, 4, "History").await;
    assert_eq!(
        add(json!({"subjectId": history, "maxMarks": 20, "passMarks": 21}))
            .await
            .body["detail"],
        "The pass mark is a whole number from 0 to 20."
    );
    assert_eq!(
        add(json!({"subjectId": history, "passMarks": null}))
            .await
            .body["detail"],
        "The pass mark is a whole number from 0 to 100."
    );
    assert_eq!(
        add(json!({"subjectId": history, "passMarks": "x"}))
            .await
            .body["detail"],
        "Enter the pass mark as a number."
    );
    assert_eq!(
        add(json!({})).await.body["detail"],
        "subjectId must be shorter than or equal to 64 characters"
    );
    let default = add(json!({"subjectId": history})).await;
    assert_eq!(
        default.body["exam"]["papers"][3]["passMarks"], 40,
        "the pass mark the scale usually calls for"
    );

    fill(f, &a, &m, [json!(95), json!(60), json!(70), json!(80)]).await;
    let patch = |paper: &str, body: Value| {
        let (a, paper) = (a.clone(), paper.to_owned());
        async move {
            f.w.patch(&format!("/v1/exams/{a}/papers/{paper}"), &f.teacher, &body)
                .await
        }
    };
    let over = patch(&m, json!({"maxMarks": 90})).await;
    assert_eq!(
        (over.status, detail(&over)),
        (
            StatusCode::CONFLICT,
            "1 student has more than 90 marks in it already. Correct their marks first.".into()
        )
    );
    fill(f, &a, &m, [json!(95), json!(91), json!(70), json!(80)]).await;
    assert_eq!(
        patch(&m, json!({"maxMarks": 90})).await.body["detail"],
        "2 students have more than 90 marks in it already. Correct their marks first."
    );
    let raised = patch(&m, json!({"maxMarks": 200, "examDate": "2026-02-11"})).await;
    assert_eq!(raised.status, StatusCode::OK);
    assert_eq!(
        raised.body["exam"]["papers"][0]["passMarks"], 40,
        "the pass mark is kept"
    );
    fill(f, &a, &m, [json!(10), json!(10), json!(10), json!(10)]).await;
    let lowered = patch(&m, json!({"maxMarks": 30})).await;
    assert_eq!(
        lowered.body["exam"]["papers"][0]["passMarks"], 30,
        "a pass mark never exceeds the maximum"
    );
    assert_eq!(
        patch(&m, json!({"passMarks": 31})).await.body["detail"],
        "The pass mark is a whole number from 0 to 30."
    );
    assert_eq!(
        patch(&academics::uid(31), json!({"maxMarks": 30}))
            .await
            .body["detail"],
        "That {subject} is not in this {exam}."
    );
    assert_eq!(
        patch(&m, json!({"examDate": null})).await.body["exam"]["papers"][0]["examDate"],
        json!(null)
    );

    let gone = |ids: Value| {
        let a = a.clone();
        async move {
            f.w.post(
                &format!("/v1/exams/{a}/papers/delete"),
                &f.admin,
                &json!({"ids": ids}),
            )
            .await
        }
    };
    let partial = gone(json!([e, academics::uid(31)])).await;
    assert_eq!(
        (partial.status, detail(&partial)),
        (
            StatusCode::NOT_FOUND,
            "Some of those {subject.many} are not in this {exam}.".into()
        )
    );
    assert_eq!(
        f.w.get(&format!("/v1/exams/{a}"), &f.admin).await.body["exam"]["papers"]
            .as_array()
            .unwrap()
            .len(),
        4,
        "all or nothing"
    );
    let removed = gone(json!([e, e])).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.body);
    assert_eq!(removed.body["exam"]["papers"].as_array().unwrap().len(), 3);
    assert_eq!(gone(json!([])).await.body["detail"], "Choose at least one.");
    assert_eq!(
        gone(json!(["x"])).await.body["detail"],
        "One of those is not a valid id."
    );
    let outsider =
        f.w.post(
            &format!("/v1/exams/{a}/papers/delete"),
            &f.owner_b,
            &json!({"ids": [m]}),
        )
        .await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);
    assert_eq!(
        f.w.count(&format!("select count(*) from exam_paper where id = '{m}'"))
            .await,
        1
    );
    let theirs =
        f.w.patch(
            &format!("/v1/exams/{a}/papers/{m}"),
            &f.owner_b,
            &json!({"maxMarks": 5}),
        )
        .await;
    assert_eq!(theirs.status, StatusCode::NOT_FOUND);
    assert_eq!(
        f.w.post(
            &format!("/v1/exams/{a}/papers"),
            &f.owner_b,
            &json!({"subjectId": science})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn entering_marks(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    let [asha, bala, chitra, dev, eka] = [0, 1, 2, 3, 4].map(|i| f.kids[i].clone());
    let sheet = get(f, &f.teacher, &format!("/v1/exams/{a}/marks")).await;
    assert_eq!(sheet.status, StatusCode::OK);
    let names: Vec<_> = sheet.body["students"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        ["Asha Rao", "Bala Rao", "Chitra Rao", "Dev Rao"],
        "the group's students by name"
    );
    assert_eq!(sheet.body["students"][0]["sectionName"], "A");
    assert_eq!(sheet.body["students"][3]["sectionName"], json!(null));
    assert_eq!(sheet.body["students"][0]["marks"], json!({}));

    let ok = save(
        f,
        &f.teacher,
        &a,
        json!([
            cell(&m, &asha, json!(85.5)),
            cell(&m, &bala, json!("7,25")),
            cell(&m, &chitra, json!("A")),
            cell(&e, &asha, json!(" absent ")),
            cell(&e, &dev, json!(40)),
        ]),
    )
    .await;
    assert_eq!(
        (ok.status, ok.body.clone()),
        (StatusCode::OK, json!({"saved": 5}))
    );
    let sheet = get(f, &f.admin, &format!("/v1/exams/{a}/marks")).await;
    let marks = |i: usize| sheet.body["students"][i]["marks"].clone();
    assert_eq!(marks(0)[&m], json!({"marks": 85.5, "absent": false}));
    assert_eq!(marks(0)[&e], json!({"marks": null, "absent": true}));
    assert_eq!(marks(1)[&m], json!({"marks": 7.25, "absent": false}));
    assert_eq!(marks(2)[&m], json!({"marks": null, "absent": true}));
    assert_eq!(marks(3)[&e], json!({"marks": 40, "absent": false}));

    let cleared = save(
        f,
        &f.admin,
        &a,
        json!([
            cell(&m, &asha, json!("")),
            cell(&m, &bala, json!(null)),
            cell(&m, &chitra, Value::Null)
        ]),
    )
    .await;
    assert_eq!(cleared.body, json!({"saved": 3}));
    let sheet = get(f, &f.admin, &format!("/v1/exams/{a}/marks")).await;
    assert_eq!(
        sheet.body["students"][0]["marks"]
            .as_object()
            .unwrap()
            .len(),
        1,
        "Asha keeps only her English absence"
    );
    let last = save(
        f,
        &f.admin,
        &a,
        json!([
            cell(&m, &asha, json!(10)),
            cell(&m, &asha, json!(20)),
            cell(&m, &bala, json!(5)),
            cell(&m, &bala, json!(""))
        ]),
    )
    .await;
    assert_eq!(
        last.body,
        json!({"saved": 2}),
        "the last entry for a cell counts"
    );
    let sheet = get(f, &f.admin, &format!("/v1/exams/{a}/marks")).await;
    assert_eq!(
        (
            sheet.body["students"][0]["marks"][&m].clone(),
            sheet.body["students"][1]["marks"].clone()
        ),
        (json!({"marks": 20, "absent": false}), json!({}))
    );

    let problems = save(
        f,
        &f.admin,
        &a,
        json!([
            cell(&m, &asha, json!(30)),
            cell(&m, &bala, json!("ten")),
            cell(&academics::uid(1), &bala, json!(1)),
            cell(&m, &eka, json!(1)),
            cell(&m, &chitra, json!(101)),
            cell(&m, &dev, json!("1.234")),
            cell(&m, &dev, json!("-3")),
        ]),
    )
    .await;
    assert_eq!(problems.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        detail(&problems),
        "Entry 2: \"ten\" is not marks. Type a number, or A if they were absent. Entry 3: that {subject} is not in this {exam}. Entry 4: that {person} is not in this {group}. Entry 5: 101 is more than the 100 marks available. Entry 6: Marks can have at most two decimal places.",
        "the first five problems, in one sentence"
    );
    let sheet = get(f, &f.admin, &format!("/v1/exams/{a}/marks")).await;
    assert_eq!(
        sheet.body["students"][0]["marks"][&m]["marks"], 20,
        "a refused save changed nothing, not even the good entries"
    );

    assert_eq!(
        save(f, &f.admin, &a, json!([])).await.body["detail"],
        "There are no marks to save."
    );
    let many: Vec<Value> = (0..1001)
        .map(|_| json!({"paperId": "p", "studentId": "s"}))
        .collect();
    assert_eq!(
        save(f, &f.admin, &a, Value::Array(many)).await.body["detail"],
        "Save at most 1000 marks at a time."
    );
    assert_eq!(
        f.w.post(&format!("/v1/exams/{a}/marks"), &f.admin, &json!({}))
            .await
            .body["detail"],
        "Save at most 1000 marks at a time.",
        "the pipe judges the last decorator first"
    );
    assert_eq!(
        save(
            f,
            &f.admin,
            &a,
            json!([{"paperId": m, "studentId": asha, "value": [1]}])
        )
        .await
        .body["detail"],
        "Type a number, or A if they were absent."
    );
    assert_eq!(
        save(f, &f.staff, &a, json!([cell(&m, &asha, json!(1))]))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        save(f, &f.owner_b, &a, json!([cell(&m, &asha, json!(1))]))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(f, &f.owner_b, &format!("/v1/exams/{a}/marks"))
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    let section = |s: &str| {
        let a = a.clone();
        let s = s.to_owned();
        async move {
            get(f, &f.admin, &format!("/v1/exams/{a}/marks?sectionId={s}"))
                .await
                .body["students"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["name"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(section(&f.sec_a).await, ["Asha Rao", "Bala Rao"]);
    assert_eq!(section(&f.sec_b).await, ["Chitra Rao"]);
    assert_eq!(section("none").await, ["Dev Rao"]);
    assert_eq!(section("").await.len(), 4);
    let long = get(
        f,
        &f.admin,
        &format!("/v1/exams/{a}/marks?sectionId={}", "x".repeat(65)),
    )
    .await;
    assert_eq!(
        (long.status, detail(&long)),
        (
            StatusCode::BAD_REQUEST,
            "sectionId must be shorter than or equal to 64 characters".into()
        )
    );
}

async fn results_and_ranks(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    let before = get(f, &f.admin, &format!("/v1/exams/{a}/results")).await;
    assert_eq!(
        before.body["summary"],
        json!({"students": 4, "complete": 0, "passed": 0, "passRate": null, "average": null, "highest": null})
    );
    assert!(
        before.body["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["rank"].is_null() && r["passed"].is_null() && r["grade"] == "")
    );
    assert_eq!(before.body["results"][0]["missing"], 2);

    fill(f, &a, &m, [json!(90), json!(90), json!(35), json!("A")]).await;
    fill(f, &a, &e, [json!(80), json!(70), json!(70), json!(70)]).await;
    let sheet = get(f, &f.teacher, &format!("/v1/exams/{a}/results")).await;
    let rows = sheet.body["results"].as_array().unwrap();
    let line = |i: usize| {
        (
            rows[i]["name"].as_str().unwrap().to_owned(),
            rows[i]["total"].clone(),
            rows[i]["percent"].clone(),
            rows[i]["grade"].clone(),
            rows[i]["rank"].clone(),
            rows[i]["passed"].clone(),
        )
    };
    assert_eq!(
        line(0),
        (
            "Asha Rao".into(),
            json!(170),
            json!(85),
            json!("A"),
            json!(1),
            json!(true)
        )
    );
    assert_eq!(
        line(1),
        (
            "Bala Rao".into(),
            json!(160),
            json!(80),
            json!("A"),
            json!(2),
            json!(true)
        )
    );
    assert_eq!(
        line(2),
        (
            "Chitra Rao".into(),
            json!(105),
            json!(52.5),
            json!("C"),
            json!(3),
            json!(false)
        )
    );
    assert_eq!(
        line(3),
        (
            "Dev Rao".into(),
            json!(70),
            json!(35),
            json!("F"),
            json!(4),
            json!(false)
        )
    );
    assert_eq!(rows[2]["failed"], json!([m]));
    assert_eq!(
        rows[3]["failed"],
        json!([m]),
        "an absence is a failure in that paper"
    );
    assert_eq!(rows[0]["marks"][&m], json!({"marks": 90, "absent": false}));
    assert_eq!(
        sheet.body["summary"],
        json!({"students": 4, "complete": 4, "passed": 2, "passRate": 50, "average": 63.13, "highest": 85})
    );
    assert_eq!(rows[0]["maxTotal"], 200);

    fill(f, &a, &e, [json!(90), json!(90), json!(70), json!(70)]).await;
    let ties = get(f, &f.admin, &format!("/v1/exams/{a}/results")).await;
    let ranks: Vec<_> = ties.body["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["rank"].clone())
        .collect();
    assert_eq!(
        ranks,
        [json!(1), json!(1), json!(3), json!(4)],
        "ties share a place and the next is skipped"
    );

    let narrowed = get(
        f,
        &f.admin,
        &format!("/v1/exams/{a}/results?sectionId={}", f.sec_a),
    )
    .await;
    let rows = narrowed.body["results"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        narrowed.body["summary"]["students"], 2,
        "the summary is over the rows shown"
    );
    assert_eq!(
        get(
            f,
            &f.admin,
            &format!("/v1/exams/{a}/results?sectionId=none")
        )
        .await
        .body["results"][0]["rank"],
        4,
        "a rank is a place in the whole group"
    );
    assert_eq!(
        get(f, &f.owner_b, &format!("/v1/exams/{a}/results"))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(f, &f.staff, &format!("/v1/exams/{a}/results"))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
}

async fn publishing_and_the_correction_trail(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    let publish = |cookie: &str| {
        let cookie = cookie.to_owned();
        let a = a.clone();
        async move {
            f.w.post(&format!("/v1/exams/{a}/publish"), &cookie, &json!({}))
                .await
        }
    };
    let not_yet = publish(&f.admin).await;
    assert_eq!((not_yet.status, detail(&not_yet)), (StatusCode::CONFLICT, "8 marks are still to be entered. Enter every mark, or A for an absence, before publishing.".into()));
    fill(f, &a, &m, [json!(90), json!(80), json!(70), json!(60)]).await;
    assert_eq!(
        detail(&publish(&f.admin).await),
        "4 marks are still to be entered. Enter every mark, or A for an absence, before publishing."
    );
    let one = save(
        f,
        &f.admin,
        &a,
        json!([
            cell(&e, &f.kids[0], json!(50)),
            cell(&e, &f.kids[1], json!(50)),
            cell(&e, &f.kids[2], json!(50))
        ]),
    )
    .await;
    assert_eq!(one.status, StatusCode::OK);
    assert_eq!(
        detail(&publish(&f.admin).await),
        "1 mark is still to be entered. Enter every mark, or A for an absence, before publishing."
    );
    assert_eq!(publish(&f.staff).await.status, StatusCode::FORBIDDEN);
    assert_eq!(publish(&f.owner_b).await.status, StatusCode::NOT_FOUND);
    save(f, &f.admin, &a, json!([cell(&e, &f.kids[3], json!("A"))])).await;

    let published = publish(&f.teacher).await;
    assert_eq!(published.status, StatusCode::OK, "{}", published.body);
    assert_eq!(published.body["exam"]["status"], "published");
    assert_eq!(
        published.body["exam"]["progress"],
        json!({"papers": 2, "students": 4, "entered": 8, "expected": 8})
    );
    let again = publish(&f.admin).await;
    assert_eq!(
        (again.status, detail(&again)),
        (
            StatusCode::CONFLICT,
            "The results are already published.".into()
        )
    );

    let frozen = save(f, &f.admin, &a, json!([cell(&m, &f.kids[0], json!(1))])).await;
    assert_eq!(
        (frozen.status, detail(&frozen)),
        (
            StatusCode::CONFLICT,
            "The results are published. Take them back to a draft before changing anything.".into()
        )
    );
    assert_eq!(
        f.w.count(&format!(
            "select marks from exam_mark where paper_id = '{m}' and student_id = '{}'",
            f.kids[0]
        ))
        .await,
        90,
        "a published mark is not edited in place"
    );
    let added =
        f.w.post(
            &format!("/v1/exams/{a}/papers"),
            &f.admin,
            &json!({"subjectId": academics::uid(1)}),
        )
        .await;
    assert_eq!(added.status, StatusCode::CONFLICT);

    let unpublished =
        f.w.post(&format!("/v1/exams/{a}/unpublish"), &f.teacher, &json!({}))
            .await;
    assert_eq!(
        (
            unpublished.status,
            unpublished.body["exam"]["status"].clone()
        ),
        (StatusCode::OK, json!("draft"))
    );
    let twice =
        f.w.post(&format!("/v1/exams/{a}/unpublish"), &f.admin, &json!({}))
            .await;
    assert_eq!(
        (twice.status, detail(&twice)),
        (
            StatusCode::CONFLICT,
            "The results are not published.".into()
        )
    );
    assert_eq!(
        f.w.post(&format!("/v1/exams/{a}/unpublish"), &f.owner_b, &json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    let fixed = save(
        f,
        &f.admin,
        &a,
        json!([
            cell(&m, &f.kids[0], json!(95)),
            cell(&m, &f.kids[1], json!(80))
        ]),
    )
    .await;
    assert_eq!(fixed.body, json!({"saved": 2}));
    assert_eq!(
        publish(&f.admin).await.status,
        StatusCode::OK,
        "published again after the correction"
    );

    let trail = activity(f, &a).await;
    let kinds: Vec<&str> = trail.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "exam.marks_changed",
            "exam.marks_changed",
            "exam.marks_changed",
            "exam.published",
            "exam.unpublished",
            "exam.marks_corrected",
            "exam.published"
        ]
    );
    let correction = &trail[5].1;
    assert_eq!(correction["afterPublication"], true);
    assert_eq!(correction["publications"], 1);
    let changes = correction["changes"].as_array().unwrap();
    assert_eq!(
        changes.len(),
        1,
        "a mark saved with the value it already had is not a change"
    );
    assert_eq!(changes[0]["studentId"], f.kids[0]);
    assert_eq!(
        changes[0]["before"],
        json!({"marks": 90.0, "absent": false})
    );
    assert_eq!(changes[0]["after"], json!({"marks": 95.0, "absent": false}));
    assert_eq!(
        trail[0].1["afterPublication"], false,
        "marks entered before the first publication are not corrections"
    );
    let summary: String = sqlx::query_scalar(
        "select summary from record_activity where kind = 'exam.marks_corrected'",
    )
    .fetch_one(&f.w.owner)
    .await
    .unwrap();
    assert_eq!(
        summary,
        "corrected 1 mark of the {exam} Term 1 after its results were published"
    );

    assert_eq!(correction["correctsVersion"], 1);
    assert_eq!(trail[0].1["correctsVersion"], Value::Null);
    let versions: Vec<&Value> = trail
        .iter()
        .filter(|(kind, _)| kind == "exam.published")
        .map(|(_, details)| details)
        .collect();
    assert_eq!(
        versions
            .iter()
            .map(|v| v["version"].clone())
            .collect::<Vec<_>>(),
        [json!(1), json!(2)],
        "each publication is the next version"
    );
    let totals = |version: &Value| -> Vec<(Value, Value)> {
        let mut rows: Vec<(Value, Value)> = version["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["studentId"].clone(), r["total"].clone()))
            .collect();
        rows.sort_by_key(|(id, _)| id.to_string());
        rows
    };
    let kid = |n: usize| json!(f.kids[n]);
    let first = totals(versions[0]);
    let second = totals(versions[1]);
    assert!(first.contains(&(kid(0), json!(140))), "{first:?}");
    assert!(
        second.contains(&(kid(0), json!(145))),
        "the correction is the next version: {second:?}"
    );
    assert!(
        first.contains(&(kid(0), json!(140))),
        "what the families first saw is kept as it was"
    );
    assert_eq!(versions[0]["summary"]["complete"], 4);
    assert_eq!(
        trail
            .iter()
            .find(|(kind, _)| kind == "exam.unpublished")
            .map(|(_, d)| d.get("version").cloned()),
        Some(None),
        "taking results back is not a version"
    );
}

async fn deleting_exams(f: &Fx) {
    let (a, m, _) = term_one(f).await;
    let b = exam_for(f, "Annual", &[&f.class5], json!({})).await.body["exams"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    fill(f, &a, &m, [json!(1), json!(2), json!(3), json!(4)]).await;
    let del = |cookie: &str, ids: Value| {
        let cookie = cookie.to_owned();
        async move {
            f.w.post("/v1/exams/delete", &cookie, &json!({"ids": ids}))
                .await
        }
    };
    assert_eq!(
        del(&f.teacher, json!([a])).await.status,
        StatusCode::FORBIDDEN,
        "teachers cannot delete"
    );
    assert_eq!(
        del(&f.owner_b, json!([a])).await.body,
        json!({"deleted": 0}),
        "another institution's exams are not touched"
    );
    assert_eq!(f.w.count("select count(*) from exam").await, 2);
    assert_eq!(
        del(&f.admin, json!([])).await.body["detail"],
        "Choose at least one."
    );
    assert_eq!(
        del(&f.admin, json!(["x"])).await.body["detail"],
        "One of those is not a valid id."
    );
    let gone = del(&f.admin, json!([a, b, academics::uid(1)])).await;
    assert_eq!(gone.body, json!({"deleted": 2}));
    assert_eq!(
        f.w.count("select count(*) from exam_mark").await,
        0,
        "the marks go with the exam"
    );
    assert_eq!(f.w.count("select count(*) from exam_paper").await, 0);
    assert_eq!(
        activity(f, &a)
            .await
            .iter()
            .filter(|(k, _)| k == "exam.deleted")
            .count(),
        1
    );

    let (c, ..) = term_one(f).await;
    sqlx::query(
        "update academic_year set closed_at = now() at time zone 'utc', status = 'completed'",
    )
    .execute(&f.w.owner)
    .await
    .unwrap();
    let blocked = del(&f.admin, json!([c])).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    assert!(
        detail(&blocked).ends_with(", which is closed, cannot be deleted. Reopen the year first."),
        "{}",
        detail(&blocked)
    );
    assert_eq!(f.w.count("select count(*) from exam").await, 1);
    sqlx::query("update academic_year set reopened_at = now() at time zone 'utc'")
        .execute(&f.w.owner)
        .await
        .unwrap();
    assert_eq!(
        del(&f.admin, json!([c])).await.body,
        json!({"deleted": 1}),
        "a reopened year allows it"
    );
}

async fn a_closed_year_keeps_who_sat(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    fill(f, &a, &m, [json!(90), json!(80), json!(70), json!(60)]).await;
    fill(f, &a, &e, [json!(50), json!(50), json!(50), json!(50)]).await;
    assert_eq!(
        f.w.post(&format!("/v1/exams/{a}/publish"), &f.admin, &json!({}))
            .await
            .status,
        StatusCode::OK
    );
    // The year closes through the academic route, which writes down who sat each exam
    // (`academic::freeze_exams`) before the class moves up.
    let year = close_the_year(f).await;
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from exam_student where exam_id = '{a}'"
        ))
        .await,
        4,
        "closing the year wrote down who sat"
    );
    sqlx::query("update student set class_id = $1 where class_id = $2")
        .bind(&f.class6)
        .bind(&f.class5)
        .execute(&f.w.owner)
        .await
        .unwrap();

    let sheet = get(f, &f.admin, &format!("/v1/exams/{a}/results")).await;
    let names: Vec<_> = sheet.body["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        ["Asha Rao", "Bala Rao", "Chitra Rao", "Dev Rao"],
        "moving the class up does not take its results with it"
    );
    assert_eq!(sheet.body["results"][0]["rank"], 1);
    let one = get(f, &f.admin, &format!("/v1/exams/{a}")).await;
    assert_eq!(
        (
            one.body["exam"]["locked"].clone(),
            one.body["exam"]["progress"]["students"].clone(),
            one.body["exam"]["progress"]["entered"].clone()
        ),
        (json!(true), json!(4), json!(8))
    );
    let blocked = save(f, &f.admin, &a, json!([cell(&m, &f.kids[0], json!(1))])).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    assert!(
        detail(&blocked).starts_with("This {exam} belongs to "),
        "{}",
        detail(&blocked)
    );
    assert!(detail(&blocked).ends_with(", which is closed. Reopen the year to change it."));
    let up =
        f.w.post(&format!("/v1/exams/{a}/unpublish"), &f.admin, &json!({}))
            .await;
    assert_eq!(up.status, StatusCode::CONFLICT);
    assert_eq!(
        f.w.patch(&format!("/v1/exams/{a}"), &f.admin, &json!({"name": "x"}))
            .await
            .status,
        StatusCode::CONFLICT
    );
    let listed = get(f, &f.admin, "/v1/exams?yearId=current").await;
    assert_eq!(
        listed.body["total"], 1,
        "the closed year still counts as the year's exams when asked by id"
    );

    // Reopened for a correction: the results are taken back, a mark is corrected and they are
    // published again as the next version. Closing the year again keeps who sat.
    let reopened =
        f.w.post(
            &format!("/v1/academic-years/{year}/reopen"),
            &f.admin,
            &json!({"reason": "A mark was wrong"}),
        )
        .await;
    assert_eq!(reopened.status, StatusCode::OK, "{}", reopened.body);
    let open = get(f, &f.admin, &format!("/v1/exams/{a}")).await;
    assert_eq!(open.body["exam"]["locked"], false);
    let post = |path: &str| {
        let path = format!("/v1/exams/{a}/{path}");
        async move { f.w.post(&path, &f.admin, &json!({})).await }
    };
    assert_eq!(post("unpublish").await.status, StatusCode::OK);
    let fixed = save(f, &f.admin, &a, json!([cell(&m, &f.kids[1], json!(85))])).await;
    assert_eq!(fixed.body, json!({"saved": 1}), "{}", fixed.body);
    assert_eq!(post("publish").await.status, StatusCode::OK);
    let trail = activity(f, &a).await;
    let kinds: Vec<&str> = trail.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "exam.marks_changed",
            "exam.marks_changed",
            "exam.published",
            "exam.unpublished",
            "exam.marks_corrected",
            "exam.published"
        ]
    );
    assert_eq!(trail[4].1["correctsVersion"], 1);
    assert_eq!(trail[5].1["version"], 2);
    let again =
        f.w.post(
            &format!("/v1/academic-years/{year}/close"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from exam_student where exam_id = '{a}'"
        ))
        .await,
        4,
        "a year closed again keeps the list it wrote"
    );
    let sheet = get(f, &f.admin, &format!("/v1/exams/{a}/results")).await;
    assert_eq!(sheet.body["results"].as_array().unwrap().len(), 4);
    assert_eq!(sheet.body["results"][1]["marks"][&m]["marks"], 85);
}

/// The running year is made old enough to close and closed through the academic route; returns its id.
async fn close_the_year(f: &Fx) -> String {
    let year: String = sqlx::query_scalar("select id from academic_year where status = 'current'")
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    sqlx::query(
        "update academic_year set start_date = (now() at time zone 'utc')::date - 400,
                end_date = (now() at time zone 'utc')::date - 40 where id = $1",
    )
    .bind(&year)
    .execute(&f.w.owner)
    .await
    .unwrap();
    let closed =
        f.w.post(
            &format!("/v1/academic-years/{year}/close"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(closed.status, StatusCode::OK, "{}", closed.body);
    year
}

async fn races_and_rollbacks(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    fill(f, &a, &m, [json!(90), json!(80), json!(70), json!(60)]).await;
    fill(f, &a, &e, [json!(50), json!(50), json!(50), json!(50)]).await;
    sqlx::raw_sql("create function slow_exam() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$; create trigger slow_exam before update on exam for each row execute function slow_exam();").execute(&f.w.owner).await.unwrap();
    let results = support::join_all(4, |_| async {
        f.w.post(&format!("/v1/exams/{a}/publish"), &f.admin, &json!({}))
            .await
    })
    .await;
    let ok = results
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    let conflict = results
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .count();
    assert_eq!(
        (ok, conflict),
        (1, 3),
        "one publishes, the others are told it is done"
    );
    assert_eq!(
        f.w.count("select count(*) from record_activity where kind = 'exam.published'")
            .await,
        1
    );
    sqlx::raw_sql("drop trigger slow_exam on exam")
        .execute(&f.w.owner)
        .await
        .unwrap();

    f.w.post(&format!("/v1/exams/{a}/unpublish"), &f.admin, &json!({}))
        .await;
    sqlx::raw_sql("create function refuse_trail() returns trigger language plpgsql as $$ begin if new.kind like 'exam.marks%' then raise exception 'forced'; end if; return new; end $$; create trigger refuse_trail before insert on record_activity for each row execute function refuse_trail();").execute(&f.w.owner).await.unwrap();
    let failed = save(
        f,
        &f.admin,
        &a,
        json!([
            cell(&m, &f.kids[0], json!(5)),
            cell(&m, &f.kids[1], json!(""))
        ]),
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        f.w.count(&format!(
            "select marks from exam_mark where paper_id = '{m}' and student_id = '{}'",
            f.kids[0]
        ))
        .await,
        90,
        "the marks and the trail stand or fall together"
    );
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from exam_mark where paper_id = '{m}' and student_id = '{}'",
            f.kids[1]
        ))
        .await,
        1
    );
}

async fn tenants_never_meet(f: &Fx) {
    let (a, m, _) = term_one(f).await;
    fill(f, &a, &m, [json!(1), json!(2), json!(3), json!(4)]).await;
    let bare = f.w.without_rls();
    for w in [&f.w, &bare] {
        for (method, path, body) in [
            ("GET", format!("/v1/exams/{a}"), None),
            (
                "PATCH",
                format!("/v1/exams/{a}"),
                Some(json!({"name": "x"})),
            ),
            ("GET", format!("/v1/exams/{a}/marks"), None),
            (
                "POST",
                format!("/v1/exams/{a}/marks"),
                Some(json!({"entries": [cell(&m, &f.kids[0], json!(1))]})),
            ),
            ("GET", format!("/v1/exams/{a}/results"), None),
            ("POST", format!("/v1/exams/{a}/publish"), Some(json!({}))),
            ("POST", format!("/v1/exams/{a}/unpublish"), Some(json!({}))),
            (
                "POST",
                format!("/v1/exams/{a}/papers"),
                Some(json!({"subjectId": f.maths})),
            ),
            (
                "PATCH",
                format!("/v1/exams/{a}/papers/{m}"),
                Some(json!({"maxMarks": 5})),
            ),
            (
                "POST",
                format!("/v1/exams/{a}/papers/delete"),
                Some(json!({"ids": [m]})),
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
            send(w, "GET", "/v1/exams", &f.owner_b, None).await.body["total"],
            0
        );
    }
    assert_eq!(f.w.count("select count(*) from exam_mark").await, 4);
}

async fn papers_added_together_are_numbered_once(f: &Fx) {
    let made = exam_for(f, "Race", &[&f.class5], json!({"subjectIds": []})).await;
    let a = made.body["exams"][0]["id"].as_str().unwrap().to_owned();
    sqlx::raw_sql("create function slow_paper() returns trigger language plpgsql as $$ begin perform pg_sleep(0.25); return new; end $$; create trigger slow_paper before insert on exam_paper for each row execute function slow_paper();").execute(&f.w.owner).await.unwrap();
    let both = support::join_all(2, |i| {
        let subject = if i == 0 {
            f.maths.clone()
        } else {
            f.english.clone()
        };
        let path = format!("/v1/exams/{a}/papers");
        async move {
            f.w.post(&path, &f.admin, &json!({"subjectId": subject}))
                .await
        }
    })
    .await;
    assert!(both.iter().all(|r| r.status == StatusCode::CREATED));
    let positions: String = sqlx::query_scalar(
        "select string_agg(position::text, ',' order by position) from exam_paper where exam_id = $1",
    )
    .bind(&a)
    .fetch_one(&f.w.owner)
    .await
    .unwrap();
    assert_eq!(
        positions, "0,1",
        "two papers added at once are still numbered one after the other"
    );

    let other = exam_for(f, "Race two", &[&f.class5], json!({"subjectIds": []})).await;
    let b = other.body["exams"][0]["id"].as_str().unwrap().to_owned();
    let same = support::join_all(4, |_| {
        let path = format!("/v1/exams/{b}/papers");
        async move {
            f.w.post(&path, &f.admin, &json!({"subjectId": f.maths}))
                .await
        }
    })
    .await;
    let made = same
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let refused: Vec<String> = same
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .map(detail)
        .collect();
    assert_eq!(made, 1);
    assert_eq!(refused, ["That {subject} is already in this {exam}."; 3]);
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from exam_paper where exam_id = '{b}'"
        ))
        .await,
        1
    );
}

async fn marks_and_publishing_do_not_cross(f: &Fx) {
    let (a, m, e) = term_one(f).await;
    fill(f, &a, &m, [json!(90), json!(80), json!(70), json!(60)]).await;
    fill(f, &a, &e, [json!(50), json!(50), json!(50), json!(50)]).await;
    sqlx::raw_sql("create function slow_mark() returns trigger language plpgsql as $$ begin perform pg_sleep(0.4); return new; end $$; create trigger slow_mark before update on exam_mark for each row execute function slow_mark();").execute(&f.w.owner).await.unwrap();
    let replies = support::join_all(2, |i| {
        let (a, m, kid) = (a.clone(), m.clone(), f.kids[0].clone());
        async move {
            if i == 0 {
                save(f, &f.admin, &a, json!([cell(&m, &kid, json!(10))])).await
            } else {
                f.w.post(&format!("/v1/exams/{a}/publish"), &f.admin, &json!({}))
                    .await
            }
        }
    })
    .await;
    assert!(
        replies.iter().any(|r| r.status == StatusCode::OK),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        f.w.count("select count(*) from exam where status = 'published'")
            .await,
        1
    );
    let trail = activity(f, &a).await;
    let published = trail
        .iter()
        .find(|(kind, _)| kind == "exam.published")
        .unwrap();
    let shown = published.1["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["studentId"] == json!(f.kids[0]))
        .unwrap()["total"]
        .clone();
    let stored =
        f.w.count(&format!(
            "select sum(marks) from exam_mark where student_id = '{}'",
            f.kids[0]
        ))
        .await;
    assert_eq!(
        shown,
        json!(stored),
        "what was published is what the marks said when it was: no mark slipped in beside it"
    );
}

async fn failures_leave_nothing_behind(f: &Fx) {
    let (exams, years) = (
        f.w.count("select count(*) from exam").await,
        f.w.count("select count(*) from academic_year").await,
    );
    sqlx::raw_sql("create function refuse_paper() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$; create trigger refuse_paper before insert on exam_paper for each row execute function refuse_paper();").execute(&f.w.owner).await.unwrap();
    let failed = exam_for(
        f,
        "Doomed",
        &[&f.class5, &f.class6],
        json!({"subjectIds": [f.maths]}),
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        (
            f.w.count("select count(*) from exam").await,
            f.w.count("select count(*) from academic_year").await
        ),
        (exams, years),
        "an exam set up with a paper that cannot be written is not set up"
    );
    sqlx::raw_sql("drop trigger refuse_paper on exam_paper")
        .execute(&f.w.owner)
        .await
        .unwrap();

    let (a, m, e) = term_one(f).await;
    fill(f, &a, &m, [json!(90), json!(80), json!(70), json!(60)]).await;
    fill(f, &a, &e, [json!(50), json!(50), json!(50), json!(50)]).await;
    sqlx::raw_sql("create function refuse_trail() returns trigger language plpgsql as $$ begin if new.kind in ('exam.published', 'exam.deleted') then raise exception 'forced'; end if; return new; end $$; create trigger refuse_trail before insert on record_activity for each row execute function refuse_trail();").execute(&f.w.owner).await.unwrap();
    let publish =
        f.w.post(&format!("/v1/exams/{a}/publish"), &f.admin, &json!({}))
            .await;
    assert_eq!(publish.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        f.w.count("select count(*) from exam where status = 'published'")
            .await,
        0,
        "results whose trail cannot be written are not published"
    );
    let delete =
        f.w.post("/v1/exams/delete", &f.admin, &json!({"ids": [a]}))
            .await;
    assert_eq!(delete.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        (
            f.w.count(&format!("select count(*) from exam where id = '{a}'"))
                .await,
            f.w.count("select count(*) from exam_mark").await
        ),
        (1, 8),
        "an exam whose deletion cannot be recorded is kept with its marks"
    );
}

async fn a_save_sent_twice_is_one_change(f: &Fx) {
    let (a, m, _) = term_one(f).await;
    let body = json!([
        cell(&m, &f.kids[0], json!(75)),
        cell(&m, &f.kids[1], json!("A"))
    ]);
    let first = save(f, &f.admin, &a, body.clone()).await;
    let again = save(f, &f.admin, &a, body).await;
    assert_eq!(
        (first.body.clone(), again.body),
        (json!({"saved": 2}), json!({"saved": 2}))
    );
    let trail = activity(f, &a).await;
    assert_eq!(
        trail
            .iter()
            .filter(|(k, _)| k == "exam.marks_changed")
            .count(),
        1,
        "the retry changed nothing, so it wrote nothing"
    );
    assert_eq!(f.w.count("select count(*) from exam_mark").await, 2);
}

/// Every route of the module in the route map asks who you are and what you may do.
async fn every_route_asks_who_you_are(f: &Fx) {
    let map: Value = serde_json::from_str(include_str!("../../route-map.json")).unwrap();
    let routes: Vec<&Value> = map["routes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["module"] == "exams")
        .collect();
    assert_eq!(routes.len(), 16, "the route map lists sixteen exam routes");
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
            "{who}: staff hold no exam permission"
        );
        let deletes = route["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p == "exams.delete");
        let teacher = send(&f.w, method, &path, &f.teacher, body.as_ref()).await;
        assert_eq!(
            teacher.status == StatusCode::FORBIDDEN,
            deletes,
            "{who}: a teacher may view and edit but not delete"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn exams_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(setting_up_exams);
    case!(reading_exams);
    case!(changing_an_exam);
    case!(papers_of_an_exam);
    case!(entering_marks);
    case!(results_and_ranks);
    case!(publishing_and_the_correction_trail);
    case!(deleting_exams);
    case!(a_closed_year_keeps_who_sat);
    case!(races_and_rollbacks);
    case!(tenants_never_meet);
    case!(papers_added_together_are_numbered_once);
    case!(marks_and_publishing_do_not_cross);
    case!(failures_leave_nothing_behind);
    case!(a_save_sent_twice_is_one_change);
    case!(every_route_asks_who_you_are);
}
