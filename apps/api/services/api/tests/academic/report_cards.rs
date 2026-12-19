//! Report cards end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Each case mirrors something the legacy report-card code promises: what a card is made of,
//! who sees which exams, what a teacher may write, when a group's cards are shared, and what the
//! trail keeps of every remark and release.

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

use academics::{A, B, class, learner, section, send, subject};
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
    maths: String,
    kids: Vec<String>,
}

async fn rls(w: &World) {
    for sql in [
        include_str!("../../../../crates/persistence/rls/parts/academic/timetable.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/rollover.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/attendance.sql"),
        include_str!("../../../../crates/persistence/rls/parts/academic/exams.sql"),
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
    sqlx::query("update workspace set name = 'Greenfield School', city = 'Pune' where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let (_, admin) = w.staff_member(A, "admin", "admin").await;
    let (_, teacher) = w.staff_member(A, "teacher", "teacher").await;
    let (_, staff) = w.staff_member(A, "staff", "staff").await;
    let class5 = class(&w, A, 1, "Class 5", 0).await;
    let class6 = class(&w, A, 2, "Class 6", 1).await;
    let sec_a = section(&w, &class5, 1, "A").await;
    let maths = subject(&w, A, 1, "Maths").await;
    let mut kids = Vec::new();
    for (n, first, sec) in [
        (1, "Asha", Some(&sec_a)),
        (2, "Bala", Some(&sec_a)),
        (3, "Chitra", None),
        (4, "Dev", None),
    ] {
        kids.push(learner(&w, A, n, first, &class5, sec.map(String::as_str)).await);
    }
    sqlx::query("insert into guardian (id, student_id, name, is_primary) values ('g1', $1, 'Mrs Rao', true), ('g2', $1, 'Mr Rao', false)")
        .bind(&kids[0])
        .execute(&w.owner)
        .await
        .unwrap();
    Fx {
        w,
        admin,
        teacher,
        staff,
        owner_b,
        class5,
        class6,
        maths,
        kids,
    }
}

fn detail(r: &Reply) -> String {
    r.body["detail"].as_str().unwrap_or_default().to_owned()
}

/// An exam of Class 5 with the given marks (one per student, in the order Asha, Bala, Chitra, Dev) in Maths.
async fn exam(f: &Fx, name: &str, start: &str, marks: [u32; 4], publish: bool) -> String {
    let made = f
        .w
        .post(
            "/v1/exams",
            &f.admin,
            &json!({"name": name, "classIds": [f.class5], "subjectIds": [f.maths], "startDate": start, "endDate": start}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let id = made.body["exams"][0]["id"].as_str().unwrap().to_owned();
    let paper = made.body["exams"][0]["papers"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let entries: Vec<Value> = marks
        .iter()
        .enumerate()
        .map(|(i, m)| json!({"paperId": paper, "studentId": f.kids[i], "value": m}))
        .collect();
    let saved =
        f.w.post(
            &format!("/v1/exams/{id}/marks"),
            &f.admin,
            &json!({"entries": entries}),
        )
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    if publish {
        let published =
            f.w.post(&format!("/v1/exams/{id}/publish"), &f.admin, &json!({}))
                .await;
        assert_eq!(published.status, StatusCode::OK, "{}", published.body);
    }
    id
}

async fn year_dates(f: &Fx) -> (String, String, String) {
    sqlx::query_as("select id, start_date::text, end_date::text from academic_year")
        .fetch_one(&f.w.owner)
        .await
        .unwrap()
}

async fn trail(f: &Fx, kind: &str) -> Vec<(String, String, Value)> {
    sqlx::query_as::<_, (String, String, sqlx::types::Json<Value>)>(
        "select target_type, target_id, details from record_activity where kind = $1 order by created_at, id",
    )
    .bind(kind)
    .fetch_all(&f.w.owner)
    .await
    .unwrap()
    .into_iter()
    .map(|(t, i, d)| (t, i, d.0))
    .collect()
}

async fn the_overview(f: &Fx) {
    let none =
        f.w.get(&format!("/v1/report-cards?classId={}", f.class5), &f.admin)
            .await;
    assert_eq!(
        (none.status, detail(&none)),
        (
            StatusCode::NOT_FOUND,
            "There is no {academicYear} yet.".into()
        )
    );
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    exam(f, "Term 2", "2026-04-20", [50, 60, 70, 80], false).await;

    let by_first = f.w.get("/v1/report-cards?first=1", &f.teacher).await;
    assert_eq!(by_first.status, StatusCode::OK, "{}", by_first.body);
    assert_eq!(
        by_first.body["classId"], f.class5,
        "the first group, in class order"
    );
    assert_eq!(by_first.body["className"], "Class 5");
    assert_eq!(by_first.body["term"], Value::Null);
    assert_eq!(by_first.body["released"], Value::Null);
    assert_eq!(by_first.body["year"]["locked"], false);
    let exams: Vec<_> = by_first.body["exams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            format!(
                "{}:{}",
                e["name"].as_str().unwrap(),
                e["status"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        exams,
        ["Term 1:published", "Term 2:draft"],
        "every exam of the group, finished or not"
    );
    let students = by_first.body["students"].as_array().unwrap();
    let names: Vec<_> = students
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Asha Rao", "Bala Rao", "Chitra Rao", "Dev Rao"]);
    assert_eq!(
        students[0],
        json!({"id": f.kids[0], "name": "Asha Rao", "admissionNumber": "A-1", "sectionName": "A", "examCount": 1, "percent": 90, "teacherRemark": "", "principalRemark": ""})
    );
    assert_eq!(students[2]["sectionName"], Value::Null);

    let by_class =
        f.w.get(&format!("/v1/report-cards?classId={}", f.class6), &f.admin)
            .await;
    assert_eq!(
        (
            by_class.body["students"].clone(),
            by_class.body["exams"].clone()
        ),
        (json!([]), json!([]))
    );
    let words = |r: Reply| (r.status, detail(&r));
    assert_eq!(
        words(f.w.get("/v1/report-cards", &f.admin).await),
        (StatusCode::BAD_REQUEST, "Choose a group.".into())
    );
    assert_eq!(
        words(
            f.w.get(
                &format!("/v1/report-cards?classId={}", academics::uid(9)),
                &f.admin
            )
            .await
        ),
        (StatusCode::NOT_FOUND, "That group was not found.".into())
    );
    assert_eq!(
        words(
            f.w.get(
                &format!("/v1/report-cards?classId={}&yearId=nope", f.class5),
                &f.admin
            )
            .await
        ),
        (
            StatusCode::NOT_FOUND,
            "That {academicYear} was not found.".into()
        )
    );
    assert_eq!(
        words(
            f.w.get(
                &format!("/v1/report-cards?classId={}&termId=nope", f.class5),
                &f.admin
            )
            .await
        ),
        (
            StatusCode::NOT_FOUND,
            "That {term} was not found in this year.".into()
        )
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/report-cards?classId={}", f.class5),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.get(&format!("/v1/report-cards?classId={}", f.class5), &f.staff)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        f.w.get(
            &format!(
                "/v1/report-cards?classId={}&first={}",
                f.class5,
                "x".repeat(21)
            ),
            &f.admin
        )
        .await
        .body["detail"],
        "first must be shorter than or equal to 20 characters"
    );

    let (year, _, _) = year_dates(f).await;
    let term = "00000000-0000-4000-a000-000000009001";
    sqlx::query("insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date) values ($1, $2, 'Term 1', 'term', 1, $3::date, $4::date)")
        .bind(term)
        .bind(&year)
        .bind("2026-03-30")
        .bind("2026-04-10")
        .execute(&f.w.owner)
        .await
        .unwrap();
    let in_term =
        f.w.get(
            &format!("/v1/report-cards?classId={}&termId={term}", f.class5),
            &f.admin,
        )
        .await;
    assert_eq!(in_term.body["term"]["name"], "Term 1");
    let exams: Vec<_> = in_term.body["exams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        exams,
        ["Term 1"],
        "only the exams that start inside the term"
    );
    let asked =
        f.w.get(
            &format!("/v1/report-cards?classId={}&yearId={year}", f.class5),
            &f.admin,
        )
        .await;
    assert_eq!(asked.status, StatusCode::OK);
}

async fn a_students_card(f: &Fx) {
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    exam(f, "Term 2", "2026-04-20", [50, 60, 70, 80], false).await;
    let (_, start, _) = year_dates(f).await;
    sqlx::query("insert into attendance_record (id, workspace_id, student_id, date, status) values ('r1', $1, $2, $3::date, 'present'), ('r2', $1, $4, $3::date, 'absent')")
        .bind(A)
        .bind(&f.kids[0])
        .bind(&start)
        .bind(&f.kids[1])
        .execute(&f.w.owner)
        .await
        .unwrap();

    let card =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.teacher,
        )
        .await;
    assert_eq!(card.status, StatusCode::OK, "{}", card.body);
    let c = &card.body;
    assert_eq!(c["institution"]["name"], "Greenfield School");
    assert_eq!(c["institution"]["city"], "Pune");
    assert_eq!(c["institution"]["logo"], Value::Null);
    assert_eq!(
        (
            c["student"]["name"].clone(),
            c["student"]["admissionNumber"].clone(),
            c["student"]["className"].clone(),
            c["student"]["sectionName"].clone(),
            c["student"]["classId"].clone()
        ),
        (
            json!("Asha Rao"),
            json!("A-1"),
            json!("Class 5"),
            json!("A"),
            json!(f.class5)
        )
    );
    assert_eq!(
        c["student"]["guardianName"], "Mrs Rao",
        "the primary guardian"
    );
    assert_eq!(
        c["exams"].as_array().unwrap().len(),
        1,
        "a draft exam never reaches a card"
    );
    assert_eq!(c["exams"][0]["exam"]["name"], "Term 1");
    assert_eq!(
        (
            c["exams"][0]["total"].clone(),
            c["exams"][0]["percent"].clone(),
            c["exams"][0]["grade"].clone(),
            c["exams"][0]["rank"].clone(),
            c["exams"][0]["ranked"].clone(),
            c["exams"][0]["passed"].clone()
        ),
        (
            json!(90),
            json!(90),
            json!("A+"),
            json!(1),
            json!(4),
            json!(true)
        )
    );
    assert_eq!(
        c["exams"][0]["subjects"][0],
        json!({"subject": "Maths", "maxMarks": 100, "passMarks": 40, "marks": 90, "absent": false})
    );
    assert_eq!(c["overall"], Value::Null, "one exam is not an overall");
    assert_eq!(c["attendance"]["from"], start);
    let today: String = sqlx::query_scalar("select (now() at time zone 'utc')::date::text")
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    assert_eq!(
        c["attendance"]["to"], today,
        "a year still running is counted up to today"
    );
    assert_eq!(
        (
            c["attendance"]["present"].clone(),
            c["attendance"]["marked"].clone(),
            c["attendance"]["percent"].clone()
        ),
        (json!(1), json!(1), json!(100))
    );
    let bala =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[1]),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            bala.body["attendance"]["absent"].clone(),
            bala.body["attendance"]["percent"].clone()
        ),
        (json!(1), json!(0))
    );
    let dev =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[3]),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            dev.body["attendance"]["marked"].clone(),
            dev.body["attendance"]["percent"].clone(),
            dev.body["student"]["guardianName"].clone()
        ),
        (json!(0), Value::Null, Value::Null)
    );
    assert_eq!(c["remarks"], json!({"teacher": "", "principal": ""}));
    assert_eq!(
        (
            c["outcome"].clone(),
            c["released"].clone(),
            c["term"].clone()
        ),
        (Value::Null, json!(false), Value::Null)
    );

    let three = exam(f, "Term 3", "2026-05-01", [70, 70, 70, 70], true).await;
    let two =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    let exams: Vec<_> = two.body["exams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["exam"]["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(exams, ["Term 1", "Term 3"], "earliest first");
    assert_eq!(
        two.body["overall"],
        json!({"total": 160, "maxTotal": 200, "percent": 80})
    );
    sqlx::query("delete from exam where id = $1")
        .bind(&three)
        .execute(&f.w.owner)
        .await
        .unwrap();

    let words = |r: Reply| (r.status, detail(&r));
    assert_eq!(
        words(
            f.w.get(
                &format!("/v1/report-cards/students/{}", academics::uid(9)),
                &f.admin
            )
            .await
        ),
        (StatusCode::NOT_FOUND, "That {person} was not found.".into())
    );
    assert_eq!(
        f.w.get("/v1/report-cards/students/not-an-id", &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.staff
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        words(
            f.w.get(
                &format!("/v1/report-cards/students/{}?yearId=nope", f.kids[0]),
                &f.admin
            )
            .await
        ),
        (
            StatusCode::NOT_FOUND,
            "That {academicYear} was not found.".into()
        )
    );

    sqlx::query("insert into student_year (id, workspace_id, academic_year_id, student_id, class_id, class_name, section_name, outcome, moved_to) select 'sy1', $1, id, $2, $3, 'Class 5 (that year)', 'A', 'promoted', 'Class 6' from academic_year")
        .bind(A)
        .bind(&f.kids[0])
        .bind(&f.class5)
        .execute(&f.w.owner)
        .await
        .unwrap();
    sqlx::query("update student set class_id = $1, section_id = null where id = $2")
        .bind(&f.class6)
        .bind(&f.kids[0])
        .execute(&f.w.owner)
        .await
        .unwrap();
    let moved =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            moved.body["student"]["className"].clone(),
            moved.body["student"]["classId"].clone(),
            moved.body["outcome"].clone()
        ),
        (
            json!("Class 5 (that year)"),
            json!(f.class5),
            json!({"kind": "promoted", "movedTo": "Class 6"})
        ),
        "where they were that year, and what became of them"
    );
}

async fn a_groups_cards(f: &Fx) {
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    let cards =
        f.w.get(
            &format!("/v1/report-cards/cards?classId={}", f.class5),
            &f.teacher,
        )
        .await;
    assert_eq!(cards.status, StatusCode::OK, "{}", cards.body);
    let list = cards.body["cards"].as_array().unwrap();
    let names: Vec<_> = list
        .iter()
        .map(|c| c["student"]["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Asha Rao", "Bala Rao", "Chitra Rao", "Dev Rao"]);
    assert_eq!(list[0]["student"]["guardianName"], "Mrs Rao");
    assert_eq!(list[1]["exams"][0]["rank"], 2);
    assert_eq!(list[3]["exams"][0]["passed"], true);
    assert!(
        list.iter()
            .all(|c| c["institution"]["name"] == "Greenfield School" && c["released"] == false)
    );
    assert_eq!(
        f.w.get("/v1/report-cards/cards", &f.admin).await.body["detail"],
        "Choose a group.",
        "the first-group shortcut is for the overview only"
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/report-cards/cards?classId={}", f.class5),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let empty =
        f.w.get(
            &format!("/v1/report-cards/cards?classId={}", f.class6),
            &f.admin,
        )
        .await;
    assert_eq!(empty.body, json!({"cards": []}));

    // The year closes and the class moves up: the cards are still the ones of the students who sat.
    sqlx::query("insert into exam_student (exam_id, student_id) select e.id, s.id from exam e join student s on s.class_id = e.class_id")
        .execute(&f.w.owner)
        .await
        .unwrap();
    sqlx::query(
        "update academic_year set status = 'completed', closed_at = now() at time zone 'utc'",
    )
    .execute(&f.w.owner)
    .await
    .unwrap();
    sqlx::query("update student set class_id = $1")
        .bind(&f.class6)
        .execute(&f.w.owner)
        .await
        .unwrap();
    sqlx::query("update academic_year set start_date = (now() at time zone 'utc')::date - 400, end_date = (now() at time zone 'utc')::date - 10")
        .execute(&f.w.owner)
        .await
        .unwrap();
    let year_end: String = sqlx::query_scalar("select end_date::text from academic_year")
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    let closed =
        f.w.get(
            &format!("/v1/report-cards/cards?classId={}", f.class5),
            &f.admin,
        )
        .await;
    assert_eq!(
        closed.body["cards"].as_array().unwrap().len(),
        4,
        "who sat is read from what was written down"
    );
    assert_eq!(
        closed.body["cards"][0]["attendance"]["to"], year_end,
        "a finished year is counted to its last day"
    );
    assert_eq!(closed.body["cards"][0]["exams"][0]["rank"], 1);
    let overview =
        f.w.get(&format!("/v1/report-cards?classId={}", f.class5), &f.admin)
            .await;
    assert_eq!(
        (
            overview.body["students"].as_array().unwrap().len(),
            overview.body["year"]["locked"].clone(),
            overview.body["year"]["status"].clone()
        ),
        (4, json!(true), json!("completed"))
    );
    let new_group =
        f.w.get(&format!("/v1/report-cards?classId={}", f.class6), &f.admin)
            .await;
    assert_eq!(
        new_group.body["students"].as_array().unwrap().len(),
        0,
        "a closed year's cards are not given to the next group"
    );
}

async fn remarks(f: &Fx) {
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    let path = format!("/v1/report-cards/students/{}/remarks", f.kids[0]);
    let write = |cookie: &str, body: Value| {
        let (cookie, path) = (cookie.to_owned(), path.clone());
        async move { f.w.patch(&path, &cookie, &body).await }
    };
    let first = write(
        &f.teacher,
        json!({"teacher": "  Good   work\n here ", "principal": "Excellent"}),
    )
    .await;
    assert_eq!(
        (first.status, first.body.clone()),
        (
            StatusCode::OK,
            json!({"teacher": "Good work here", "principal": "Excellent"})
        )
    );
    let partial = write(&f.admin, json!({"teacher": "Keep it up"})).await;
    assert_eq!(
        partial.body,
        json!({"teacher": "Keep it up", "principal": "Excellent"}),
        "what is left out stays"
    );
    let same = write(&f.admin, json!({"teacher": "Keep it up"})).await;
    assert_eq!(same.status, StatusCode::OK);
    let nothing = write(&f.admin, json!({})).await;
    assert_eq!(
        nothing.body,
        json!({"teacher": "Keep it up", "principal": "Excellent"})
    );
    let cleared = write(&f.admin, json!({"principal": ""})).await;
    assert_eq!(cleared.body["principal"], "");

    let blank =
        f.w.patch(
            &format!("/v1/report-cards/students/{}/remarks", f.kids[2]),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(blank.body, json!({"teacher": "", "principal": ""}));
    assert_eq!(
        f.w.count("select count(*) from report_remark").await,
        2,
        "an empty save writes an empty remark, as it did"
    );

    let words = |r: Reply| (r.status, detail(&r));
    assert_eq!(
        words(write(&f.teacher, json!({"teacher": "x".repeat(601)})).await),
        (
            StatusCode::BAD_REQUEST,
            "Keep a remark under 600 characters.".into()
        )
    );
    assert_eq!(
        words(write(&f.teacher, json!({"teacher": 5})).await).1,
        "Keep a remark under 600 characters."
    );
    assert_eq!(
        write(&f.teacher, json!({"teacher": "x".repeat(600)}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        write(&f.staff, json!({"teacher": "x"})).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        write(&f.owner_b, json!({"teacher": "x"})).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.patch(
            &format!("/v1/report-cards/students/{}/remarks", academics::uid(9)),
            &f.admin,
            &json!({"teacher": "x"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let card =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(card.body["remarks"]["teacher"].as_str().unwrap().len(), 600);
    let overview =
        f.w.get(&format!("/v1/report-cards?classId={}", f.class5), &f.admin)
            .await;
    assert_eq!(overview.body["students"][0]["principalRemark"], "");

    let changes = trail(f, "report_card.remarks_changed").await;
    assert_eq!(
        changes.len(),
        4,
        "first, partial, cleared and the long one; saving the same words, nothing, or a blank card is not a change"
    );
    assert_eq!(
        (changes[0].0.as_str(), changes[0].1.as_str()),
        ("student", f.kids[0].as_str())
    );
    assert_eq!(
        changes[0].2["before"],
        json!({"teacher": "", "principal": ""})
    );
    assert_eq!(
        changes[0].2["after"],
        json!({"teacher": "Good work here", "principal": "Excellent"})
    );
    assert_eq!(changes[1].2["before"]["teacher"], "Good work here");
    assert_eq!(changes[1].2["after"]["teacher"], "Keep it up");

    sqlx::query(
        "update academic_year set status = 'completed', closed_at = now() at time zone 'utc'",
    )
    .execute(&f.w.owner)
    .await
    .unwrap();
    let locked = write(&f.admin, json!({"teacher": "Late"})).await;
    assert_eq!(locked.status, StatusCode::CONFLICT);
    assert!(
        detail(&locked).ends_with(" is closed. Reopen it to change its {reportCard.many}."),
        "{}",
        detail(&locked)
    );
}

async fn sharing_the_cards(f: &Fx) {
    let body = json!({"classId": f.class5});
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], false).await;
    let nothing = f.w.post("/v1/report-cards/release", &f.admin, &body).await;
    assert_eq!(
        (nothing.status, detail(&nothing)),
        (
            StatusCode::CONFLICT,
            "There is nothing to share yet: no {exam} of this {group} has its results published."
                .into()
        )
    );
    let published: String = sqlx::query_scalar("select id from exam")
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    f.w.post(
        &format!("/v1/exams/{published}/publish"),
        &f.admin,
        &json!({}),
    )
    .await;

    assert_eq!(
        f.w.post("/v1/report-cards/release", &f.staff, &body)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        f.w.post("/v1/report-cards/release", &f.owner_b, &body)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.post("/v1/report-cards/release", &f.admin, &json!({}))
            .await
            .body["detail"],
        "Choose a group."
    );
    assert_eq!(
        f.w.post("/v1/report-cards/release", &f.admin, &json!({"classId": 5}))
            .await
            .body["detail"],
        "classId must be shorter than or equal to 64 characters"
    );
    let shared =
        f.w.post("/v1/report-cards/release", &f.teacher, &body)
            .await;
    assert_eq!(
        (shared.status, shared.body.clone()),
        (StatusCode::OK, json!({"released": true}))
    );
    let again = f.w.post("/v1/report-cards/release", &f.admin, &body).await;
    assert_eq!(
        again.body,
        json!({"released": true}),
        "sharing twice is sharing once"
    );
    assert_eq!(f.w.count("select count(*) from report_release").await, 1);
    assert_eq!(
        trail(f, "report_card.released").await.len(),
        1,
        "only a change is written down"
    );

    let overview =
        f.w.get(&format!("/v1/report-cards?classId={}", f.class5), &f.admin)
            .await;
    assert_eq!(overview.body["released"]["by"], "Person teacher");
    assert!(
        overview.body["released"]["at"]
            .as_str()
            .unwrap()
            .ends_with('Z')
    );
    let card =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(card.body["released"], true);
    let cards =
        f.w.get(
            &format!("/v1/report-cards/cards?classId={}", f.class5),
            &f.admin,
        )
        .await;
    assert!(
        cards.body["cards"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["released"] == true)
    );

    let back =
        f.w.post("/v1/report-cards/unrelease", &f.admin, &body)
            .await;
    assert_eq!(back.body, json!({"released": false}));
    assert_eq!(
        f.w.post("/v1/report-cards/unrelease", &f.admin, &body)
            .await
            .body,
        json!({"released": false}),
        "taking back what is not shared is fine"
    );
    assert_eq!(f.w.count("select count(*) from report_release").await, 0);
    assert_eq!(trail(f, "report_card.unreleased").await.len(), 1);
    assert_eq!(
        f.w.post("/v1/report-cards/unrelease", &f.staff, &body)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin
        )
        .await
        .body["released"],
        false
    );

    let (year, _, _) = year_dates(f).await;
    let term = "00000000-0000-4000-a000-000000009001";
    sqlx::query("insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date) values ($1, $2, 'Term 1', 'term', 1, $3::date, $4::date)")
        .bind(term)
        .bind(&year)
        .bind("2026-03-01")
        .bind("2026-03-31")
        .execute(&f.w.owner)
        .await
        .unwrap();
    let early =
        f.w.post(
            "/v1/report-cards/release",
            &f.admin,
            &json!({"classId": f.class5, "termId": term}),
        )
        .await;
    assert_eq!(
        early.status,
        StatusCode::CONFLICT,
        "no exam of the group starts inside that term"
    );
    sqlx::query("update academic_period set end_date = '2026-12-31'")
        .execute(&f.w.owner)
        .await
        .unwrap();
    let termly =
        f.w.post(
            "/v1/report-cards/release",
            &f.admin,
            &json!({"classId": f.class5, "termId": term}),
        )
        .await;
    assert_eq!(termly.body, json!({"released": true}));
    let whole_year =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(
        whole_year.body["released"], false,
        "a term's cards are shared apart from the year's"
    );
    let term_card =
        f.w.get(
            &format!("/v1/report-cards/students/{}?termId={term}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(term_card.body["released"], true);

    sqlx::query(
        "update academic_year set status = 'completed', closed_at = now() at time zone 'utc'",
    )
    .execute(&f.w.owner)
    .await
    .unwrap();
    let locked =
        f.w.post("/v1/report-cards/unrelease", &f.admin, &body)
            .await;
    assert_eq!(locked.status, StatusCode::CONFLICT);
    assert!(detail(&locked).ends_with(" is closed. Reopen it to change its {reportCard.many}."));
}

async fn tenants_and_rollbacks(f: &Fx) {
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    let year_a: String = sqlx::query_scalar("select id from academic_year where workspace_id = $1")
        .bind(A)
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    // The other institution has a year and a group of its own, so what it is refused of ours is
    // refused because it is ours and not because it has nothing.
    sqlx::query("insert into academic_year (id, workspace_id, name, start_date, end_date, status, working_week, saturday_off) select 'year-b', w.id, 'B year', '2026-01-01', '2026-12-31', 'current', w.working_week, w.saturday_off from workspace w where w.id = $1")
        .bind(B)
        .execute(&f.w.owner)
        .await
        .unwrap();
    let class_b = class(&f.w, B, 50, "B group", 0).await;
    f.w.post(
        "/v1/report-cards/release",
        &f.admin,
        &json!({"classId": f.class5}),
    )
    .await;
    let bare = f.w.without_rls();
    for w in [&f.w, &bare] {
        for (method, path, body) in [
            (
                "GET",
                format!("/v1/report-cards?classId={}", f.class5),
                None,
            ),
            (
                "GET",
                format!("/v1/report-cards/cards?classId={}", f.class5),
                None,
            ),
            (
                "GET",
                format!("/v1/report-cards/students/{}", f.kids[0]),
                None,
            ),
            (
                "PATCH",
                format!("/v1/report-cards/students/{}/remarks", f.kids[0]),
                Some(json!({"teacher": "x"})),
            ),
            (
                "POST",
                "/v1/report-cards/release".to_owned(),
                Some(json!({"classId": f.class5})),
            ),
            (
                "POST",
                "/v1/report-cards/unrelease".to_owned(),
                Some(json!({"classId": f.class5})),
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
    }
    for w in [&f.w, &bare] {
        let theirs_ours = send(
            w,
            "GET",
            &format!("/v1/report-cards?classId={class_b}&yearId={year_a}"),
            &f.owner_b,
            None,
        )
        .await;
        assert_eq!(
            (theirs_ours.status, detail(&theirs_ours)),
            (
                StatusCode::NOT_FOUND,
                "That {academicYear} was not found.".to_owned()
            ),
            "our year is not theirs to read"
        );
        let ours_theirs = send(
            w,
            "GET",
            &format!("/v1/report-cards?classId={}&yearId=year-b", f.class5),
            &f.owner_b,
            None,
        )
        .await;
        assert_eq!(
            (ours_theirs.status, detail(&ours_theirs)),
            (
                StatusCode::NOT_FOUND,
                "That group was not found.".to_owned()
            )
        );
        let own = send(
            w,
            "GET",
            &format!("/v1/report-cards?classId={class_b}"),
            &f.owner_b,
            None,
        )
        .await;
        assert_eq!(own.status, StatusCode::OK, "{}", own.body);
        assert_eq!(own.body["students"], json!([]));
    }
    assert_eq!(
        f.w.count("select count(*) from report_release").await,
        1,
        "another institution's request changed nothing"
    );

    sqlx::raw_sql("create function refuse_report_trail() returns trigger language plpgsql as $$ begin if new.kind like 'report_card.%' then raise exception 'forced'; end if; return new; end $$; create trigger refuse_report_trail before insert on record_activity for each row execute function refuse_report_trail();").execute(&f.w.owner).await.unwrap();
    let failed =
        f.w.patch(
            &format!("/v1/report-cards/students/{}/remarks", f.kids[0]),
            &f.admin,
            &json!({"teacher": "Lost"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        f.w.count("select count(*) from report_remark").await,
        0,
        "the remark and its trail stand or fall together"
    );
    let release =
        f.w.post(
            "/v1/report-cards/unrelease",
            &f.admin,
            &json!({"classId": f.class5}),
        )
        .await;
    assert_eq!(release.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(f.w.count("select count(*) from report_release").await, 1);
}

async fn a_terms_card_counts_the_terms_days(f: &Fx) {
    exam(f, "Term 1", "2026-04-10", [90, 80, 70, 60], true).await;
    let (year, _, _) = year_dates(f).await;
    let term = "00000000-0000-4000-a000-000000009002";
    sqlx::query("insert into academic_period (id, academic_year_id, name, type, sequence, start_date, end_date) values ($1, $2, 'Term 1', 'term', 1, '2026-04-05', '2026-04-30')")
        .bind(term)
        .bind(&year)
        .execute(&f.w.owner)
        .await
        .unwrap();
    sqlx::query("insert into attendance_record (id, workspace_id, student_id, date, status) values ('t1', $1, $2, '2026-04-02', 'absent'), ('t2', $1, $2, '2026-04-06', 'present'), ('t3', $1, $2, '2026-04-30', 'late'), ('t4', $1, $2, '2026-05-04', 'absent')")
        .bind(A)
        .bind(&f.kids[0])
        .execute(&f.w.owner)
        .await
        .unwrap();
    let counted = |card: &Value| {
        let a = &card["attendance"];
        (
            a["from"].clone(),
            a["to"].clone(),
            a["present"].clone(),
            a["late"].clone(),
            a["absent"].clone(),
            a["marked"].clone(),
        )
    };
    let termly =
        f.w.get(
            &format!("/v1/report-cards/students/{}?termId={term}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(
        counted(&termly.body),
        (
            json!("2026-04-05"),
            json!("2026-04-30"),
            json!(1),
            json!(1),
            json!(0),
            json!(2)
        ),
        "only the days of the term, from its first day to its last"
    );
    let yearly =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(
        yearly.body["attendance"]["marked"], 4,
        "the whole year counts all of them"
    );
    let class =
        f.w.get(
            &format!("/v1/report-cards/cards?classId={}&termId={term}", f.class5),
            &f.admin,
        )
        .await;
    let asha = class.body["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["student"]["id"] == json!(f.kids[0]))
        .unwrap();
    assert_eq!(counted(asha), counted(&termly.body));
}

/// Every route of the module in the route map asks who you are and what you may do.
async fn every_route_asks_who_you_are(f: &Fx) {
    let map: Value = serde_json::from_str(include_str!("../../route-map.json")).unwrap();
    let routes: Vec<&Value> = map["routes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["module"] == "report-cards")
        .collect();
    assert_eq!(
        routes.len(),
        6,
        "the route map lists six report-card routes"
    );
    let id = academics::uid(1);
    let (_, parent) = f.w.staff_member(A, "route-parent", "guardian").await;
    let (_, nobody) = f.w.person("route-nobody").await;
    for route in routes {
        let (method, template) = (
            route["method"].as_str().unwrap(),
            route["path"].as_str().unwrap(),
        );
        let path = template.replace("{id}", &id);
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
        let teacher = send(&f.w, method, &path, &f.teacher, body.as_ref()).await;
        assert_ne!(
            teacher.status,
            StatusCode::FORBIDDEN,
            "{who}: a teacher holds exams.view and exams.edit"
        );
    }
}

async fn remarks_written_together_are_all_kept(f: &Fx) {
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    sqlx::raw_sql("create function slow_remark() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$; create trigger slow_remark before insert on report_remark for each row execute function slow_remark();").execute(&f.w.owner).await.unwrap();
    let path = format!("/v1/report-cards/students/{}/remarks", f.kids[0]);
    let replies = support::join_all(3, |i| {
        let path = path.clone();
        async move {
            let body = match i {
                1 => json!({"principal": "Head's words"}),
                _ => json!({"teacher": "Teacher's words"}),
            };
            f.w.patch(&path, &f.admin, &body).await
        }
    })
    .await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        replies.iter().map(|r| &r.body).collect::<Vec<_>>()
    );
    assert_eq!(
        f.w.count("select count(*) from report_remark").await,
        1,
        "one card, one row"
    );
    let after =
        f.w.get(
            &format!("/v1/report-cards/students/{}", f.kids[0]),
            &f.admin,
        )
        .await;
    assert_eq!(
        after.body["remarks"],
        json!({"teacher": "Teacher's words", "principal": "Head's words"}),
        "each writer's part is kept, whoever got there first"
    );
    let changed = trail(f, "report_card.remarks_changed").await;
    assert_eq!(
        changed.len(),
        2,
        "the repeat of the same words changed nothing"
    );
}

async fn sharing_at_once_shares_once(f: &Fx) {
    exam(f, "Term 1", "2026-04-01", [90, 80, 70, 60], true).await;
    sqlx::raw_sql("create function slow_release() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$; create trigger slow_release before insert on report_release for each row execute function slow_release();").execute(&f.w.owner).await.unwrap();
    let replies = support::join_all(4, |_| async {
        f.w.post(
            "/v1/report-cards/release",
            &f.admin,
            &json!({"classId": f.class5}),
        )
        .await
    })
    .await;
    assert!(
        replies
            .iter()
            .all(|r| r.status == StatusCode::OK && r.body == json!({"released": true}))
    );
    assert_eq!(f.w.count("select count(*) from report_release").await, 1);
    assert_eq!(
        trail(f, "report_card.released").await.len(),
        1,
        "only the request that shared the cards says so"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn report_cards_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(the_overview);
    case!(a_students_card);
    case!(a_groups_cards);
    case!(remarks);
    case!(sharing_the_cards);
    case!(tenants_and_rollbacks);
    case!(remarks_written_together_are_all_kept);
    case!(sharing_at_once_shares_once);
    case!(a_terms_card_counts_the_terms_days);
    case!(every_route_asks_who_you_are);
}
