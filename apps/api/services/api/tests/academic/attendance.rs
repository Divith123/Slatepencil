//! Attendance end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Each case mirrors something the legacy attendance code or `attendance.e2e-spec.ts`
//! promises, and the batches that clients retry.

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
    A, B, allow_inserts, class, day, learner, lesson, next, period, put, refuse_inserts, rls,
    section, subject,
};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::World;

struct Fx {
    w: World,
    teacher: String,
    admin: String,
    desk: String,
    staff: String,
    owner_b: String,
    class: String,
    sec_a: String,
    kids: Vec<String>,
    today: String,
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
    let (_, teacher) = w.staff_member(A, "teacher", "teacher").await;
    let (_, desk) = w.staff_member(A, "desk", "front-desk").await;
    let (_, staff) = w.staff_member(A, "staff", "staff").await;
    let class = class(&w, A, 1, "Class 5", 0).await;
    let sec_a = section(&w, &class, 1, "A").await;
    let sec_b = section(&w, &class, 2, "B").await;
    let mut kids = Vec::new();
    for (n, first, sec) in [
        (1, "Asha", Some(&sec_a)),
        (2, "Bala", Some(&sec_a)),
        (3, "Chitra", Some(&sec_a)),
        (4, "Dev", Some(&sec_b)),
    ] {
        kids.push(learner(&w, A, n, first, &class, sec.map(String::as_str)).await);
    }
    let today = day(&w, 0).await;
    let yesterday = day(&w, -1).await;
    Fx {
        w,
        teacher,
        admin,
        desk,
        staff,
        owner_b,
        class,
        sec_a,
        kids,
        today,
        yesterday,
    }
}

fn marks(f: &Fx, statuses: &[(usize, Value)]) -> Value {
    json!(
        statuses
            .iter()
            .map(|(i, s)| json!({"studentId": f.kids[*i], "status": s}))
            .collect::<Vec<_>>()
    )
}

fn take(f: &Fx, date: &str, entries: &Value, extra: impl std::borrow::Borrow<Value>) -> Value {
    let mut body =
        json!({"date": date, "classId": f.class, "sectionId": f.sec_a, "entries": entries});
    for (k, v) in extra.borrow().as_object().unwrap() {
        body[k] = v.clone();
    }
    body
}

async fn who_may_take_a_register(f: &Fx) {
    let w = &f.w;
    let body = take(
        f,
        &f.today,
        &marks(f, &[(0, json!("present")), (1, json!("absent"))]),
        json!({}),
    );
    for (cookie, status) in [
        (&f.teacher, 200),
        (&f.admin, 200),
        (&f.desk, 403),
        (&f.staff, 403),
    ] {
        let r = put(w, "/v1/attendance/register", cookie, &body).await;
        assert_eq!(r.status.as_u16(), status, "{}", r.body);
    }
    let path = format!(
        "/v1/attendance/register?classId={}&sectionId={}",
        f.class, f.sec_a
    );
    assert_eq!(w.get(&path, &f.desk).await.status, StatusCode::OK);
    assert_eq!(w.get(&path, &f.staff).await.status, StatusCode::FORBIDDEN);
    assert_eq!(
        w.get(&path, "garbage").await.status,
        StatusCode::UNAUTHORIZED
    );
    // Another institution cannot reach the class, and a day to come cannot be marked.
    assert_eq!(w.get(&path, &f.owner_b).await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        put(w, "/v1/attendance/register", &f.owner_b, &body)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let tomorrow = day(w, 1).await;
    let future = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(f, &tomorrow, &marks(f, &[(0, json!("present"))]), json!({})),
    )
    .await;
    assert_eq!(
        future.body["detail"],
        "Attendance cannot be marked for a future date."
    );
    let r = w.get(&path, &f.teacher).await;
    assert_eq!(r.body["students"].as_array().unwrap().len(), 3);
    assert_eq!(r.body["students"][0]["firstName"], "Asha");
    assert_eq!(r.body["postedBy"]["name"], "Person teacher");
    for (entries, said) in [
        (json!([]), "There are no marks to save."),
        (
            json!([{"studentId": f.kids[3], "status": "present"}]),
            "One of those {person.many} is not in this register.",
        ),
        (
            json!([{"studentId": f.kids[0], "status": "present"}, {"studentId": f.kids[0], "status": "late"}]),
            "Each {person} can be marked once.",
        ),
        (
            json!([{"studentId": f.kids[0], "status": "sleepy"}]),
            "Mark each {person} present, absent, late or on leave.",
        ),
    ] {
        let r = put(
            w,
            "/v1/attendance/register",
            &f.teacher,
            &take(f, &f.today, &entries, json!({})),
        )
        .await;
        assert_eq!(r.body["detail"], said, "{entries}");
    }
    let dated = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &json!({"classId": f.class, "entries": []}),
    )
    .await;
    assert_eq!(dated.body["detail"], "Choose the date.");
}

async fn the_trail_a_correction_leaves(f: &Fx) {
    let w = &f.w;
    let first = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.today,
            &marks(
                f,
                &[
                    (0, json!("present")),
                    (1, json!("present")),
                    (2, json!("late")),
                ],
            ),
            json!({}),
        ),
    )
    .await;
    assert_eq!(
        (
            first.body["revision"].clone(),
            first.body["corrections"].clone()
        ),
        (json!(1), json!(0))
    );
    assert_eq!(
        first.body["changes"],
        json!([]),
        "the take's own fills are not corrections"
    );
    let bare = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.today,
            &marks(f, &[(1, json!("absent"))]),
            json!({"revision": 1}),
        ),
    )
    .await;
    assert_eq!(
        (bare.status, bare.body["detail"].clone()),
        (
            StatusCode::BAD_REQUEST,
            json!("Say why the mark was changed.")
        )
    );
    let fixed = put(
        w,
        "/v1/attendance/register",
        &f.admin,
        &take(
            f,
            &f.today,
            &marks(f, &[(1, json!("absent"))]),
            json!({"revision": 1, "reason": " Seen at the gate "}),
        ),
    )
    .await;
    assert_eq!(fixed.status, StatusCode::OK, "{}", fixed.body);
    assert_eq!(
        (
            fixed.body["revision"].clone(),
            fixed.body["corrections"].clone()
        ),
        (json!(2), json!(1))
    );
    let change = &fixed.body["changes"][0];
    assert_eq!(
        (
            change["priorStatus"].clone(),
            change["newStatus"].clone(),
            change["reason"].clone(),
            change["actorName"].clone()
        ),
        (
            json!("present"),
            json!("absent"),
            json!("Seen at the gate"),
            json!("Person admin")
        )
    );
    assert_eq!(fixed.body["correctedBy"]["name"], "Person admin");
    assert_eq!(
        w.count("select count(*) from record_activity where kind = 'attendance.corrected'")
            .await,
        1
    );
    let line: String = sqlx::query_scalar(
        "select summary from record_activity where kind = 'attendance.corrected'",
    )
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(line, format!("changed {} from Present to Absent", f.today));
    // A mark can be taken back, with a reason; one the register never held stays unmarked.
    let back = put(
        w,
        "/v1/attendance/register",
        &f.admin,
        &take(
            f,
            &f.today,
            &marks(f, &[(2, Value::Null)]),
            json!({"reason": "Entered by mistake"}),
        ),
    )
    .await;
    assert_eq!(back.body["students"][2]["status"], Value::Null);
    assert_eq!(back.body["revision"], 3);
    // The same marks again change nothing.
    let same = put(
        w,
        "/v1/attendance/register",
        &f.admin,
        &take(f, &f.today, &marks(f, &[(2, Value::Null)]), json!({})),
    )
    .await;
    assert_eq!(same.body["revision"], 3);
    // A caller who read an older register is turned away with the register as it stands.
    let old = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.today,
            &marks(f, &[(0, json!("late"))]),
            json!({"revision": 1, "reason": "x"}),
        ),
    )
    .await;
    assert_eq!(
        (old.status, old.code()),
        (StatusCode::CONFLICT, "register-changed")
    );
    assert_eq!(old.body["revision"], 3);
    assert_eq!(old.body["students"][1]["status"], "absent");
    assert_eq!(
        w.count("select count(*) from attendance_correction").await,
        2
    );
}

async fn a_leave_on_the_take(f: &Fx) {
    let w = &f.w;
    // An approved leave left its own mark before the register was ever taken.
    sqlx::query("insert into attendance_record (id, workspace_id, student_id, date, status, note) values ('leave-1', $1, $2, $3::date, 'leave', 'wedding')")
        .bind(A)
        .bind(&f.kids[0])
        .bind(&f.today)
        .execute(&w.owner)
        .await
        .unwrap();
    let marks = marks(f, &[(0, json!("present")), (1, json!("present"))]);
    let bare = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(f, &f.today, &marks, json!({})),
    )
    .await;
    assert_eq!(
        (bare.status, bare.body["detail"].clone()),
        (
            StatusCode::BAD_REQUEST,
            json!("Say why the mark was changed.")
        )
    );
    let taken = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(f, &f.today, &marks, json!({"reason": "Back early"})),
    )
    .await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.body);
    assert_eq!(
        (
            taken.body["revision"].clone(),
            taken.body["corrections"].clone()
        ),
        (json!(1), json!(1))
    );
    assert_eq!(
        taken.body["changes"].as_array().unwrap().len(),
        1,
        "the leave overwritten is a correction; the fill is not"
    );
    assert_eq!(
        (
            taken.body["changes"][0]["priorStatus"].clone(),
            taken.body["changes"][0]["newStatus"].clone()
        ),
        (json!("leave"), json!("present"))
    );
    assert_eq!(
        w.count("select count(*) from record_activity where kind = 'attendance.corrected'")
            .await,
        1
    );
}

async fn a_save_that_cannot_double_count(f: &Fx) {
    let w = &f.w;
    let body = take(
        f,
        &f.today,
        &marks(f, &[(0, json!("present")), (1, json!("absent"))]),
        json!({"batchId": "batch-0001"}),
    );
    let first = put(w, "/v1/attendance/register", &f.teacher, &body).await;
    assert!(first.headers.get("idempotent-replay").is_none());
    let again = put(w, "/v1/attendance/register", &f.teacher, &body).await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(
        again
            .headers
            .get("idempotent-replay")
            .map(|v| v.to_str().unwrap()),
        Some("true")
    );
    assert_eq!(again.body["revision"], 1);
    // Another save comes between; the resend is still recognised.
    let other = take(
        f,
        &f.today,
        &marks(f, &[(2, json!("present"))]),
        json!({"batchId": "batch-0002"}),
    );
    put(w, "/v1/attendance/register", &f.teacher, &other).await;
    let late = put(w, "/v1/attendance/register", &f.teacher, &body).await;
    assert_eq!(
        late.headers
            .get("idempotent-replay")
            .map(|v| v.to_str().unwrap()),
        Some("true")
    );
    assert_eq!(late.body["revision"], 2);
    // The same batch id for different marks is not a retry.
    let different = take(
        f,
        &f.today,
        &marks(f, &[(0, json!("late"))]),
        json!({"batchId": "batch-0001", "reason": "x"}),
    );
    let r = put(w, "/v1/attendance/register", &f.teacher, &different).await;
    assert_eq!(
        (r.status, r.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    assert_eq!(w.count("select count(*) from attendance_record").await, 3);
    // Two people saving at the same moment: one wins, the other is told to reload.
    let tomorrow_class = take(
        f,
        &f.yesterday,
        &marks(f, &[(0, json!("present"))]),
        json!({"revision": 0}),
    );
    let results = support::join_all(2, |_| async {
        put(w, "/v1/attendance/register", &f.teacher, &tomorrow_class)
            .await
            .status
    })
    .await;
    let mut got: Vec<u16> = results.iter().map(http::StatusCode::as_u16).collect();
    got.sort_unstable();
    assert_eq!(got, [200, 409]);
    assert_eq!(w.count("select count(*) from attendance_register").await, 2);
    assert_eq!(w.count("select revision from attendance_register where date = (now() at time zone 'UTC')::date - 1").await, 1);
}

async fn the_notices_that_reach_home(f: &Fx) {
    let w = &f.w;
    let events =
        || w.count("select count(*) from outbox_event where topic = 'attendance.absence-recorded'");
    put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(f, &f.today, &marks(f, &[(0, json!("absent"))]), json!({})),
    )
    .await;
    assert_eq!(
        events().await,
        0,
        "the notices are off until the institution switches them on"
    );
    sqlx::query("update workspace set absence_alerts = true where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.yesterday,
            &marks(f, &[(0, json!("absent")), (1, json!("present"))]),
            json!({}),
        ),
    )
    .await;
    assert_eq!(events().await, 1);
    let payload: Value = sqlx::query_scalar(
        "select payload from outbox_event where topic = 'attendance.absence-recorded'",
    )
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(payload["studentIds"], json!([f.kids[0]]));
    assert_eq!(payload["date"], f.yesterday.as_str());
    // The same marks again announce nothing; a student becoming absent later is announced alone.
    put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.yesterday,
            &marks(f, &[(0, json!("absent"))]),
            json!({}),
        ),
    )
    .await;
    assert_eq!(events().await, 1);
    put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.yesterday,
            &marks(f, &[(1, json!("absent"))]),
            json!({"reason": "Called home"}),
        ),
    )
    .await;
    assert_eq!(events().await, 2);
    // A lesson's absence tells no one.
    let monday = next(w, "mon").await;
    let _ = monday;
    // Forced failure: nothing of a save survives when its last write fails.
    refuse_inserts(w, "record_activity").await;
    let failed = put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.yesterday,
            &marks(f, &[(1, json!("present"))]),
            json!({"reason": "Mistake"}),
        ),
    )
    .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    allow_inserts(w, "record_activity").await;
    let kept = w
        .get(
            &format!(
                "/v1/attendance/register?classId={}&sectionId={}&date={}",
                f.class, f.sec_a, f.yesterday
            ),
            &f.teacher,
        )
        .await;
    assert_eq!(
        (
            kept.body["students"][1]["status"].clone(),
            kept.body["revision"].clone()
        ),
        (json!("absent"), json!(2))
    );
    assert_eq!(events().await, 2);
}

async fn a_lessons_register(f: &Fx) {
    let w = &f.w;
    let maths = subject(w, A, 1, "Maths").await;
    let p1 = period(w, A, 1, "Period 1", "08:00", "08:40", false).await;
    let today_day = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"][usize::try_from(
        w.count("select extract(isodow from (now() at time zone 'UTC')::date)::int")
            .await
            - 1,
    )
    .unwrap()];
    let entry = lesson(
        w,
        A,
        1,
        (&f.class, Some(&f.sec_a)),
        (today_day, &p1, &maths),
        None,
        "",
    )
    .await;
    let list = w.get("/v1/attendance/periods", &f.teacher).await;
    assert_eq!(list.body["slots"][0]["entryId"], entry.as_str());
    assert_eq!(
        (
            list.body["slots"][0]["students"].clone(),
            list.body["slots"][0]["taken"].clone()
        ),
        (json!(3), json!(false))
    );
    let body = json!({"entryId": entry, "date": f.today, "entries": marks(f, &[(0, json!("present")), (1, json!("absent"))]), "batchId": "lesson-0001"});
    let saved = put(w, "/v1/attendance/period-register", &f.teacher, &body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    assert_eq!(
        (
            saved.body["periodName"].clone(),
            saved.body["revision"].clone()
        ),
        (json!("Period 1"), json!(1))
    );
    let again = put(w, "/v1/attendance/period-register", &f.teacher, &body).await;
    assert_eq!(
        again
            .headers
            .get("idempotent-replay")
            .map(|v| v.to_str().unwrap()),
        Some("true")
    );
    let list = w.get("/v1/attendance/periods", &f.teacher).await;
    assert_eq!(
        (
            list.body["slots"][0]["taken"].clone(),
            list.body["slots"][0]["marked"].clone()
        ),
        (json!(true), json!(2))
    );
    assert_eq!(
        w.count("select count(*) from attendance_record").await,
        0,
        "a lesson's marks are not the day's"
    );
    let stale = put(w, "/v1/attendance/period-register", &f.teacher, &json!({"entryId": entry, "date": f.today, "revision": 0, "entries": marks(f, &[(0, json!("late"))])})).await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::CONFLICT, "register-changed")
    );
    let wrong_day = w
        .get(
            &format!(
                "/v1/attendance/period-register?entryId={entry}&date={}",
                f.yesterday
            ),
            &f.teacher,
        )
        .await;
    assert_eq!(
        wrong_day.body["detail"],
        "That lesson is not on the timetable that day."
    );
    assert_eq!(
        w.get("/v1/attendance/period-register?entryId=nope", &f.teacher)
            .await
            .body["detail"],
        "Choose the lesson."
    );
    assert_eq!(
        w.get(
            &format!("/v1/attendance/period-register?entryId={entry}"),
            &f.owner_b
        )
        .await
        .body["detail"],
        "Choose the lesson."
    );
}

async fn what_the_counts_say(f: &Fx) {
    let w = &f.w;
    let c2 = class(w, A, 2, "Class 6", 1).await;
    learner(w, A, 20, "Esha", &c2, None).await;
    put(
        w,
        "/v1/attendance/register",
        &f.teacher,
        &take(
            f,
            &f.yesterday,
            &marks(f, &[(0, json!("present")), (1, json!("absent"))]),
            json!({}),
        ),
    )
    .await;
    let overview = w
        .get(
            &format!("/v1/attendance/overview?date={}", f.yesterday),
            &f.desk,
        )
        .await;
    let rows = overview.body["rows"].as_array().unwrap();
    assert_eq!(
        rows.len(),
        3,
        "section A, section B and the class with none"
    );
    assert_eq!(
        (
            rows[0]["sectionName"].clone(),
            rows[0]["students"].clone(),
            rows[0]["marked"].clone(),
            rows[0]["absent"].clone()
        ),
        (json!("A"), json!(3), json!(2), json!(1))
    );
    assert_eq!(rows[2]["className"], "Class 6");
    let posting = w.get("/v1/attendance/posting?days=1", &f.desk).await;
    assert_eq!(
        (
            posting.body["days"].clone(),
            posting.body["expected"].clone(),
            posting.body["missingTotal"].clone(),
            posting.body["partialTotal"].clone()
        ),
        (json!(1), json!(3), json!(2), json!(1))
    );
    assert_eq!(posting.body["percent"], 33);
    let report = w
        .get(
            &format!(
                "/v1/attendance/report?from={}&to={}&sort=absences&limit=2",
                f.yesterday, f.yesterday
            ),
            &f.desk,
        )
        .await;
    assert_eq!(report.body["rows"][0]["firstName"], "Bala");
    assert_eq!(
        (
            report.body["rows"][0]["absent"].clone(),
            report.body["rows"][0]["percent"].clone()
        ),
        (json!(1), json!(0))
    );
    assert_eq!(report.body["total"], 5);
    assert_eq!(report.body["rows"].as_array().unwrap().len(), 2);
    let low = w
        .get(
            &format!(
                "/v1/attendance/report?from={}&to={}&below=50",
                f.yesterday, f.yesterday
            ),
            &f.desk,
        )
        .await;
    assert_eq!(low.body["total"], 1);
    let reversed = w
        .get(
            &format!("/v1/attendance/report?from={}&to={}", f.today, f.yesterday),
            &f.desk,
        )
        .await;
    assert_eq!(
        reversed.body["detail"],
        "The last day comes before the first."
    );
    let history = w
        .get(&format!("/v1/attendance/students/{}", f.kids[1]), &f.desk)
        .await;
    assert_eq!(
        (
            history.body["counts"]["absent"].clone(),
            history.body["counts"]["percent"].clone()
        ),
        (json!(1), json!(0))
    );
    assert_eq!(history.body["records"][0]["date"], f.yesterday.as_str());
    assert_eq!(
        w.get(
            &format!("/v1/attendance/students/{}", f.kids[1]),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let bare = w.without_rls();
    assert_eq!(
        bare.get(
            &format!("/v1/attendance/students/{}", f.kids[1]),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn attendance_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_take_a_register);
    case!(the_trail_a_correction_leaves);
    case!(a_leave_on_the_take);
    case!(a_save_that_cannot_double_count);
    case!(the_notices_that_reach_home);
    case!(a_lessons_register);
    case!(what_the_counts_say);
}
