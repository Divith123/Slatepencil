//! The spreadsheet imports end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. Each case mirrors something `data-imports.e2e-spec.ts` or the row specs of the
//! legacy promise: a check writes nothing, a file with problems is still imported for its good
//! rows, the same file is not added twice, and a failure leaves nothing behind.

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
use support::World;

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const RLS: [&str; 3] = [
    include_str!("../../../../crates/persistence/rls/parts/platform/bulk.sql"),
    include_str!("../../../../crates/persistence/rls/parts/platform/integrations.sql"),
    include_str!("../../../../crates/persistence/rls/parts/comms/workflows.sql"),
];

struct Fx {
    world: World,
    admin: String,
    teacher: String,
    guardian: String,
    owner_b: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in RLS {
        sqlx::raw_sql(part).execute(&world.owner).await.unwrap();
    }
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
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

async fn import(f: &Fx, cookie: &str, path: &str, body: &Value) -> support::Reply {
    f.world.post(path, cookie, body).await
}

fn rows(items: &[Value]) -> Value {
    json!({ "rows": items })
}

async fn count(f: &Fx, sql: &str) -> i64 {
    f.world.count(sql).await
}

async fn who_may_import_what(f: &Fx) {
    let body = rows(&[json!({"name": "Maths"})]);
    for path in [
        "/v1/import/classes",
        "/v1/import/subjects",
        "/v1/import/fees",
        "/v1/import/dues",
        "/v1/import/applicants",
        "/v1/import/members",
        "/v1/import/guardians",
        "/v1/import/books",
        "/v1/import/transport",
        "/v1/students/import",
    ] {
        assert_eq!(
            import(f, &f.guardian, path, &body).await.status,
            StatusCode::FORBIDDEN,
            "{path} is not for a parent"
        );
        let signed_out = f.world.call("POST", path, None, &[], Some(&body)).await;
        assert_eq!(signed_out.status, StatusCode::UNAUTHORIZED, "{path}");
    }
    // A teacher edits the timetable but does not run the institution, its fees or its members.
    for path in [
        "/v1/import/classes",
        "/v1/import/fees",
        "/v1/import/members",
    ] {
        let reply = import(f, &f.teacher, path, &body).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{path}");
    }
}

async fn the_request_itself(f: &Fx) {
    let path = "/v1/import/subjects";
    for (body, said) in [
        (json!({}), "Import at most 10000 rows at a time."),
        (json!({"rows": []}), "There are no rows to import."),
        (json!({"rows": "x"}), "Import at most 10000 rows at a time."),
        (
            json!({"rows": [{}], "dryRun": "yes"}),
            "dryRun must be a boolean value",
        ),
        (
            json!({"rows": [{}], "repeat": 1}),
            "repeat must be a boolean value",
        ),
    ] {
        let reply = import(f, &f.admin, path, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(said))
        );
    }
    let many: Vec<Value> = (0..301).map(|n| json!({"name": format!("S{n}")})).collect();
    let reply = import(f, &f.admin, path, &rows(&many)).await;
    assert_eq!(
        reply.body["detail"],
        "Import at most 300 subjects at a time."
    );
    assert_eq!(count(f, "select count(*) from subject").await, 0);
}

async fn subjects(f: &Fx) {
    let file = rows(&[
        json!({"name": "Maths", "code": "MA"}),
        json!({"name": "maths"}),
        json!({"name": ""}),
        json!({"name": "Art"}),
    ]);
    let check = import(
        f,
        &f.admin,
        "/v1/import/subjects",
        &json!({"rows": file["rows"], "dryRun": true}),
    )
    .await;
    assert_eq!(check.status, StatusCode::OK);
    assert_eq!(
        (
            &check.body["dryRun"],
            &check.body["total"],
            &check.body["valid"],
            &check.body["toAdd"],
            &check.body["created"]
        ),
        (&json!(true), &json!(4), &json!(2), &json!(2), &json!(0))
    );
    assert_eq!(check.body["importedBefore"], Value::Null);
    let messages: Vec<&str> = check.body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["message"].as_str().unwrap())
        .collect();
    assert_eq!(
        messages,
        ["maths is listed twice.", "The {subject} name is missing."]
    );
    assert_eq!(
        count(f, "select count(*) from subject").await,
        0,
        "a check writes nothing"
    );

    let done = import(f, &f.admin, "/v1/import/subjects", &file).await;
    assert_eq!(
        (done.status, &done.body["created"]),
        (StatusCode::OK, &json!(2))
    );
    assert_eq!(
        count(
            f,
            "select count(*) from subject where workspace_id = 'w-aaaaaaaa'"
        )
        .await,
        2
    );
    assert_eq!(count(f, "select count(*) from data_import where kind = 'subjects' and created = 2 and left_out = 2").await, 1);

    // The same file again changes nothing, and is no problem.
    let again = import(f, &f.admin, "/v1/import/subjects", &file).await;
    assert_eq!(
        (
            again.status,
            &again.body["created"],
            &again.body["alreadyThere"]
        ),
        (StatusCode::OK, &json!(0), &json!(2))
    );
    assert_eq!(count(f, "select count(*) from data_import").await, 1);

    // After the subjects were deleted, the same file is a file sent twice by mistake.
    sqlx::query("delete from subject")
        .execute(&f.world.owner)
        .await
        .unwrap();
    let refused = import(f, &f.admin, "/v1/import/subjects", &file).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::CONFLICT, "import-repeated")
    );
    assert_eq!(refused.body["before"]["created"], 2);
    assert_eq!(refused.body["before"]["byName"], "Person admin");
    assert!(
        refused.body["detail"]
            .as_str()
            .unwrap()
            .contains("Nothing was added again.")
    );
    let check = import(
        f,
        &f.admin,
        "/v1/import/subjects",
        &json!({"rows": file["rows"], "dryRun": true}),
    )
    .await;
    assert_eq!(check.body["importedBefore"]["created"], 2);
    let meant = import(
        f,
        &f.admin,
        "/v1/import/subjects",
        &json!({"rows": file["rows"], "repeat": true}),
    )
    .await;
    assert_eq!(
        (meant.status, &meant.body["created"]),
        (StatusCode::OK, &json!(2))
    );
}

async fn a_double_click(f: &Fx) {
    let file = rows(&[json!({"name": "Physics"}), json!({"name": "Chemistry"})]);
    let replies = support::join_all(4, |_| import(f, &f.admin, "/v1/import/subjects", &file)).await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    let created: i64 = replies
        .iter()
        .map(|r| r.body["created"].as_i64().unwrap())
        .sum();
    assert_eq!(created, 2, "the two subjects were added once");
    assert_eq!(count(f, "select count(*) from subject").await, 2);
    assert_eq!(count(f, "select count(*) from data_import").await, 1);
}

async fn a_failure_leaves_nothing(f: &Fx) {
    sqlx::raw_sql(
        "create function refuse_log() returns trigger language plpgsql as $$ begin raise exception 'no log today'; end $$;
         create trigger refuse_log before insert on data_import for each row execute function refuse_log();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let reply = import(
        f,
        &f.admin,
        "/v1/import/books",
        &rows(&[json!({"title": "Emma"})]),
    )
    .await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!reply.body.to_string().contains("no log today"));
    assert_eq!(
        count(f, "select count(*) from library_book").await,
        0,
        "all or nothing"
    );
}

async fn books_and_the_small_ones(f: &Fx) {
    let reply = import(
        f,
        &f.admin,
        "/v1/import/books",
        &rows(&[
            json!({"title": "Emma", "author": "Austen", "category": "Non Fiction", "copies": "3"}),
            json!({"title": "Dune", "copies": 0}),
        ]),
    )
    .await;
    assert_eq!(
        (
            reply.body["created"].clone(),
            reply.body["errors"][0]["message"].clone()
        ),
        (
            json!(1),
            json!("Copies must be a whole number from 1 to 9999.")
        )
    );
    let (category, total, available): (String, i32, i32) =
        sqlx::query_as("select category, copies_total, copies_available from library_book")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!((category.as_str(), total, available), ("non-fiction", 3, 3));

    // Seats: a student, a route and a stop.
    let student = f.world.student(A, 1).await;
    sqlx::raw_sql(
        "insert into transport_route (id, workspace_id, name, code) values ('r1', 'w-aaaaaaaa', 'North', 'N1');
         insert into transport_stop (id, workspace_id, route_id, name) values ('s1', 'w-aaaaaaaa', 'r1', 'Main gate');",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let file = rows(&[
        json!({"admissionNumber": "a-1", "routeCode": "n1", "stopName": "main gate"}),
        json!({"admissionNumber": "A-9", "routeCode": "N1"}),
        json!({"admissionNumber": "A-1", "routeCode": "X9"}),
    ]);
    let reply = import(f, &f.admin, "/v1/import/transport", &file).await;
    let messages: Vec<String> = reply.body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["message"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(reply.body["created"], 1);
    assert_eq!(
        messages,
        [
            "No one has the {idNumber} \"A-9\". Add them first.",
            "Route \"X9\" is not on the road. Add it first."
        ]
    );
    let seat: (String, Option<String>) =
        sqlx::query_as("select student_id, stop_id from transport_allocation")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(seat, (student, Some("s1".to_owned())));
}

async fn fees_dues_and_guardians(f: &Fx) {
    f.world.student(A, 7).await;
    let class = format!("class-{A}");
    let year = time::OffsetDateTime::now_utc().year();
    let fees = rows(&[
        json!({"name": "Tuition", "amount": "1,500.50", "dueDate": format!("05/04/{year}"), "className": "Class 5"}),
        json!({"name": "Bus", "amount": "20", "dueDate": format!("{year}-04-05")}),
        json!({"name": "Lab", "amount": "20", "dueDate": format!("{year}-04-05"), "className": "Class 9"}),
    ]);
    let reply = import(f, &f.admin, "/v1/import/fees", &fees).await;
    assert_eq!(reply.body["created"], 2, "{}", reply.body);
    assert_eq!(
        reply.body["errors"][0]["message"],
        "{Group} \"Class 9\" is not in this {institution}. Add it first, or leave the {group} blank for every {person}."
    );
    let tuition: (i64, Option<String>) =
        sqlx::query_as("select amount, class_id from fee_item where name = 'Tuition'")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(tuition, (150_050, Some(class)));

    let dues = rows(&[
        json!({"admissionNumber": "a-7", "amount": "50"}),
        json!({"admissionNumber": "A-8", "amount": "5"}),
    ]);
    let reply = import(f, &f.admin, "/v1/import/dues", &dues).await;
    assert_eq!(reply.body["created"], 1);
    assert_eq!(
        reply.body["errors"][0]["message"],
        "No {person} has the {idNumber} A-8. Add the {person.many} first."
    );
    let due: (String, i64) = sqlx::query_as("select name, amount from fee_charge")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(due, ("Opening balance".to_owned(), 5000));

    let people = rows(&[
        json!({"admissionNumber": "A-7", "name": "Rita Rao", "relation": "mum", "phone": "9876543210"}),
        json!({"admissionNumber": "A-7", "name": "Sam Rao"}),
    ]);
    let reply = import(f, &f.admin, "/v1/import/guardians", &people).await;
    assert_eq!(reply.body["created"], 2);
    let primary: Vec<(String, bool)> =
        sqlx::query_as("select name, is_primary from guardian order by name")
            .fetch_all(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(
        primary,
        [("Rita Rao".to_owned(), true), ("Sam Rao".to_owned(), false)]
    );
}

async fn enquiries_and_members(f: &Fx) {
    f.world.student(A, 50).await;
    let file = rows(&[
        json!({"firstName": "Asha", "lastName": "Rao", "phone": "9876543210", "stage": "applied", "className": "5"}),
        json!({"firstName": "Ravi", "stage": "declined"}),
        json!({"firstName": "Meera", "stage": "lead", "enquiredOn": "01/02/2024"}),
    ]);
    let reply = import(f, &f.admin, "/v1/import/applicants", &file).await;
    assert_eq!(reply.body["created"], 2, "{}", reply.body);
    assert_eq!(
        reply.body["errors"][0]["message"],
        "Say why the place was declined."
    );
    let applied: Vec<(String, String, bool)> = sqlx::query_as(
        "select first_name, stage, applied_on is not null from applicant order by first_name",
    )
    .fetch_all(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(
        applied,
        [
            ("Asha".to_owned(), "applied".to_owned(), true),
            ("Meera".to_owned(), "enquiry".to_owned(), false)
        ]
    );
    assert_eq!(count(f, "select count(*) from applicant_document").await, 1);
    assert_eq!(
        count(
            f,
            "select count(*) from record_activity where kind = 'applicant.created'"
        )
        .await,
        2
    );

    let invite = rows(&[
        json!({"email": "new@school.test", "role": "Teacher"}),
        json!({"email": "NEW@school.test", "role": "teacher"}),
        json!({"email": "u-admin@example.test"}),
        json!({"email": "bad"}),
        json!({"email": "x@school.test", "role": "cook"}),
    ]);
    let check = import(
        f,
        &f.admin,
        "/v1/import/members",
        &json!({"rows": invite["rows"], "dryRun": true}),
    )
    .await;
    assert_eq!(
        (&check.body["toAdd"], &check.body["alreadyThere"]),
        (&json!(1), &json!(1))
    );
    assert!(
        check.body.get("importedBefore").is_none(),
        "members are not logged"
    );
    assert_eq!(
        count(f, "select count(*) from workspace_invitation").await,
        0
    );
    let done = import(f, &f.admin, "/v1/import/members", &invite).await;
    assert_eq!(done.body["created"], 1);
    let sent: (String, String) = sqlx::query_as("select email, role from workspace_invitation")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(sent, ("new@school.test".to_owned(), "teacher".to_owned()));
    assert_eq!(
        count(
            f,
            "select count(*) from security_event where kind = 'invitation.sent'"
        )
        .await,
        1
    );
    let payload: Value =
        sqlx::query_scalar("select payload from outbox_event where topic = 'invitation.sent'")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert!(
        payload["sealedToken"]
            .as_str()
            .unwrap()
            .matches('.')
            .count()
            == 2,
        "the token travels sealed"
    );
    assert!(payload.get("token").is_none());
    assert_eq!(
        count(f, "select count(*) from data_import where kind = 'members'").await,
        0
    );
}

async fn classes(f: &Fx) {
    let file = rows(&[
        json!({"name": "Class 7", "stage": "Middle School", "sections": "A,B", "capacity": "30"}),
        json!({"name": "class 7", "sections": "C"}),
        json!({"name": "Class 5", "sections": "A,Z"}),
        json!({"name": "Grade 8", "capacity": "40"}),
    ]);
    let check = import(
        f,
        &f.admin,
        "/v1/import/classes",
        &json!({"rows": file["rows"], "dryRun": true}),
    )
    .await;
    assert_eq!(
        (
            &check.body["classesToAdd"],
            &check.body["sectionsToAdd"],
            &check.body["valid"],
            &check.body["toAdd"]
        ),
        (&json!(2), &json!(5), &json!(2), &json!(2)),
        "{}",
        check.body
    );
    assert_eq!(count(f, "select count(*) from school_class").await, 0);
    sqlx::query("insert into school_class (id, workspace_id, name, position) values ('c5', $1, 'Class 5', 3)").bind(A).execute(&f.world.owner).await.unwrap();
    sqlx::query("insert into class_section (id, class_id, name) values ('sa', 'c5', 'a')")
        .execute(&f.world.owner)
        .await
        .unwrap();
    let done = import(f, &f.admin, "/v1/import/classes", &file).await;
    assert_eq!(done.body["created"], 2, "{}", done.body);
    let made: Vec<(String, Option<String>, i32)> =
        sqlx::query_as("select name, stage, position from school_class where name = 'Class 7'")
            .fetch_all(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(made, [("Class 7".to_owned(), Some("middle".to_owned()), 4)]);
    let sections: Vec<(String, Option<i32>)> = sqlx::query_as("select s.name, s.capacity from class_section s join school_class c on c.id = s.class_id where c.name = 'Class 7' order by s.name").fetch_all(&f.world.owner).await.unwrap();
    assert_eq!(
        sections,
        [
            ("A".to_owned(), Some(30)),
            ("B".to_owned(), Some(30)),
            ("C".to_owned(), None)
        ]
    );
    assert_eq!(
        count(
            f,
            "select count(*) from class_section where class_id = 'c5'"
        )
        .await,
        2,
        "the section it lacked was added"
    );
}

async fn students(f: &Fx) {
    let file = rows(&[
        json!({"fullName": "Asha Rao", "admissionNumber": "S-1", "className": "Class 6", "sectionName": "A", "guardianName": "Rita Rao", "guardianPhone": "9876543210"}),
        json!({"fullName": "Ravi Nair", "admissionNumber": "s-1"}),
        json!({"fullName": "Meera Das", "status": "left", "className": "Class 6"}),
        json!({"fullName": "Tom Roy", "className": "Class 9", "sectionName": "Q"}),
    ]);
    let check = import(
        f,
        &f.admin,
        "/v1/students/import",
        &json!({"rows": file["rows"], "dryRun": true}),
    )
    .await;
    assert_eq!(check.status, StatusCode::OK, "{}", check.body);
    assert_eq!(
        (
            &check.body["valid"],
            &check.body["errors"].as_array().unwrap().len()
        ),
        (&json!(1), &3)
    );
    assert_eq!(
        check.body["errors"][2]["message"],
        "{Group} \"Class 9\" does not exist."
    );
    let mut body = json!({"rows": file["rows"], "createMissingClasses": true, "dryRun": true});
    let check = import(f, &f.admin, "/v1/students/import", &body).await;
    assert_eq!(check.body["classesToCreate"], json!(["Class 6", "Class 9"]));
    body["dryRun"] = json!(false);
    let done = import(f, &f.admin, "/v1/students/import", &body).await;
    assert_eq!(
        (done.status, &done.body["created"], &done.body["toAdd"]),
        (StatusCode::OK, &json!(2), &json!(2)),
        "{}",
        done.body
    );
    assert_eq!(
        done.body["errors"][0]["message"],
        "{IdNumber} s-1 appears twice in the file."
    );
    assert_eq!(
        done.body["errors"][1]["message"],
        "A former {person} is not in {a group}; leave the {group} blank."
    );
    assert_eq!(
        count(
            f,
            "select count(*) from student where workspace_id = 'w-aaaaaaaa'"
        )
        .await,
        2
    );
    assert_eq!(
        count(f, "select count(*) from guardian where is_primary").await,
        1
    );
    assert_eq!(
        count(
            f,
            "select count(*) from school_class where name in ('Class 6', 'Class 9')"
        )
        .await,
        2
    );
    assert_eq!(
        count(
            f,
            "select count(*) from outbox_event where topic = 'student.created'"
        )
        .await,
        2
    );
    assert_eq!(
        count(
            f,
            "select count(*) from record_activity where kind = 'student.created'"
        )
        .await,
        2
    );
    // The student loaded again is no problem.
    let again = import(
        f,
        &f.admin,
        "/v1/students/import",
        &json!({"rows": [{"fullName": "Asha Rao", "admissionNumber": "S-1"}]}),
    )
    .await;
    assert_eq!(
        (
            again.body["created"].clone(),
            again.body["alreadyThere"].clone()
        ),
        (json!(0), json!(1))
    );
    let taken = import(
        f,
        &f.admin,
        "/v1/students/import",
        &json!({"rows": [{"fullName": "Someone Else", "admissionNumber": "s-1"}]}),
    )
    .await;
    assert_eq!(
        taken.body["errors"][0]["message"],
        "{IdNumber} s-1 is already used by Asha Rao."
    );
}

async fn another_institution(f: &Fx) {
    let b_student = "00000000-0000-4000-8000-000000000999";
    sqlx::query("insert into student (id, workspace_id, first_name, admission_number) values ($1, $2, 'Bee', 'B-1')")
        .bind(b_student)
        .bind(B)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let reply = import(
        f,
        &f.admin,
        "/v1/import/guardians",
        &rows(&[json!({"admissionNumber": "B-1", "name": "Intruder"})]),
    )
    .await;
    assert_eq!(reply.body["created"], 0);
    assert_eq!(
        reply.body["errors"][0]["message"],
        "No {person} has the {idNumber} B-1. Add the {person.many} first."
    );
    assert_eq!(count(f, "select count(*) from guardian").await, 0);
    // B's owner imports into B only.
    let reply = import(
        f,
        &f.owner_b,
        "/v1/import/subjects",
        &rows(&[json!({"name": "Maths"})]),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        count(
            f,
            "select count(*) from subject where workspace_id = 'w-bbbbbbbb'"
        )
        .await,
        1
    );
    assert_eq!(
        count(
            f,
            "select count(*) from subject where workspace_id = 'w-aaaaaaaa'"
        )
        .await,
        0
    );
    // Without row-level security the application still isolates on its own.
    let owner = f.world.without_rls();
    let reply = owner
        .post(
            "/v1/import/guardians",
            &f.admin,
            &rows(&[json!({"admissionNumber": "B-1", "name": "Intruder"})]),
        )
        .await;
    assert_eq!(reply.body["created"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn imports_end_to_end() {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_import_what);
    case!(the_request_itself);
    case!(subjects);
    case!(a_double_click);
    case!(a_failure_leaves_nothing);
    case!(books_and_the_small_ones);
    case!(fees_dues_and_guardians);
    case!(enquiries_and_members);
    case!(classes);
    case!(students);
    case!(another_institution);
}
