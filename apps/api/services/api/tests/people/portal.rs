//! The parent portal end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. A parent reaches only the students whose guardian record carries their
//! verified address, sees a month of attendance, fees and receipts, the week's lessons, the results
//! the school published and the report cards it shared, and the school's side invites guardians to
//! the portal and takes their access away.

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
use kit::{A, Fx, Person, calm, fail_inserts, guardian, uuid};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::Reply;

fn detail(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

async fn get_as(fx: &Fx, path: &str, who: &Person) -> Reply {
    fx.world.get(path, &who.cookie).await
}

async fn post_as(fx: &Fx, path: &str, who: &Person, body: Value) -> Reply {
    fx.world.post(path, &who.cookie, &body).await
}

async fn sql(fx: &Fx, statement: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(statement.to_owned()))
        .execute(&fx.world.owner)
        .await
        .unwrap();
}

async fn today(fx: &Fx) -> String {
    sqlx::query_scalar("select (now() at time zone 'utc')::date::text")
        .fetch_one(&fx.world.owner)
        .await
        .unwrap()
}

/// Dev: a student with no class, whose guardian is the father.
const DEV: &str = "00000000-0000-4000-0002-000000000009";

async fn seed(fx: &Fx) {
    guardian(&fx.world, DEV, "Father", "u-father@example.test").await;
}

async fn seed_student(fx: &Fx) {
    sqlx::query("insert into student (id, workspace_id, first_name, last_name, admission_number) values ($1, $2, 'Dev', 'Rao', 'A-9')")
        .bind(DEV).bind(A).execute(&fx.world.owner).await.unwrap();
    seed(fx).await;
}

async fn the_parent_their_school_and_their_children(fx: &Fx) {
    let me = get_as(fx, "/v1/portal/me", &fx.mother).await;
    assert_eq!(me.status, StatusCode::OK, "{}", me.body);
    assert_eq!(me.body["parentName"], json!("Person mother"));
    assert_eq!(
        me.body["school"],
        json!({"name": "Synthetic w-aaaaaaaa", "logo": null, "phone": "", "email": "", "address": "", "currency": "USD", "timezone": "UTC"})
    );
    assert_eq!(
        me.body["children"],
        json!([{"id": fx.asha, "name": "Asha Rao", "admissionNumber": null, "className": "Class A", "sectionName": null, "relation": me.body["children"][0]["relation"]}])
    );
    let father = get_as(fx, "/v1/portal/me", &fx.father).await;
    let names: Vec<&str> = father.body["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["Asha Rao", "Dev Rao"],
        "by name, whoever the address is on"
    );
    let child = get_as(fx, &format!("/v1/portal/children/{}", fx.asha), &fx.mother).await;
    assert_eq!(
        (child.status, child.body["child"]["name"].clone()),
        (StatusCode::OK, json!("Asha Rao"))
    );
    for other in [
        get_as(fx, &format!("/v1/portal/children/{}", fx.asha), &fx.balas).await,
        get_as(
            fx,
            &format!("/v1/portal/children/{}", fx.chitra),
            &fx.mother,
        )
        .await,
        get_as(fx, "/v1/portal/children/nope", &fx.mother).await,
    ] {
        assert_eq!(
            (other.status, other.code()),
            (StatusCode::NOT_FOUND, "not-found")
        );
    }
    assert_eq!(
        detail(&get_as(fx, &format!("/v1/portal/children/{}", fx.asha), &fx.balas).await),
        "That {person} was not found."
    );
}

async fn only_a_verified_parent_gets_in(fx: &Fx) {
    for path in [
        "/v1/portal/me",
        "/v1/portal/overview",
        "/v1/portal/notices",
        "/v1/portal/messages",
    ] {
        let staff = get_as(fx, path, &fx.author).await;
        assert_eq!(
            (staff.status, detail(&staff)),
            (StatusCode::FORBIDDEN, "That is for {parent.many}."),
            "{path}"
        );
        assert_eq!(
            fx.world.call("GET", path, None, &[], None).await.status,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    sqlx::query("update \"user\" set email_verified = false where id = $1")
        .bind(&fx.balas.user)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let unverified = get_as(fx, "/v1/portal/me", &fx.balas).await;
    assert_eq!(
        (unverified.status, detail(&unverified)),
        (StatusCode::FORBIDDEN, "Verify your email address first.")
    );
    sqlx::query("update \"user\" set email_verified = true where id = $1")
        .bind(&fx.balas.user)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    // The address on the guardian record is the link: change it and the access ends.
    sqlx::query("update guardian set email = 'changed@example.test' where student_id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let none = get_as(fx, "/v1/portal/me", &fx.balas).await;
    assert_eq!(none.body["children"], json!([]));
    assert_eq!(
        get_as(fx, &format!("/v1/portal/children/{}", fx.bala), &fx.balas)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get_as(fx, "/v1/portal/notices", &fx.balas).await.body,
        json!({"notices": [], "total": 0})
    );
    sqlx::query("update guardian set email = 'U-Balas@Example.Test ' where student_id = $1")
        .bind(&fx.bala)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        get_as(fx, &format!("/v1/portal/children/{}", fx.bala), &fx.balas)
            .await
            .status,
        StatusCode::OK,
        "capitals and spaces do not matter"
    );
}

async fn attendance_is_a_month_of_marks(fx: &Fx) {
    let now = today(fx).await;
    let month = &now[..7];
    let last_month: String = sqlx::query_scalar(
        "select to_char((now() at time zone 'utc')::date - interval '45 days', 'YYYY-MM')",
    )
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    for (n, (date, status, note)) in [
        (format!("{month}-01"), "present", ""),
        (format!("{month}-02"), "absent", "fever"),
        (format!("{month}-03"), "late", ""),
        (format!("{month}-04"), "leave", "trip"),
        (format!("{last_month}-10"), "absent", "old"),
    ]
    .iter()
    .enumerate()
    {
        sqlx::query("insert into attendance_record (id, workspace_id, student_id, date, status, note) values ($1, $2, $3, $4::date, $5, $6)")
            .bind(uuid(4, u32::try_from(n).unwrap())).bind(A).bind(&fx.asha).bind(date).bind(status).bind(note)
            .execute(&fx.world.owner).await.unwrap();
    }
    sqlx::query("insert into attendance_record (id, workspace_id, student_id, date, status) values ($1, $2, $3, $4::date, 'absent')")
        .bind(uuid(4, 99)).bind(A).bind(&fx.bala).bind(format!("{month}-01")).execute(&fx.world.owner).await.unwrap();
    let path = format!("/v1/portal/children/{}/attendance", fx.asha);
    let here = get_as(fx, &path, &fx.mother).await;
    assert_eq!(here.status, StatusCode::OK, "{}", here.body);
    assert_eq!(
        (here.body["month"].clone(), here.body["today"].clone()),
        (json!(month), json!(now))
    );
    assert_eq!(
        here.body["counts"],
        json!({"present": 1, "late": 1, "absent": 1, "leave": 1, "marked": 4, "percent": 50})
    );
    let days: Vec<(&str, &str, &str)> = here.body["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["date"].as_str().unwrap(),
                d["status"].as_str().unwrap(),
                d["note"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(days[0], (format!("{month}-01").as_str(), "present", ""));
    assert_eq!(days.len(), 4, "only this month's, only this child's");
    let before = get_as(fx, &format!("{path}?month={last_month}"), &fx.mother).await;
    assert_eq!(before.body["counts"]["absent"], json!(1));
    assert_eq!(
        get_as(fx, &format!("{path}?month="), &fx.mother).await.body["month"],
        json!(month),
        "blank is this month"
    );
    for bad in ["2026-13", "1999-12", "abcdefg", "2026-1"] {
        let r = get_as(fx, &format!("{path}?month={bad}"), &fx.mother).await;
        assert_eq!(
            (r.status, detail(&r)),
            (StatusCode::BAD_REQUEST, "Choose a month."),
            "{bad}"
        );
    }
    let long = get_as(fx, &format!("{path}?month=2026-10-0101"), &fx.mother).await;
    assert_eq!(
        (long.status, detail(&long)),
        (
            StatusCode::BAD_REQUEST,
            "month must be shorter than or equal to 10 characters"
        )
    );
    assert_eq!(
        get_as(fx, &path, &fx.balas).await.status,
        StatusCode::NOT_FOUND
    );
    let empty = get_as(
        fx,
        &format!("/v1/portal/children/{}/attendance", fx.bala),
        &fx.balas,
    )
    .await;
    assert_eq!(
        empty.body["counts"],
        json!({"present": 0, "late": 0, "absent": 1, "leave": 0, "marked": 1, "percent": 0}),
        "{}",
        empty.body
    );
    let blank = get_as(
        fx,
        &format!("/v1/portal/children/{DEV}/attendance"),
        &fx.father,
    )
    .await;
    assert_eq!(
        blank.body["counts"]["percent"],
        Value::Null,
        "no marks, no percentage"
    );
}

async fn fees_and_receipts(fx: &Fx) {
    fx.world
        .charge(A, &fx.asha, 1, "Tuition term 1", 3000, "2020-01-01")
        .await;
    fx.world
        .charge(A, &fx.asha, 2, "Tuition term 2", 5000, "2099-01-01")
        .await;
    let fees = get_as(
        fx,
        &format!("/v1/portal/children/{}/fees", fx.asha),
        &fx.mother,
    )
    .await;
    assert_eq!(fees.status, StatusCode::OK, "{}", fees.body);
    assert_eq!(
        (
            fees.body["owed"].clone(),
            fees.body["overdue"].clone(),
            fees.body["currency"].clone()
        ),
        (json!(8000), json!(3000), json!("USD"))
    );
    let statuses: Vec<(&str, &str, i64)> = fees.body["charges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["name"].as_str().unwrap(),
                c["status"].as_str().unwrap(),
                c["balance"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        statuses,
        [
            ("Tuition term 1", "overdue", 3000),
            ("Tuition term 2", "unpaid", 5000)
        ]
    );
    assert!(
        fees.body["charges"][0].get("studentId").is_none()
            && fees.body["charges"][0].get("discountNote").is_none(),
        "a parent sees no more than the legacy showed"
    );
    let paid = post_as(
        fx,
        "/v1/fees/payments",
        &fx.admin,
        json!({"studentId": fx.asha, "amount": 3500, "method": "cash", "reference": "R-1"}),
    )
    .await;
    assert_eq!(paid.status, StatusCode::CREATED, "{}", paid.body);
    let payment = paid.body["receipt"]["id"].as_str().unwrap().to_owned();
    let after = get_as(
        fx,
        &format!("/v1/portal/children/{}/fees", fx.asha),
        &fx.mother,
    )
    .await;
    assert_eq!(
        (after.body["owed"].clone(), after.body["overdue"].clone()),
        (json!(4500), json!(0))
    );
    assert_eq!(after.body["payments"][0]["amount"], json!(3500));
    assert_eq!(
        (
            after.body["payments"][0]["voided"].clone(),
            after.body["payments"][0]["reference"].clone(),
            after.body["payments"][0]["receiptNumber"].clone()
        ),
        (json!(false), json!("R-1"), json!(1))
    );
    assert!(after.body["payments"][0].get("studentName").is_none());
    let receipt = get_as(fx, &format!("/v1/portal/receipts/{payment}"), &fx.mother).await;
    assert_eq!(
        (
            receipt.status,
            receipt.body["receipt"]["amount"].clone(),
            receipt.body["receipt"]["studentName"].clone()
        ),
        (StatusCode::OK, json!(3500), json!("Asha Rao")),
        "{}",
        receipt.body
    );
    assert_eq!(
        get_as(fx, &format!("/v1/portal/receipts/{payment}"), &fx.father)
            .await
            .status,
        StatusCode::OK,
        "a guardian of the same child"
    );
    for (who, why) in [
        (&fx.balas, "another family"),
        (&fx.mother_b, "another institution"),
    ] {
        let r = get_as(fx, &format!("/v1/portal/receipts/{payment}"), who).await;
        assert_eq!(
            (r.status, detail(&r)),
            (StatusCode::NOT_FOUND, "That receipt was not found."),
            "{why}"
        );
    }
    let nowhere = get_as(
        fx,
        &format!("/v1/portal/receipts/{}", uuid(8, 8)),
        &fx.mother,
    )
    .await;
    assert_eq!(nowhere.status, StatusCode::NOT_FOUND);
    assert_eq!(
        get_as(
            fx,
            &format!("/v1/portal/children/{}/fees", fx.asha),
            &fx.balas
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get_as(fx, &format!("/v1/portal/children/{DEV}/fees"), &fx.father)
            .await
            .body["owed"],
        json!(0)
    );
    sql(
        fx,
        &format!(
            "update fee_payment set voided_at = now() at time zone 'utc' where id = '{payment}'"
        ),
    )
    .await;
    let voided = get_as(
        fx,
        &format!("/v1/portal/children/{}/fees", fx.asha),
        &fx.mother,
    )
    .await;
    assert_eq!(
        (
            voided.body["payments"][0]["voided"].clone(),
            voided.body["owed"].clone()
        ),
        (json!(true), json!(8000))
    );
}

async fn the_week_of_lessons(fx: &Fx) {
    sql(fx, &format!(
        "insert into period (id, workspace_id, name, start_time, end_time, is_break) values
           ('p-2', '{A}', 'Break', '09:00', '09:30', true), ('p-1', '{A}', 'Period 1', '08:00', '09:00', false);
         insert into subject (id, workspace_id, name) values ('s-1', '{A}', 'Maths'), ('s-2', '{A}', 'Art');
         insert into timetable_entry (id, workspace_id, class_id, day, period_id, subject_id, teacher_id, room) values
           ('t-1', '{A}', '{ca}', 'mon', 'p-1', 's-1', '{teacher}', 'R1'),
           ('t-2', '{A}', '{cb}', 'mon', 'p-1', 's-2', null, 'R2');", ca = fx.class_a, cb = fx.class_b, teacher = fx.author.member)).await;
    let week = get_as(
        fx,
        &format!("/v1/portal/children/{}/timetable", fx.asha),
        &fx.mother,
    )
    .await;
    assert_eq!(week.status, StatusCode::OK, "{}", week.body);
    assert_eq!(week.body["placed"], json!(true));
    assert_eq!(
        week.body["lessons"],
        json!([{"day": "mon", "periodId": "p-1", "subject": "Maths", "teacher": "Person author", "room": "R1"}])
    );
    let periods: Vec<&str> = week.body["periods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(periods, ["Period 1", "Break"], "by start time");
    assert_eq!(week.body["periods"][1]["isBreak"], json!(true));
    assert!(
        week.body["days"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d == "mon")
    );
    let bala = get_as(
        fx,
        &format!("/v1/portal/children/{}/timetable", fx.bala),
        &fx.balas,
    )
    .await;
    assert_eq!(bala.body["lessons"][0]["subject"], json!("Art"));
    assert_eq!(bala.body["lessons"][0]["teacher"], Value::Null);
    let unplaced = get_as(
        fx,
        &format!("/v1/portal/children/{DEV}/timetable"),
        &fx.father,
    )
    .await;
    assert_eq!(
        (
            unplaced.body["placed"].clone(),
            unplaced.body["lessons"].clone()
        ),
        (json!(false), json!([]))
    );
    assert_eq!(unplaced.body["periods"].as_array().unwrap().len(), 2);
    assert_eq!(
        get_as(
            fx,
            &format!("/v1/portal/children/{}/timetable", fx.asha),
            &fx.balas
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn results_and_the_report_card_wait_for_the_school(fx: &Fx) {
    sql(fx, &format!(
        "insert into academic_year (id, workspace_id, name, start_date, end_date, status) values ('y-1', '{A}', '2026-27', '2026-01-01', '2026-12-31', 'current');
         insert into exam (id, workspace_id, class_id, name, start_date, status, academic_year_id) values
           ('e-1', '{A}', '{ca}', 'Term 1', '2026-03-01', 'published', 'y-1'),
           ('e-2', '{A}', '{ca}', 'Draft exam', '2026-04-01', 'draft', 'y-1');
         insert into exam_paper (id, exam_id, subject_id, max_marks, pass_marks) values ('x-1', 'e-1', 's-1', 100, 35), ('x-2', 'e-2', 's-1', 100, 35);
         insert into exam_mark (paper_id, student_id, marks) values ('x-1', '{asha}', 80), ('x-2', '{asha}', 99);", ca = fx.class_a, asha = fx.asha)).await;
    let path = format!("/v1/portal/children/{}/results", fx.asha);
    let results = get_as(fx, &path, &fx.mother).await;
    assert_eq!(results.status, StatusCode::OK, "{}", results.body);
    assert_eq!(
        (
            results.body["placed"].clone(),
            results.body["reportCards"].clone()
        ),
        (json!(true), json!([]))
    );
    let exams: Vec<&str> = results.body["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["exam"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        exams,
        ["Term 1"],
        "nothing in draft is ever shown, whatever has been entered"
    );
    assert_eq!(results.body["results"][0]["total"], json!(80));
    assert_eq!(
        results.body["results"][0]["subjects"][0]["subject"],
        json!("Maths")
    );
    let card = format!("/v1/portal/children/{}/report-card", fx.asha);
    let early = get_as(fx, &card, &fx.mother).await;
    assert_eq!(
        (early.status, detail(&early)),
        (
            StatusCode::NOT_FOUND,
            "This {reportCard} has not been shared yet."
        )
    );
    sql(fx, &format!("insert into report_release (id, workspace_id, class_id, academic_year_id, period_id, released_by_name) values ('r-1', '{A}', '{}', 'y-1', null, 'Person admin')", fx.class_a)).await;
    let shared = get_as(fx, &card, &fx.mother).await;
    assert_eq!(shared.status, StatusCode::OK, "{}", shared.body);
    assert_eq!(
        (
            shared.body["released"].clone(),
            shared.body["student"]["name"].clone(),
            shared.body["year"]["name"].clone()
        ),
        (json!(true), json!("Asha Rao"), json!("2026-27"))
    );
    assert_eq!(shared.body["exams"].as_array().unwrap().len(), 1);
    assert_eq!(shared.body["student"]["guardianName"], json!("Guardian"));
    let listed = get_as(fx, &path, &fx.mother).await;
    assert_eq!(listed.body["reportCards"].as_array().unwrap().len(), 1);
    assert_eq!(
        (
            listed.body["reportCards"][0]["yearId"].clone(),
            listed.body["reportCards"][0]["yearName"].clone(),
            listed.body["reportCards"][0]["termId"].clone()
        ),
        (json!("y-1"), json!("2026-27"), Value::Null)
    );
    assert!(
        listed.body["reportCards"][0]["releasedAt"]
            .as_str()
            .unwrap()
            .ends_with('Z')
    );
    assert_eq!(
        get_as(fx, &format!("{card}?yearId=y-1"), &fx.mother)
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        get_as(fx, &format!("{card}?yearId=nope"), &fx.mother)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let long = get_as(fx, &format!("{card}?yearId={}", "x".repeat(65)), &fx.mother).await;
    assert_eq!(
        (long.status, detail(&long)),
        (
            StatusCode::BAD_REQUEST,
            "yearId must be shorter than or equal to 64 characters"
        )
    );
    // Other families see none of it; a child of another class has nothing to show.
    for who in [&fx.balas, &fx.mother_b] {
        assert_eq!(get_as(fx, &path, who).await.status, StatusCode::NOT_FOUND);
        assert_eq!(get_as(fx, &card, who).await.status, StatusCode::NOT_FOUND);
    }
    let bala = get_as(
        fx,
        &format!("/v1/portal/children/{}/results", fx.bala),
        &fx.balas,
    )
    .await;
    assert_eq!(
        (
            bala.body["results"].clone(),
            bala.body["reportCards"].clone()
        ),
        (json!([]), json!([]))
    );
    let unplaced = get_as(
        fx,
        &format!("/v1/portal/children/{DEV}/results"),
        &fx.father,
    )
    .await;
    assert_eq!(
        unplaced.body["reportCards"],
        json!([]),
        "no class, so no card was shared with them"
    );
    assert_eq!(
        (
            unplaced.body["placed"].clone(),
            unplaced.body["results"].clone()
        ),
        (json!(false), json!([]))
    );
    assert_eq!(
        get_as(
            fx,
            &format!("/v1/portal/children/{DEV}/report-card"),
            &fx.father
        )
        .await
        .status,
        StatusCode::NOT_FOUND,
        "no class, so no card was shared"
    );
    // A closed year reads who sat the exam from the list written down when it closed.
    sql(fx, "update academic_year set status = 'completed', closed_at = now() at time zone 'utc' where id = 'y-1'").await;
    assert_eq!(
        get_as(fx, &path, &fx.mother).await.body["results"]
            .as_array()
            .unwrap()
            .len(),
        0,
        "no list was written down for it"
    );
    sql(
        fx,
        &format!(
            "insert into exam_student (exam_id, student_id) values ('e-1', '{}')",
            fx.asha
        ),
    )
    .await;
    assert_eq!(
        get_as(fx, &path, &fx.mother).await.body["results"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        get_as(fx, &path, &fx.mother).await.body["reportCards"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

async fn the_overview_and_the_notices(fx: &Fx) {
    let now = today(fx).await;
    for n in 0..4 {
        let r = post_as(fx, "/v1/notices", &fx.author, json!({"title": format!("Notice {n}"), "body": "Words", "audience": "guardians", "publish": true, "pinned": n == 3})).await;
        assert_eq!(r.status, StatusCode::CREATED);
    }
    let overview = get_as(fx, "/v1/portal/overview", &fx.mother).await;
    assert_eq!(overview.status, StatusCode::OK, "{}", overview.body);
    assert_eq!(
        (
            overview.body["parentName"].clone(),
            overview.body["today"].clone()
        ),
        (json!("Person mother"), json!(now))
    );
    let card = &overview.body["children"][0];
    assert_eq!(card["name"], json!("Asha Rao"));
    assert_eq!(
        card["attendance"],
        json!({"percent": 50, "marked": 4, "absent": 1})
    );
    assert_eq!(
        card["fees"],
        json!({"owed": 8000, "overdue": 3000}),
        "the payment was voided"
    );
    let notices = overview.body["notices"].as_array().unwrap();
    assert_eq!(notices.len(), 3, "the latest three");
    assert_eq!(notices[0]["title"], json!("Notice 3"), "pinned first");
    let all = get_as(fx, "/v1/portal/notices", &fx.mother).await;
    assert_eq!(
        all.body["total"],
        json!(all.body["notices"].as_array().unwrap().len())
    );
    let page = get_as(fx, "/v1/portal/notices?limit=2&offset=1", &fx.mother).await;
    assert_eq!(
        (
            page.body["notices"].as_array().unwrap().len(),
            page.body["total"].clone()
        ),
        (2, all.body["total"].clone())
    );
    for bad in ["limit=0", "limit=201", "offset=-1", "limit=x"] {
        assert_eq!(
            get_as(fx, &format!("/v1/portal/notices?{bad}"), &fx.mother)
                .await
                .status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    assert_eq!(page.body["notices"][0]["publishedOn"], json!(now));
    // A family whose children have all left stops getting the institution's notices.
    sql(
        fx,
        &format!(
            "update student set status = 'former' where id = '{}'",
            fx.bala
        ),
    )
    .await;
    assert_eq!(
        get_as(fx, "/v1/portal/notices", &fx.balas).await.body,
        json!({"notices": [], "total": 0})
    );
    assert_eq!(
        get_as(fx, "/v1/portal/me", &fx.balas).await.body["children"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "but they still see the child"
    );
    sql(
        fx,
        &format!(
            "update student set status = 'active' where id = '{}'",
            fx.bala
        ),
    )
    .await;
}

async fn the_school_sees_where_each_guardian_stands(fx: &Fx) {
    let ids: Vec<(String, String)> =
        sqlx::query_as("select name, id from guardian where student_id = $1 order by name")
            .bind(&fx.asha)
            .fetch_all(&fx.world.owner)
            .await
            .unwrap();
    let id_of = |name: &str| ids.iter().find(|(n, _)| n == name).unwrap().1.clone();
    let status_of = |reply: &Reply, id: &str| {
        reply.body["guardians"]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["guardianId"] == json!(id))
            .unwrap()["status"]
            .clone()
    };
    let path = format!("/v1/portal-access/students/{}", fx.asha);
    let seen = get_as(fx, &path, &fx.reader).await;
    assert_eq!(seen.status, StatusCode::OK, "{}", seen.body);
    assert_eq!(seen.body["guardians"].as_array().unwrap().len(), 3);
    assert_eq!(
        (
            status_of(&seen, &id_of("Aunt")),
            status_of(&seen, &id_of("Father"))
        ),
        (json!("none"), json!("active"))
    );
    let invited = post_as(
        fx,
        "/v1/portal-access/invitations",
        &fx.desk,
        json!({"guardianIds": [id_of("Aunt")]}),
    )
    .await;
    assert_eq!(
        (invited.status, invited.body.clone()),
        (StatusCode::CREATED, json!({"sent": 1, "skipped": []})),
        "{}",
        invited.body
    );
    assert_eq!(
        status_of(&get_as(fx, &path, &fx.reader).await, &id_of("Aunt")),
        json!("invited")
    );
    let queued: Vec<(String, Value)> = sqlx::query_as(
        "select topic, payload from outbox_event where payload->>'email' = 'aunt@example.test'",
    )
    .fetch_all(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        queued.len(),
        1,
        "the invitation is announced through the outbox, not mailed"
    );
    assert_eq!(queued[0].1["role"], json!("guardian"));
    sql(fx, "update workspace_invitation set expires_at = now() at time zone 'utc' - interval '1 day' where email = 'aunt@example.test'").await;
    assert_eq!(
        status_of(&get_as(fx, &path, &fx.reader).await, &id_of("Aunt")),
        json!("expired")
    );
    let activity: i64 = fx.world.count(&format!("select count(*) from record_activity where target_id = '{}' and kind = 'portal.invited'", fx.asha)).await;
    assert_eq!(activity, 1);
    // Skipped, each with a reason.
    sqlx::query("update guardian set email = 'u-author@example.test' where id = $1")
        .bind(id_of("Father"))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let none = guardian(&fx.world, &fx.asha, "No address", "").await;
    let twin = guardian(&fx.world, &fx.asha, "Twin", "aunt@example.test").await;
    let skipped = post_as(fx, "/v1/portal-access/invitations", &fx.desk, json!({"guardianIds": [id_of("Father"), id_of("Guardian"), none, uuid(8, 8), id_of("Aunt"), twin, id_of("Aunt")]})).await;
    assert_eq!(skipped.status, StatusCode::CREATED, "{}", skipped.body);
    let reasons: std::collections::BTreeMap<String, String> = skipped.body["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["guardianId"].as_str().unwrap().to_owned(),
                s["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        reasons[&id_of("Father")],
        "That address belongs to someone on the {institution}'s team."
    );
    assert_eq!(reasons[&id_of("Guardian")], "Already has access.");
    assert_eq!(reasons[&none], "Add an email address first.");
    assert_eq!(reasons[&uuid(8, 8)], "That {guardian} was not found.");
    assert_eq!(
        skipped.body["sent"],
        json!(1),
        "one address is mailed once however many records carry it"
    );
    assert_eq!(reasons.len(), 4);
    sqlx::query("update guardian set email = 'u-father@example.test' where id = $1")
        .bind(id_of("Father"))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let guardians = |ids: Value| {
        post_as(
            fx,
            "/v1/portal-access/invitations",
            &fx.desk,
            json!({"guardianIds": ids}),
        )
    };
    assert_eq!(detail(&guardians(json!([])).await), "Choose who to invite.");
    assert_eq!(
        detail(&guardians(json!("x")).await),
        "Invite at most 50 people at a time.",
        "the legacy pipe judges the size before the shape"
    );
    let many: Vec<String> = (0..51).map(|n| format!("g{n}")).collect();
    assert_eq!(
        detail(&guardians(json!(many)).await),
        "Invite at most 50 people at a time."
    );
    assert_eq!(
        detail(&guardians(json!([5])).await),
        "Choose who to invite."
    );
}

async fn taking_access_away(fx: &Fx) {
    let aunt: String =
        sqlx::query_scalar("select id from guardian where student_id = $1 and name = 'Aunt'")
            .bind(&fx.asha)
            .fetch_one(&fx.world.owner)
            .await
            .unwrap();
    let revoke = |who: &Person, id: &str| {
        let (cookie, path) = (
            who.cookie.clone(),
            format!("/v1/portal-access/guardians/{id}"),
        );
        async move { fx.world.delete(&path, &cookie).await }
    };
    let denied = revoke(&fx.reader, &aunt).await;
    assert_eq!(
        denied.status,
        StatusCode::FORBIDDEN,
        "students.view is not students.edit"
    );
    assert_eq!(
        revoke(&fx.mother, &aunt).await.status,
        StatusCode::FORBIDDEN
    );
    let withdrawn = revoke(&fx.desk, &aunt).await;
    assert_eq!(
        (withdrawn.status, withdrawn.body),
        (StatusCode::OK, json!({"status": "ok"}))
    );
    let again = revoke(&fx.desk, &aunt).await;
    assert_eq!(
        (again.status, detail(&again)),
        (
            StatusCode::NOT_FOUND,
            "That {guardian} has no portal access to remove."
        )
    );
    assert_eq!(
        revoke(&fx.desk, &uuid(8, 7)).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        revoke(&fx.owner_b, &aunt).await.status,
        StatusCode::NOT_FOUND,
        "another institution's guardian"
    );
    let said: Vec<String> = sqlx::query_scalar(
        "select summary from record_activity where kind = 'portal.removed' order by created_at",
    )
    .fetch_all(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(said, ["withdrew the parent portal invitation to Aunt"]);
    let events: i64 = fx
        .world
        .count("select count(*) from security_event where kind = 'portal.access-removed'")
        .await;
    assert_eq!(events, 1);

    // A forced failure on the audit entry keeps the account.
    let mother: String =
        sqlx::query_scalar("select id from guardian where student_id = $1 and name = 'Guardian'")
            .bind(&fx.asha)
            .fetch_one(&fx.world.owner)
            .await
            .unwrap();
    fail_inserts(&fx.world, "security_event").await;
    let failed = revoke(&fx.desk, &mother).await;
    calm(&fx.world, "security_event").await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        get_as(fx, "/v1/portal/me", &fx.mother).await.status,
        StatusCode::OK,
        "the account is still there"
    );

    let removed = revoke(&fx.desk, &mother).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.body);
    let gone = get_as(fx, "/v1/portal/me", &fx.mother).await;
    assert!(
        gone.status == StatusCode::NOT_FOUND || gone.status == StatusCode::FORBIDDEN,
        "{:?}",
        gone.status
    );
    assert_eq!(
        fx.world
            .count(&format!(
                "select count(*) from workspace_member where id = '{}'",
                fx.mother.member
            ))
            .await,
        0
    );
    let said: String = sqlx::query_scalar("select summary from record_activity where kind = 'portal.removed' order by created_at desc limit 1").fetch_one(&fx.world.owner).await.unwrap();
    assert_eq!(said, "removed Guardian's access to the parent portal");
    let details: Value = sqlx::query_scalar("select details from security_event where kind = 'portal.access-removed' order by created_at desc limit 1").fetch_one(&fx.world.owner).await.unwrap();
    assert_eq!(details["hadAccount"], json!(true));
}

#[tokio::test]
async fn the_portal_end_to_end() {
    let server = TempPostgres::start().await.unwrap();
    let fx = kit::school(&server).await;
    seed_student(&fx).await;
    the_parent_their_school_and_their_children(&fx).await;
    only_a_verified_parent_gets_in(&fx).await;
    attendance_is_a_month_of_marks(&fx).await;
    fees_and_receipts(&fx).await;
    the_week_of_lessons(&fx).await;
    results_and_the_report_card_wait_for_the_school(&fx).await;
    the_overview_and_the_notices(&fx).await;
    the_school_sees_where_each_guardian_stands(&fx).await;
    taking_access_away(&fx).await;
}
