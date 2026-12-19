//! The timetable end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Each case mirrors something the legacy timetable code or `timetable-cover.e2e-spec.ts`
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
    A, B, class, day, lesson, member, next, period, put, refuse_inserts, rls, section, subject, uid,
};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::json;
use support::World;

struct Fx {
    w: World,
    admin: String,
    teacher: String,
    teacher_id: String,
    other_id: String,
    staff: String,
    guardian: String,
    owner_b: String,
    class_a: String,
    class_b: String,
    maths: String,
    p1: String,
    p2: String,
    brk: String,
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
    let (teacher_id, teacher) = member(&w, A, "teacher", "teacher", 1).await;
    let (other_id, _) = member(&w, A, "other", "teacher", 2).await;
    let (_, staff) = w.staff_member(A, "staff", "staff").await;
    let (_, guardian) = w.staff_member(A, "guardian", "guardian").await;
    let class_a = class(&w, A, 1, "Class 5", 0).await;
    let class_b = class(&w, A, 2, "Class 6", 1).await;
    let maths = subject(&w, A, 1, "Maths").await;
    let p1 = period(&w, A, 1, "Period 1", "08:00", "08:40", false).await;
    let p2 = period(&w, A, 2, "Period 2", "08:40", "09:20", false).await;
    let brk = period(&w, A, 3, "Break", "09:20", "09:40", true).await;
    Fx {
        w,
        admin,
        teacher,
        teacher_id,
        other_id,
        staff,
        guardian,
        owner_b,
        class_a,
        class_b,
        maths,
        p1,
        p2,
        brk,
    }
}

fn slot(f: &Fx, class: &str, period: &str, teacher: Option<&str>, room: &str) -> serde_json::Value {
    json!({"classId": class, "day": "mon", "periodId": period, "subjectId": f.maths, "teacherId": teacher, "room": room})
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.w;
    for path in [
        "/v1/timetable/setup",
        "/v1/timetable/periods",
        "/v1/timetable/subjects",
        "/v1/timetable/teachers",
        "/v1/timetable/clashes",
    ] {
        assert_eq!(
            w.get(path, &f.teacher).await.status,
            StatusCode::OK,
            "{path}"
        );
        assert_eq!(w.get(path, &f.staff).await.status, StatusCode::OK, "{path}");
        assert_eq!(
            w.get(path, &f.guardian).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }
    assert_eq!(
        w.get("/v1/timetable/setup", "garbage").await.status,
        StatusCode::UNAUTHORIZED
    );
    let write = json!({"name": "P", "startTime": "10:00", "endTime": "10:40"});
    for reply in [
        w.post("/v1/timetable/periods", &f.teacher, &write).await,
        put(
            w,
            "/v1/timetable/slot",
            &f.teacher,
            &slot(f, &f.class_a, &f.p1, None, ""),
        )
        .await,
        w.post("/v1/timetable/subjects", &f.staff, &json!({"name": "Art"}))
            .await,
        w.delete(&format!("/v1/timetable/periods/{}", f.p1), &f.teacher)
            .await,
    ] {
        assert_eq!(
            (reply.status, reply.code()),
            (StatusCode::FORBIDDEN, "forbidden")
        );
    }
}

async fn periods(f: &Fx) {
    let w = &f.w;
    let list = w.get("/v1/timetable/periods", &f.admin).await;
    assert_eq!(list.body["periods"][0]["name"], "Period 1");
    assert_eq!(list.body["periods"].as_array().unwrap().len(), 3);
    let made = w
        .post(
            "/v1/timetable/periods",
            &f.admin,
            &json!({"name": " Period   3 ", "startTime": "9:40", "endTime": "10:20"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(made.body["period"]["name"], "Period 3");
    assert_eq!(made.body["period"]["startTime"], "09:40");
    for (body, said) in [
        (
            json!({"name": "X", "startTime": "08:30", "endTime": "09:00"}),
            "That overlaps Period 1, which runs 08:00 to 08:40.",
        ),
        (
            json!({"name": "period 1", "startTime": "11:00", "endTime": "11:40"}),
            "There is already {a period} with that name.",
        ),
        (
            json!({"name": "Y", "startTime": "25:00", "endTime": "26:00"}),
            "Enter times as hours and minutes, like 08:30.",
        ),
        (
            json!({"name": "Y", "startTime": "12:00", "endTime": "11:00"}),
            "{A period} must end after it starts.",
        ),
        (
            json!({"name": "Y"}),
            "Give the {period} a name, a start and an end.",
        ),
        (
            json!({"name": "Y", "isBreak": "yes", "startTime": "12:00", "endTime": "13:00"}),
            "Say whether this is a break.",
        ),
    ] {
        let r = w.post("/v1/timetable/periods", &f.admin, &body).await;
        assert_eq!(r.body["detail"], said, "{body}");
    }
    // A period with lessons cannot become a break; its lessons go when it goes.
    lesson(
        w,
        A,
        1,
        (&f.class_a, None),
        ("mon", &f.p1, &f.maths),
        None,
        "",
    )
    .await;
    let r = w
        .patch(
            &format!("/v1/timetable/periods/{}", f.p1),
            &f.admin,
            &json!({"isBreak": true}),
        )
        .await;
    assert_eq!(
        (r.status, r.code()),
        (StatusCode::CONFLICT, "period-has-lessons")
    );
    let r = w
        .patch(
            &format!("/v1/timetable/periods/{}", f.p2),
            &f.admin,
            &json!({"name": "Second", "endTime": "9:10"}),
        )
        .await;
    assert_eq!(
        (
            r.body["period"]["name"].clone(),
            r.body["period"]["endTime"].clone()
        ),
        (json!("Second"), json!("09:10"))
    );
    let gone = w
        .delete(&format!("/v1/timetable/periods/{}", f.p1), &f.admin)
        .await;
    assert_eq!(
        (gone.status, gone.body["removedLessons"].clone()),
        (StatusCode::OK, json!(1))
    );
    assert_eq!(
        w.count("select count(*) from timetable_entry").await,
        0,
        "the lesson went with its slot"
    );
    assert_eq!(
        w.delete(&format!("/v1/timetable/periods/{}", f.p1), &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.delete("/v1/timetable/periods/nope", &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

async fn generating(f: &Fx) {
    let w = &f.w;
    let body = json!({"start": "8:00", "lessonMinutes": "40", "lessons": 4, "breakAfter": 2, "breakMinutes": 20});
    let taken = w
        .post("/v1/timetable/periods/generate", &f.admin, &body)
        .await;
    assert_eq!(
        (taken.status, taken.code()),
        (StatusCode::CONFLICT, "periods-exist")
    );
    sqlx::query("delete from period")
        .execute(&w.owner)
        .await
        .unwrap();
    let mut preview = body.clone();
    preview["dryRun"] = json!(true);
    let shown = w
        .post("/v1/timetable/periods/generate", &f.admin, &preview)
        .await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    let names: Vec<_> = shown.body["periods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            format!(
                "{} {}-{}",
                p["name"].as_str().unwrap(),
                p["startTime"].as_str().unwrap(),
                p["endTime"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            "Period 1 08:00-08:40",
            "Period 2 08:40-09:20",
            "Break 09:20-09:40",
            "Period 3 09:40-10:20",
            "Period 4 10:20-11:00"
        ]
    );
    assert_eq!(shown.body["periods"][0]["id"], "preview-0");
    assert_eq!(
        w.count("select count(*) from period").await,
        0,
        "a preview saves nothing"
    );
    let made = w
        .post("/v1/timetable/periods/generate", &f.admin, &body)
        .await;
    assert_eq!(made.body["periods"].as_array().unwrap().len(), 5);
    for (bad, said) in [
        (
            json!({"lessonMinutes": 40, "lessons": 2}),
            "Enter the time the first lesson starts.",
        ),
        (
            json!({"start": "22:00", "lessonMinutes": 60, "lessons": 3}),
            "That day would run past midnight.",
        ),
        (
            json!({"start": "08:00", "lessonMinutes": 5, "lessons": 3}),
            "A lesson lasts between 10 and 180 minutes.",
        ),
        (
            json!({"start": "08:00", "lessonMinutes": 40, "lessons": 3, "breakAfter": 3, "breakMinutes": 10}),
            "The break comes after one of the lessons, but not the last.",
        ),
    ] {
        assert_eq!(
            w.post("/v1/timetable/periods/generate", &f.admin, &bad)
                .await
                .body["detail"],
            said
        );
    }
}

async fn subjects(f: &Fx) {
    let w = &f.w;
    let made = w
        .post(
            "/v1/timetable/subjects",
            &f.admin,
            &json!({"names": "English, Science;\nArt, english"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let names: Vec<_> = made.body["subjects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Art", "English", "Science"]);
    let again = w
        .post(
            "/v1/timetable/subjects",
            &f.admin,
            &json!({"names": ["Maths", "Zoology"]}),
        )
        .await;
    assert_eq!(
        (again.status, again.body["detail"].clone()),
        (StatusCode::CONFLICT, json!("Already added: Maths."))
    );
    assert_eq!(
        w.post(
            "/v1/timetable/subjects",
            &f.admin,
            &json!({"names": "  , "})
        )
        .await
        .body["detail"],
        "Give the {subject} a name."
    );
    let one = w
        .post(
            "/v1/timetable/subjects",
            &f.admin,
            &json!({"name": "Music", "code": " MU "}),
        )
        .await;
    assert_eq!(one.body["subjects"][0]["code"], "MU");
    let id = one.body["subjects"][0]["id"].as_str().unwrap().to_owned();
    let renamed = w
        .patch(
            &format!("/v1/timetable/subjects/{id}"),
            &f.admin,
            &json!({"name": "Songs"}),
        )
        .await;
    assert_eq!(renamed.body["subject"]["name"], "Songs");
    let clash = w
        .patch(
            &format!("/v1/timetable/subjects/{id}"),
            &f.admin,
            &json!({"name": "maths"}),
        )
        .await;
    assert_eq!(
        clash.body["detail"],
        "There is already {a subject} with that name."
    );
    lesson(w, A, 1, (&f.class_a, None), ("mon", &f.p1, &id), None, "").await;
    let gone = w
        .delete(&format!("/v1/timetable/subjects/{id}"), &f.admin)
        .await;
    assert_eq!(gone.body["removedLessons"], 1);
}

async fn the_slot_rules(f: &Fx) {
    let w = &f.w;
    let first = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_a, &f.p1, Some(&f.teacher_id), "Lab 1"),
    )
    .await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    assert_eq!(first.body["entry"]["teacher"]["id"], f.teacher_id.as_str());
    assert_eq!(first.body["entry"]["room"], "Lab 1");
    // The room is one lesson's at a time, whatever case it is typed in; so is the teacher.
    let room = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_b, &f.p1, None, "LAB 1"),
    )
    .await;
    assert_eq!(
        (room.status, room.body["detail"].clone()),
        (
            StatusCode::CONFLICT,
            json!("LAB 1 is already used by Class 5 in that {period}.")
        )
    );
    let busy = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_b, &f.p1, Some(&f.teacher_id), ""),
    )
    .await;
    assert_eq!(
        busy.body["detail"],
        "Person teacher is already teaching Class 5 in that {period}."
    );
    let seen = w
        .get(
            &format!(
                "/v1/timetable/slot?classId={}&day=mon&periodId={}",
                f.class_b, f.p1
            ),
            &f.teacher,
        )
        .await;
    assert_eq!(seen.body["entry"], json!(null));
    assert_eq!(seen.body["busy"][0]["where"], "Class 5");
    assert_eq!(seen.body["rooms"][0]["room"], "Lab 1");
    // Replacing a cell keeps one lesson in it.
    let again = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_a, &f.p1, Some(&f.other_id), "Lab 2"),
    )
    .await;
    assert_eq!(again.body["entry"]["teacher"]["id"], f.other_id.as_str());
    assert_eq!(w.count("select count(*) from timetable_entry").await, 1);
    for (body, said) in [
        (
            slot(f, &f.class_a, &f.brk, None, ""),
            "No lessons are held during a break.",
        ),
        (
            json!({"classId": f.class_a, "day": "sun", "periodId": f.p1, "subjectId": f.maths}),
            "Lessons are not held on that day.",
        ),
        (
            json!({"classId": f.class_a, "day": "x", "periodId": f.p1, "subjectId": f.maths}),
            "Choose a day.",
        ),
        (
            json!({"classId": f.class_a, "day": "mon", "periodId": f.p1, "subjectId": uid(9)}),
            "Choose {a subject} from the list.",
        ),
        (
            json!({"day": "mon", "periodId": f.p1, "subjectId": f.maths}),
            "Choose {a group}.",
        ),
        (
            json!({"classId": f.class_a, "day": "mon"}),
            "Choose {a period}.",
        ),
    ] {
        assert_eq!(
            put(w, "/v1/timetable/slot", &f.admin, &body).await.body["detail"],
            said,
            "{body}"
        );
    }
    assert_eq!(
        put(
            w,
            "/v1/timetable/slot",
            &f.admin,
            &slot(f, &uid(77), &f.p1, None, "")
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let staff = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_a, &f.p2, Some(&uid(7)), ""),
    )
    .await;
    assert_eq!(
        (staff.status, staff.body["detail"].clone()),
        (StatusCode::NOT_FOUND, json!("That {staff} was not found."))
    );
    let grid = w
        .get(
            &format!("/v1/timetable/class?classId={}", f.class_a),
            &f.teacher,
        )
        .await;
    assert_eq!(grid.body["place"]["className"], "Class 5");
    assert_eq!(grid.body["entries"].as_array().unwrap().len(), 1);
    let first_group = w.get("/v1/timetable/class?first=1", &f.teacher).await;
    assert_eq!(first_group.body["place"]["classId"], f.class_a.as_str());
    let teachers = w.get("/v1/timetable/teachers", &f.teacher).await;
    let lessons: Vec<_> = teachers.body["teachers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["id"].as_str().unwrap().to_owned(),
                t["lessons"].as_i64().unwrap(),
            )
        })
        .collect();
    assert!(
        lessons.contains(&(f.other_id.clone(), 1)) && lessons.contains(&(f.teacher_id.clone(), 0))
    );
    assert!(
        !teachers.body.to_string().contains("guardian"),
        "parents are not teachers"
    );
    let week = w
        .get(
            &format!("/v1/timetable/teachers/{}", f.other_id),
            &f.teacher,
        )
        .await;
    assert_eq!(
        (
            week.body["teacher"]["id"].clone(),
            week.body["entries"][0]["className"].clone()
        ),
        (json!(f.other_id), json!("Class 5"))
    );
    let cleared = w
        .post(
            "/v1/timetable/slot/clear",
            &f.admin,
            &json!({"classId": f.class_a, "day": "mon", "periodId": f.p1}),
        )
        .await;
    assert_eq!(
        (cleared.status, cleared.body["status"].clone()),
        (StatusCode::OK, json!("ok"))
    );
    assert_eq!(
        w.post(
            "/v1/timetable/slot/clear",
            &f.admin,
            &json!({"classId": f.class_a, "day": "mon", "periodId": f.p1})
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(w.count("select count(*) from timetable_entry").await, 0);
}

async fn rooms_booked_twice(f: &Fx) {
    let w = &f.w;
    let sec = section(w, &f.class_a, 1, "A").await;
    lesson(
        w,
        A,
        1,
        (&f.class_a, Some(&sec)),
        ("mon", &f.p1, &f.maths),
        None,
        "Hall",
    )
    .await;
    lesson(
        w,
        A,
        2,
        (&f.class_b, None),
        ("mon", &f.p1, &f.maths),
        None,
        "hall",
    )
    .await;
    lesson(
        w,
        A,
        3,
        (&f.class_b, None),
        ("tue", &f.p1, &f.maths),
        None,
        "Hall",
    )
    .await;
    let r = w.get("/v1/timetable/clashes", &f.teacher).await;
    let rooms = r.body["rooms"].as_array().unwrap();
    assert_eq!(rooms.len(), 1);
    assert_eq!(
        (rooms[0]["day"].clone(), rooms[0]["periodName"].clone()),
        (json!("mon"), json!("Period 1"))
    );
    assert_eq!(rooms[0]["places"], json!(["Class 5 · A", "Class 6"]));
}

async fn cover(f: &Fx) {
    let w = &f.w;
    let monday = next(w, "mon").await;
    let sunday = next(w, "sun").await;
    lesson(
        w,
        A,
        1,
        (&f.class_a, None),
        ("mon", &f.p1, &f.maths),
        Some(&f.teacher_id),
        "",
    )
    .await;
    lesson(
        w,
        A,
        2,
        (&f.class_b, None),
        ("mon", &f.p1, &f.maths),
        Some(&f.other_id),
        "",
    )
    .await;
    let ask = json!({"classId": f.class_a, "periodId": f.p1, "date": monday, "substituteId": f.admin_member().await, "reason": "  Away   sick "});
    let made = put(w, "/v1/timetable/cover", &f.admin, &ask).await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    assert_eq!(made.body["lesson"]["cover"]["reason"], "Away sick");
    assert_eq!(made.body["lesson"]["cover"]["byName"], "Person admin");
    let on = w
        .get(&format!("/v1/timetable/cover?date={monday}"), &f.teacher)
        .await;
    assert_eq!(on.body["teaching"], true);
    assert_eq!(on.body["lessons"].as_array().unwrap().len(), 2);
    assert_eq!(
        on.body["busy"][0]["memberIds"].as_array().unwrap().len(),
        3,
        "two teachers and the substitute"
    );
    let free = w
        .get(&format!("/v1/timetable/cover?date={sunday}"), &f.teacher)
        .await;
    assert_eq!(
        (free.body["teaching"].clone(), free.body["lessons"].clone()),
        (json!(false), json!([]))
    );
    let own = put(w, "/v1/timetable/cover", &f.admin, &json!({"classId": f.class_a, "periodId": f.p1, "date": monday, "substituteId": f.teacher_id})).await;
    assert_eq!(
        own.body["detail"],
        "That is the lesson's own {staff}. Choose someone else."
    );
    let busy = put(w, "/v1/timetable/cover", &f.admin, &json!({"classId": f.class_a, "periodId": f.p1, "date": monday, "substituteId": f.other_id})).await;
    assert_eq!(
        busy.body["detail"],
        "Person other teaches Class 6 in that period."
    );
    let twice = put(w, "/v1/timetable/cover", &f.admin, &json!({"classId": f.class_b, "periodId": f.p1, "date": monday, "substituteId": f.admin_member().await})).await;
    assert_eq!(
        twice.body["detail"],
        "Person admin is already covering Class 5 in that period."
    );
    for (body, status, said) in [
        (
            json!({"classId": f.class_a, "periodId": f.p2, "date": monday, "substituteId": f.admin_member().await}),
            404,
            "There is no lesson in that {period} to cover.",
        ),
        (
            json!({"classId": f.class_a, "periodId": f.p1, "date": sunday, "substituteId": f.teacher_id}),
            400,
            "Lessons are not held on that day.",
        ),
        (
            json!({"classId": f.class_a, "periodId": f.brk, "date": monday, "substituteId": f.teacher_id}),
            400,
            "No lessons are held during a break.",
        ),
        (
            json!({"classId": f.class_a, "periodId": f.p1, "date": "2026-02-30"}),
            400,
            "Choose a date.",
        ),
        (
            json!({"classId": f.class_a, "periodId": f.p1, "date": monday}),
            400,
            "Choose who takes the lesson.",
        ),
    ] {
        let r = put(w, "/v1/timetable/cover", &f.admin, &body).await;
        assert_eq!(
            (r.status.as_u16(), r.body["detail"].clone()),
            (status, json!(said)),
            "{body}"
        );
    }
    // The weekly timetable cannot book someone who covers then; cover goes with its lesson.
    let booked = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &uid(1004), &f.p1, Some(&f.admin_member().await), ""),
    )
    .await;
    assert_eq!(booked.status, StatusCode::NOT_FOUND, "no such class");
    let c3 = class(w, A, 3, "Class 7", 2).await;
    let clash = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &c3, &f.p1, Some(&f.admin_member().await), ""),
    )
    .await;
    assert_eq!(
        clash.body["detail"],
        format!(
            "That {{staff}} is covering Class 5 in that {{period}} on {monday}. Remove the cover first."
        )
    );
    let cleared = w
        .post(
            "/v1/timetable/cover/clear",
            &f.admin,
            &json!({"classId": f.class_a, "periodId": f.p1, "date": monday}),
        )
        .await;
    assert_eq!(cleared.status, StatusCode::OK);
    assert_eq!(w.count("select count(*) from timetable_cover").await, 0);
    assert_eq!(
        w.post(
            "/v1/timetable/cover/clear",
            &f.admin,
            &json!({"classId": f.class_a, "periodId": f.p1, "date": monday})
        )
        .await
        .status,
        StatusCode::OK
    );
    put(w, "/v1/timetable/cover", &f.admin, &ask).await;
    w.post(
        "/v1/timetable/slot/clear",
        &f.admin,
        &json!({"classId": f.class_a, "day": "mon", "periodId": f.p1}),
    )
    .await;
    assert_eq!(
        w.count("select count(*) from timetable_cover").await,
        0,
        "cover goes with its lesson"
    );
    assert_eq!(day(w, 0).await.len(), 10);
}

async fn at_the_same_moment(f: &Fx) {
    let w = &f.w;
    let monday = next(w, "mon").await;
    lesson(
        w,
        A,
        1,
        (&f.class_a, None),
        ("mon", &f.p1, &f.maths),
        Some(&f.teacher_id),
        "",
    )
    .await;
    lesson(
        w,
        A,
        2,
        (&f.class_b, None),
        ("mon", &f.p1, &f.maths),
        Some(&f.other_id),
        "",
    )
    .await;
    let admin_member = f.admin_member().await;
    let c3 = class(w, A, 3, "Class 7", 2).await;
    lesson(w, A, 3, (&c3, None), ("mon", &f.p1, &f.maths), None, "").await;
    let results = support::join_all(2, |i| {
        let class = if i == 0 { &f.class_a } else { &c3 };
        let body = json!({"classId": class, "periodId": f.p1, "date": monday, "substituteId": admin_member});
        async move { put(w, "/v1/timetable/cover", &f.admin, &body).await.status }
    })
    .await;
    let mut got: Vec<u16> = results.iter().map(http::StatusCode::as_u16).collect();
    got.sort_unstable();
    assert_eq!(got, [200, 409], "one lesson covered, the other turned away");
    assert_eq!(w.count("select count(*) from timetable_cover").await, 1);
}

async fn a_lesson_and_a_cover_at_the_same_moment(f: &Fx) {
    let w = &f.w;
    let monday = next(w, "mon").await;
    lesson(
        w,
        A,
        1,
        (&f.class_a, None),
        ("mon", &f.p1, &f.maths),
        Some(&f.teacher_id),
        "",
    )
    .await;
    let free = f.admin_member().await;
    let c3 = class(w, A, 3, "Class 7", 2).await;
    // A slow write on both tables makes the two requests overlap, so only the lock on the period
    // keeps both from passing their checks before either has written.
    sqlx::raw_sql(
        "create function sleepy() returns trigger language plpgsql as $$ begin perform pg_sleep(0.5); return new; end $$;
         create trigger sleepy_entry before insert on timetable_entry for each row execute function sleepy();
         create trigger sleepy_cover before insert on timetable_cover for each row execute function sleepy();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let results = support::join_all(2, |i| {
        let body = if i == 0 {
            slot(f, &c3, &f.p1, Some(&free), "")
        } else {
            json!({"classId": f.class_a, "periodId": f.p1, "date": monday, "substituteId": free})
        };
        let path = if i == 0 {
            "/v1/timetable/slot"
        } else {
            "/v1/timetable/cover"
        };
        async move { put(w, path, &f.admin, &body).await.status }
    })
    .await;
    let mut got: Vec<u16> = results.iter().map(http::StatusCode::as_u16).collect();
    got.sort_unstable();
    assert_eq!(
        got,
        [200, 409],
        "a person is not put in two places by two requests at once"
    );
}

async fn all_or_nothing(f: &Fx) {
    let w = &f.w;
    put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_a, &f.p1, None, "Lab 1"),
    )
    .await;
    refuse_inserts(w, "timetable_entry").await;
    let failed = put(
        w,
        "/v1/timetable/slot",
        &f.admin,
        &slot(f, &f.class_a, &f.p1, None, "Lab 2"),
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        w.count("select count(*) from timetable_entry where room = 'Lab 1'")
            .await,
        1,
        "the lesson that was there stays"
    );
    academics::allow_inserts(w, "timetable_entry").await;
}

async fn another_institution(f: &Fx) {
    let w = &f.w;
    lesson(
        w,
        A,
        1,
        (&f.class_a, None),
        ("mon", &f.p1, &f.maths),
        Some(&f.teacher_id),
        "",
    )
    .await;
    for path in [
        format!("/v1/timetable/class?classId={}", f.class_a),
        format!("/v1/timetable/teachers/{}", f.teacher_id),
    ] {
        assert_eq!(
            w.get(&path, &f.owner_b).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    let ours = w.get("/v1/timetable/periods", &f.owner_b).await;
    assert_eq!(ours.body["periods"], json!([]), "B has no slots of its own");
    assert_eq!(
        w.delete(&format!("/v1/timetable/periods/{}", f.p1), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.patch(
            &format!("/v1/timetable/subjects/{}", f.maths),
            &f.owner_b,
            &json!({"name": "X"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let slot = put(
        w,
        "/v1/timetable/slot",
        &f.owner_b,
        &slot(f, &f.class_a, &f.p1, None, ""),
    )
    .await;
    assert_eq!(
        (slot.status, slot.body["detail"].clone()),
        (StatusCode::NOT_FOUND, json!("That {group} was not found."))
    );
    // The application isolates on its own, not only the policies.
    let bare = w.without_rls();
    assert_eq!(
        bare.get("/v1/timetable/periods", &f.owner_b).await.body["periods"],
        json!([])
    );
    assert_eq!(
        bare.delete(&format!("/v1/timetable/periods/{}", f.p1), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(w.count("select count(*) from period").await, 3);
}

impl Fx {
    /// The membership of the administrator.
    async fn admin_member(&self) -> String {
        sqlx::query_scalar(
            "select id from workspace_member where workspace_id = $1 and role = 'admin'",
        )
        .bind(A)
        .fetch_one(&self.w.owner)
        .await
        .unwrap()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn timetable_end_to_end() {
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
    case!(periods);
    case!(generating);
    case!(subjects);
    case!(the_slot_rules);
    case!(rooms_booked_twice);
    case!(cover);
    case!(at_the_same_moment);
    case!(a_lesson_and_a_cover_at_the_same_moment);
    case!(all_or_nothing);
    case!(another_institution);
}
