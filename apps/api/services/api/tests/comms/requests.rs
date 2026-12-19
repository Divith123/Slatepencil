//! Requests end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role.
//! Each case repeats something the legacy `requests.e2e-spec.ts` and the access matrix promise:
//! routing by type, decisions, leave on the register, escalation, the portal and removal.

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
use support::{Reply, World};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const NOBODY: &str = "3f2c1a9e-0000-4000-8000-000000000001";

struct Person {
    cookie: String,
    member: String,
}

struct Fx {
    world: World,
    owner: String,
    admin: String,
    teacher: Person,
    accountant: Person,
    desk: Person,
    staff: Person,
    mother: String,
    father: String,
    owner_b: String,
    student: String,
    sibling: String,
    stranger: String,
}

fn uuid(kind: u32, n: u32) -> String {
    format!("00000000-0000-4000-{kind:04}-{n:012}")
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    sqlx::raw_sql(include_str!(
        "../../../../crates/persistence/rls/parts/people/admissions.sql"
    ))
    .execute(&world.owner)
    .await
    .unwrap();
    let (founder_a, owner) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(A, &founder_a, "owner").await;
    world.member(B, &founder_b, "owner").await;
    let staff = |label: &'static str, role: &'static str| {
        let world = &world;
        async move {
            let (member, cookie) = world.staff_member(A, label, role).await;
            Person { cookie, member }
        }
    };
    let admin = staff("admin", "admin").await.cookie;
    let teacher = staff("teacher", "teacher").await;
    let accountant = staff("accountant", "accountant").await;
    let desk = staff("desk", "front-desk").await;
    let staff_member = staff("staff", "staff").await;
    let mut parents = Vec::new();
    for label in ["mother", "father"] {
        let (_, cookie) = world.staff_member(A, label, "guardian").await;
        sqlx::query("update \"user\" set email_verified = true where id = $1")
            .bind(format!("u-{label}"))
            .execute(&world.owner)
            .await
            .unwrap();
        parents.push(cookie);
    }
    let class = uuid(1, 1);
    sqlx::query("insert into school_class (id, workspace_id, name) values ($1, $2, 'Class 5')")
        .bind(&class)
        .bind(A)
        .execute(&world.owner)
        .await
        .unwrap();
    let mut kids = Vec::new();
    for (n, first, email) in [
        (1, "Asha", Some("u-mother@example.test")),
        (2, "Ravi", Some("u-mother@example.test")),
        (3, "Meera", None),
    ] {
        let id = uuid(2, n);
        sqlx::query("insert into student (id, workspace_id, first_name, last_name, class_id) values ($1, $2, $3, 'Rao', $4)")
            .bind(&id).bind(A).bind(first).bind(&class).execute(&world.owner).await.unwrap();
        if let Some(email) = email {
            sqlx::query("insert into guardian (id, student_id, name, email) values ($1, $2, 'Guardian', $3)")
                .bind(uuid(3, n)).bind(&id).bind(email).execute(&world.owner).await.unwrap();
        }
        kids.push(id);
    }
    // The father is Ravi's guardian too.
    sqlx::query("insert into guardian (id, student_id, name, email) values ($1, $2, 'Father', 'u-father@example.test')")
        .bind(uuid(3, 9)).bind(&kids[1]).execute(&world.owner).await.unwrap();
    let mut parents = parents.into_iter();
    Fx {
        world,
        owner,
        admin,
        teacher,
        accountant,
        desk,
        staff: staff_member,
        mother: parents.next().unwrap(),
        father: parents.next().unwrap(),
        owner_b,
        student: kids[0].clone(),
        sibling: kids[1].clone(),
        stranger: kids[2].clone(),
    }
}

fn said(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

fn ids(reply: &Reply) -> Vec<String> {
    reply.body["requests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_owned())
        .collect()
}

impl Fx {
    async fn raise(&self, who: &str, body: Value) -> Reply {
        self.world.post("/v1/requests", who, &body).await
    }

    async fn fee(&self) -> String {
        let reply = self
            .raise(
                &self.desk.cookie,
                json!({"type": "fee", "subject": "Instalments for term 2", "studentId": self.student}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        reply.body["request"]["id"].as_str().unwrap().to_owned()
    }

    async fn act(&self, who: &str, id: &str, action: &str, body: Value) -> Reply {
        self.world
            .post(&format!("/v1/requests/{id}/{action}"), who, &body)
            .await
    }

    async fn today(&self) -> String {
        sqlx::query_scalar("select (now() at time zone 'UTC')::date::text")
            .fetch_one(&self.world.owner)
            .await
            .unwrap()
    }
}

async fn numbers_and_due_days(f: &Fx) {
    let w = &f.world;
    let first = f
        .raise(
            &f.desk.cookie,
            json!({"type": "certificate", "subject": "Bonafide letter", "studentId": f.student}),
        )
        .await;
    assert_eq!(first.status, StatusCode::CREATED, "{:?}", first.body);
    let second = f
        .raise(&f.desk.cookie, json!({"type": "certificate", "subject": "Transfer certificate", "studentId": f.student, "priority": "urgent"}))
        .await;
    let elsewhere = w
        .post(
            "/v1/requests",
            &f.owner_b,
            &json!({"type": "other", "subject": "Lost umbrella"}),
        )
        .await;
    let n = |r: &Reply| r.body["request"]["number"].as_i64().unwrap();
    assert_eq!(
        (n(&first), n(&second), n(&elsewhere)),
        (1, 2, 1),
        "numbered per institution"
    );
    let days: i64 = sqlx::query_scalar("select (due_on - (now() at time zone 'UTC')::date)::bigint from service_request where number = 1 and workspace_id = $1")
        .bind(A).fetch_one(&w.owner).await.unwrap();
    assert_eq!(days, 5);
    let days: i64 = sqlx::query_scalar("select (due_on - (now() at time zone 'UTC')::date)::bigint from service_request where number = 2 and workspace_id = $1")
        .bind(A).fetch_one(&w.owner).await.unwrap();
    assert_eq!(days, 2, "an urgent request gets half the time");
    let r = &first.body["request"];
    assert_eq!(
        (
            r["status"].as_str(),
            r["channel"].as_str(),
            r["raisedBy"]["kind"].as_str(),
            r["student"]["name"].as_str(),
            r["student"]["className"].as_str(),
            r["overdue"].as_bool()
        ),
        (
            Some("open"),
            Some("desk"),
            Some("staff"),
            Some("Asha Rao"),
            Some("Class 5"),
            Some(false)
        )
    );
    assert_eq!(r["updates"][0]["kind"], "raised");
    for (body, sentence) in [
        (
            json!({"type": "leave", "subject": "Away", "studentId": f.student}),
            "Choose the days of the leave.",
        ),
        (
            json!({"type": "fee", "subject": "Bill"}),
            "Choose the {person} it is about.",
        ),
        (
            json!({"type": "other", "subject": "   "}),
            "Say in a few words what it is about.",
        ),
        (
            json!({"type": "fee", "subject": "Bill", "studentId": NOBODY}),
            "That {person} was not found.",
        ),
        (
            json!({"type": "leave", "subject": "Away", "studentId": f.student, "fromDate": "2026-11-18", "toDate": "2026-11-16"}),
            "The leave cannot end before it starts.",
        ),
        (
            json!({"type": "leave", "subject": "Away", "studentId": f.student, "fromDate": "2026-01-01", "toDate": "2026-06-01"}),
            "A leave can cover at most 62 days.",
        ),
        (
            json!({"type": "leave", "subject": "Away", "studentId": f.student, "fromDate": "1999-01-01"}),
            "Choose the days of the leave.",
        ),
        (
            json!({"type": "nonsense", "subject": "x"}),
            "Choose what the request is about.",
        ),
    ] {
        let reply = f.raise(&f.desk.cookie, body.clone()).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
    // The portal channel is a desk's way of saying "someone told me"; it is filed as the desk.
    let portal = f
        .raise(
            &f.desk.cookie,
            json!({"type": "other", "subject": "Heard", "channel": "portal"}),
        )
        .await;
    assert_eq!(portal.body["request"]["channel"], "desk");
    let phone = f
        .raise(
            &f.desk.cookie,
            json!({"type": "other", "subject": "Called", "channel": "phone"}),
        )
        .await;
    assert_eq!(phone.body["request"]["channel"], "phone");
    // A student's timeline says a request was raised, in the words of the type.
    let line: String = sqlx::query_scalar("select summary from record_activity where target_id = $1 and kind = 'request.raised' order by created_at limit 1")
        .bind(&f.student).fetch_one(&w.owner).await.unwrap();
    assert_eq!(
        line,
        "raised a certificate or letter request: Bonafide letter"
    );
}

async fn routing(f: &Fx) {
    let w = &f.world;
    let fee = f.fee().await;
    let q = |who: &str, query: &str| {
        let path = format!("/v1/requests?{query}");
        let who = who.to_owned();
        async move { w.get(&path, &who).await }
    };
    assert!(ids(&q(&f.accountant.cookie, "queue=needs-me").await).contains(&fee));
    assert!(!ids(&q(&f.teacher.cookie, "queue=all").await).contains(&fee));
    assert_eq!(
        w.get(&format!("/v1/requests/{fee}"), &f.teacher.cookie)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(ids(&q(&f.desk.cookie, "queue=mine").await), [fee.as_str()]);
    assert!(!ids(&q(&f.desk.cookie, "queue=needs-me").await).contains(&fee));
    assert_eq!(
        w.get("/v1/requests/counts", &f.accountant.cookie)
            .await
            .body["needsMe"],
        1
    );
    let decide = f
        .act(
            &f.desk.cookie,
            &fee,
            "decision",
            json!({"outcome": "approved"}),
        )
        .await;
    assert_eq!(
        (decide.status, said(&decide)),
        (
            StatusCode::FORBIDDEN,
            "This request is decided by someone else. Escalate it if it is stuck."
        )
    );
    assert!(ids(&q(&f.owner, "queue=needs-me").await).contains(&fee));
    // Searches: by number, by title, by the student's name.
    for query in ["q=REQ-0001", "q=1", "q=req0001", "q=instal", "q=asha"] {
        assert_eq!(
            ids(&q(&f.accountant.cookie, &format!("queue=all&{query}")).await),
            [fee.as_str()],
            "{query}"
        );
    }
    assert_eq!(
        q(&f.accountant.cookie, "queue=all&q=nothing").await.body["total"],
        0
    );
    assert_eq!(
        q(
            &f.accountant.cookie,
            "queue=all&type=fee&status=open&sort=newest"
        )
        .await
        .body["total"],
        1
    );
    assert_eq!(
        q(&f.accountant.cookie, "queue=all&type=leave").await.body["total"],
        0
    );
    for (query, sentence) in [
        (
            "queue=everything",
            "queue must be one of the following values: needs-me, all, mine",
        ),
        (
            "sort=oldest",
            "sort must be one of the following values: due, newest",
        ),
        ("limit=0", "limit must not be less than 1"),
    ] {
        let reply = q(&f.desk.cookie, query).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{query}"
        );
    }
    let today = f.today().await;
    assert_eq!(q(&f.desk.cookie, "queue=all").await.body["today"], today);
    let counts = w.get("/v1/requests/counts", &f.owner).await.body;
    assert_eq!(
        (
            counts["overdue"].clone(),
            counts["escalated"].clone(),
            counts["dueToday"].clone()
        ),
        (json!(0), json!(0), json!(0))
    );
    sqlx::query(
        "update service_request set due_on = ((now() at time zone 'UTC')::date - 1) where id = $1",
    )
    .bind(&fee)
    .execute(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        w.get("/v1/requests/counts", &f.owner).await.body["overdue"],
        1
    );
    assert_eq!(
        w.get(&format!("/v1/requests/{fee}"), &f.desk.cookie)
            .await
            .body["request"]["overdue"],
        true
    );
}

async fn the_access_matrix(f: &Fx) {
    let w = &f.world;
    // (who, route) -> may they reach the handler, as the legacy access matrix wrote it.
    let call = |who: &str, method: &'static str, path: String| {
        let who = who.to_owned();
        async move {
            let empty = json!({});
            w.call(
                method,
                &path,
                Some(&who),
                &[],
                (method == "POST").then_some(&empty),
            )
            .await
            .status
        }
    };
    assert_eq!(
        call(&f.staff.cookie, "GET", "/v1/requests".into()).await,
        StatusCode::OK
    );
    assert_eq!(
        call(&f.staff.cookie, "POST", "/v1/requests".into()).await,
        StatusCode::FORBIDDEN
    );
    assert_ne!(
        call(&f.teacher.cookie, "POST", "/v1/requests".into()).await,
        StatusCode::FORBIDDEN
    );
    assert_ne!(
        call(
            &f.accountant.cookie,
            "POST",
            format!("/v1/requests/{NOBODY}/decision")
        )
        .await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&f.desk.cookie, "DELETE", format!("/v1/requests/{NOBODY}")).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&f.admin, "DELETE", format!("/v1/requests/{NOBODY}")).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&f.staff.cookie, "GET", "/v1/requests/handlers".into()).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&f.desk.cookie, "GET", "/v1/requests/handlers".into()).await,
        StatusCode::OK
    );
    assert_eq!(
        call(&f.mother, "GET", "/v1/requests".into()).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&f.teacher.cookie, "GET", "/v1/portal/requests".into()).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&f.teacher.cookie, "GET", "/v1/portal/forms".into()).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&f.mother, "GET", "/v1/portal/requests".into()).await,
        StatusCode::OK
    );
    assert_eq!(
        w.call("GET", "/v1/requests", None, &[], None).await.status,
        StatusCode::UNAUTHORIZED
    );
    // The portal's routes are closed to every staff role, whatever its rights in the school.
    for staff in [
        &f.owner,
        &f.admin,
        &f.teacher.cookie,
        &f.accountant.cookie,
        &f.desk.cookie,
        &f.staff.cookie,
    ] {
        for (method, path) in [
            ("GET", "/v1/portal/requests".to_owned()),
            ("POST", "/v1/portal/requests".to_owned()),
            ("POST", format!("/v1/portal/requests/{NOBODY}/comments")),
            ("POST", format!("/v1/portal/requests/{NOBODY}/withdraw")),
            ("GET", "/v1/portal/forms".to_owned()),
            (
                "GET",
                format!("/v1/portal/forms/{NOBODY}/children/{NOBODY}"),
            ),
            (
                "PUT",
                format!("/v1/portal/forms/{NOBODY}/children/{NOBODY}"),
            ),
            (
                "POST",
                format!("/v1/portal/forms/{NOBODY}/children/{NOBODY}/withdraw"),
            ),
        ] {
            let empty = json!({});
            let reply = w
                .call(
                    method,
                    &path,
                    Some(staff),
                    &[("content-type", "application/json")],
                    (method != "GET").then_some(&empty),
                )
                .await;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
        }
    }
    let handlers = w.get("/v1/requests/handlers", &f.desk.cookie).await;
    let names: Vec<&str> = handlers.body["handlers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["name"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"Person accountant")
            && !names.contains(&"Person staff")
            && !names.contains(&"Person mother"),
        "{names:?}"
    );
}

async fn complaints(f: &Fx) {
    let w = &f.world;
    let complaint = f
        .raise(
            &f.teacher.cookie,
            json!({"type": "complaint", "subject": "Bullying on the bus", "studentId": f.student}),
        )
        .await;
    let id = complaint.body["request"]["id"].as_str().unwrap().to_owned();
    for outsider in [&f.accountant.cookie, &f.desk.cookie, &f.staff.cookie] {
        let all = w.get("/v1/requests?queue=all", outsider).await;
        assert!(!ids(&all).contains(&id));
        assert_eq!(
            w.get(&format!("/v1/requests/{id}"), outsider).await.status,
            StatusCode::NOT_FOUND
        );
    }
    let own = w
        .get(&format!("/v1/requests/{id}"), &f.teacher.cookie)
        .await;
    assert_eq!(own.body["request"]["can"]["handle"], false);
    assert!(ids(&w.get("/v1/requests?queue=needs-me", &f.owner).await).contains(&id));
    let timeline: Vec<String> =
        sqlx::query_scalar("select summary from record_activity where target_id = $1")
            .bind(&f.student)
            .fetch_all(&w.owner)
            .await
            .unwrap();
    assert!(
        !timeline.iter().any(|s| s.contains("Bullying")),
        "a complaint is not written on the student's timeline"
    );
}

async fn deciding(f: &Fx) {
    let w = &f.world;
    let fee = f.fee().await;
    let account = &f.accountant.cookie;
    for (body, status, sentence) in [
        (
            json!({"outcome": "resolved"}),
            StatusCode::BAD_REQUEST,
            "Approve or decline this request.",
        ),
        (
            json!({"outcome": "declined"}),
            StatusCode::BAD_REQUEST,
            "Say why it is declined: the person who asked will read it.",
        ),
        (
            json!({"outcome": "maybe"}),
            StatusCode::BAD_REQUEST,
            "Choose how it ends.",
        ),
    ] {
        let reply = f.act(account, &fee, "decision", body.clone()).await;
        assert_eq!((reply.status, said(&reply)), (status, sentence), "{body}");
    }
    let declined = f
        .act(
            account,
            &fee,
            "decision",
            json!({"outcome": "declined", "note": "Concessions are decided in April."}),
        )
        .await;
    assert_eq!(declined.status, StatusCode::OK, "{:?}", declined.body);
    let r = &declined.body["request"];
    assert_eq!(
        (r["status"].as_str(), r["decidedByName"].as_str()),
        (Some("declined"), Some("Person accountant"))
    );
    let kinds: Vec<&str> = r["updates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["raised", "status"]);
    assert_eq!(
        r["updates"][1]["body"],
        "Declined: Concessions are decided in April."
    );
    let again = f
        .act(account, &fee, "decision", json!({"outcome": "approved"}))
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "This request is already closed.")
    );
    let line: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'request.closed'",
    )
    .bind(&f.student)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(line, "declined request: Instalments for term 2");
    let reopened = f.act(account, &fee, "reopen", json!({})).await;
    assert_eq!(
        (
            reopened.body["request"]["status"].as_str(),
            reopened.body["request"]["decisionNote"].as_str()
        ),
        (Some("in-progress"), Some(""))
    );
    let open = f.act(account, &fee, "reopen", json!({})).await;
    assert_eq!(
        (open.status, said(&open)),
        (
            StatusCode::CONFLICT,
            "Only a decided or resolved request can be opened again."
        )
    );
    // A request that resolves rather than decides.
    let letter = f
        .raise(
            &f.desk.cookie,
            json!({"type": "other", "subject": "Projector key"}),
        )
        .await
        .body["request"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let wrong = f
        .act(
            &f.desk.cookie,
            &letter,
            "decision",
            json!({"outcome": "approved"}),
        )
        .await;
    assert_eq!(said(&wrong), "Mark this request resolved.");
    let done = f
        .act(
            &f.desk.cookie,
            &letter,
            "decision",
            json!({"outcome": "resolved"}),
        )
        .await;
    assert_eq!(done.body["request"]["status"], "resolved");
}

async fn two_decisions_at_once(f: &Fx) {
    let w = &f.world;
    let fee = f.fee().await;
    sqlx::raw_sql(
        "create function pause_request() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$;
         create trigger pause_request before update on service_request for each row when (new.status = 'approved') execute function pause_request();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let replies = support::join_all(2, |_| async {
        f.act(
            &f.accountant.cookie,
            &fee,
            "decision",
            json!({"outcome": "approved"}),
        )
        .await
    })
    .await;
    let mut statuses: Vec<u16> = replies.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 409],
        "{:?}",
        replies.iter().map(|r| &r.body).collect::<Vec<_>>()
    );
    assert_eq!(
        w.count(&format!("select count(*) from service_request_update where request_id = '{fee}' and kind = 'status'")).await,
        1
    );
}

async fn handing_over(f: &Fx) {
    let letter = f
        .raise(
            &f.teacher.cookie,
            json!({"type": "other", "subject": "Projector key"}),
        )
        .await
        .body["request"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = format!("/v1/requests/{letter}/assignee");
    let w = &f.world;
    let bad = w
        .patch(&path, &f.desk.cookie, &json!({"memberId": f.staff.member}))
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (
            StatusCode::BAD_REQUEST,
            "Person staff does not handle requests."
        )
    );
    let nobody = w
        .patch(&path, &f.desk.cookie, &json!({"memberId": "someone-else"}))
        .await;
    assert_eq!(
        (nobody.status, said(&nobody)),
        (StatusCode::NOT_FOUND, "That person is not on your team.")
    );
    let missing = w.patch(&path, &f.desk.cookie, &json!({})).await;
    assert_eq!(
        said(&missing),
        "memberId must be shorter than or equal to 64 characters"
    );
    let handed = w
        .patch(
            &path,
            &f.desk.cookie,
            &json!({"memberId": f.accountant.member}),
        )
        .await;
    assert_eq!(handed.status, StatusCode::OK, "{:?}", handed.body);
    let r = &handed.body["request"];
    assert_eq!(
        (r["status"].as_str(), r["assignee"]["id"].as_str()),
        (Some("in-progress"), Some(f.accountant.member.as_str()))
    );
    assert_eq!(
        r["updates"].as_array().unwrap().last().unwrap()["body"],
        "Handed to Person accountant"
    );
    assert!(
        ids(&w
            .get("/v1/requests?queue=needs-me", &f.accountant.cookie)
            .await)
        .contains(&letter)
    );
    let done = f
        .act(
            &f.accountant.cookie,
            &letter,
            "decision",
            json!({"outcome": "resolved"}),
        )
        .await;
    assert_eq!(done.body["request"]["status"], "resolved");
    let back = f
        .raise(
            &f.teacher.cookie,
            json!({"type": "other", "subject": "Again"}),
        )
        .await
        .body["request"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.patch(
        &format!("/v1/requests/{back}/assignee"),
        &f.desk.cookie,
        &json!({"memberId": f.accountant.member}),
    )
    .await;
    let queue = w
        .patch(
            &format!("/v1/requests/{back}/assignee"),
            &f.desk.cookie,
            &json!({"memberId": null}),
        )
        .await;
    assert_eq!(queue.body["request"]["assignee"], Value::Null);
    assert_eq!(
        queue.body["request"]["updates"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["body"],
        "Back in the queue"
    );
    let handlers = w.get("/v1/requests/handlers", &f.desk.cookie).await;
    assert!(handlers.body["handlers"].as_array().unwrap().len() >= 4);
}

async fn escalating_and_withdrawing(f: &Fx) {
    let w = &f.world;
    let fee = f.fee().await;
    let long = f
        .act(
            &f.desk.cookie,
            &fee,
            "escalate",
            json!({"reason": "x".repeat(501)}),
        )
        .await;
    assert_eq!(said(&long), "Keep the reason under 500 characters.");
    let outsider = f.act(&f.teacher.cookie, &fee, "escalate", json!({})).await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);
    let escalated = f
        .act(
            &f.desk.cookie,
            &fee,
            "escalate",
            json!({"reason": "Waiting two weeks"}),
        )
        .await;
    assert_eq!(escalated.body["request"]["escalated"], true);
    assert_eq!(
        escalated.body["request"]["updates"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["body"],
        "Waiting two weeks"
    );
    let twice = f.act(&f.desk.cookie, &fee, "escalate", json!({})).await;
    assert_eq!(
        (twice.status, said(&twice)),
        (
            StatusCode::CONFLICT,
            "This request has already been escalated."
        )
    );
    assert_eq!(
        w.get("/v1/requests/counts", &f.owner).await.body["escalated"],
        1
    );
    let not_raiser = f
        .act(&f.accountant.cookie, &fee, "withdraw", json!({}))
        .await;
    assert_eq!(
        (not_raiser.status, said(&not_raiser)),
        (
            StatusCode::FORBIDDEN,
            "Only the person who raised it can withdraw it while it is open."
        )
    );
    assert_eq!(
        f.act(&f.desk.cookie, &fee, "withdraw", json!({}))
            .await
            .body["request"]["status"],
        "withdrawn"
    );
    let closed = f.act(&f.desk.cookie, &fee, "withdraw", json!({})).await;
    assert_eq!(closed.status, StatusCode::FORBIDDEN);
    // Comments: anyone who can read may write, a note between staff is marked.
    let comment = f
        .act(
            &f.accountant.cookie,
            &fee,
            "comments",
            json!({"body": "  Checked  ", "internal": true}),
        )
        .await;
    assert_eq!(comment.status, StatusCode::CREATED, "{:?}", comment.body);
    let last = comment.body["request"]["updates"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(
        (
            last["body"].as_str(),
            last["internal"].as_bool(),
            last["kind"].as_str()
        ),
        (Some("Checked"), Some(true), Some("comment"))
    );
    let empty = f
        .act(
            &f.accountant.cookie,
            &fee,
            "comments",
            json!({"body": "   "}),
        )
        .await;
    assert_eq!(said(&empty), "Write the comment first.");
    let blank = f
        .act(
            &f.accountant.cookie,
            &fee,
            "comments",
            json!({"body": "x".repeat(2001)}),
        )
        .await;
    assert_eq!(said(&blank), "Keep the comment under 2,000 characters.");
}

async fn leave_on_the_register(f: &Fx) {
    let w = &f.world;
    sqlx::query("update workspace set working_week = '[\"mon\",\"tue\",\"wed\",\"thu\",\"fri\"]'::jsonb where id = $1").bind(A).execute(&w.owner).await.unwrap();
    let year = uuid(5, 1);
    sqlx::query("insert into academic_year (id, workspace_id, name, start_date, end_date, status) values ($1, $2, '2026-27', '2026-06-01', '2027-03-31', 'current')")
        .bind(&year).bind(A).execute(&w.owner).await.unwrap();
    sqlx::query("insert into academic_calendar_event (id, academic_year_id, title, event_type, start_date, end_date) values ($1, $2, 'Holiday', 'holiday', '2026-11-18', '2026-11-18')")
        .bind(uuid(6, 1)).bind(&year).execute(&w.owner).await.unwrap();
    sqlx::query("insert into attendance_record (id, workspace_id, student_id, date, status, marked_by_name) values ($1, $2, $3, '2026-11-17', 'present', 'Ms Iyer')")
        .bind(uuid(7, 1)).bind(A).bind(&f.student).execute(&w.owner).await.unwrap();
    let leave = f
        .raise(&f.desk.cookie, json!({"type": "leave", "subject": "Family wedding", "studentId": f.student, "fromDate": "2026-11-16", "toDate": "2026-11-22"}))
        .await;
    assert_eq!(leave.status, StatusCode::CREATED, "{:?}", leave.body);
    let id = leave.body["request"]["id"].as_str().unwrap().to_owned();
    // A failure while the marks are written leaves the request open and the register as it was.
    sqlx::raw_sql(
        "create function no_marks() returns trigger language plpgsql as $$ begin raise exception 'stop'; end $$;
         create trigger no_marks before insert on attendance_record for each row when (new.status = 'leave') execute function no_marks();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let failed = f
        .act(
            &f.teacher.cookie,
            &id,
            "decision",
            json!({"outcome": "approved"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        w.get(&format!("/v1/requests/{id}"), &f.teacher.cookie)
            .await
            .body["request"]["status"],
        "open"
    );
    assert_eq!(w.count(&format!("select count(*) from service_request_update where request_id = '{id}' and kind = 'status'")).await, 0);
    sqlx::raw_sql("drop trigger no_marks on attendance_record")
        .execute(&w.owner)
        .await
        .unwrap();
    let approved = f
        .act(
            &f.teacher.cookie,
            &id,
            "decision",
            json!({"outcome": "approved"}),
        )
        .await;
    assert_eq!(approved.status, StatusCode::OK, "{:?}", approved.body);
    let marks = || async {
        sqlx::query_as::<_, (String, String)>(
            "select date::text, status from attendance_record where student_id = $1 order by date",
        )
        .bind(&f.student)
        .fetch_all(&w.owner)
        .await
        .unwrap()
    };
    let leave_day = |d: &str| (d.to_owned(), "leave".to_owned());
    assert_eq!(
        marks().await,
        [
            leave_day("2026-11-16"),
            ("2026-11-17".into(), "present".into()),
            leave_day("2026-11-19"),
            leave_day("2026-11-20")
        ]
    );
    let note: String =
        sqlx::query_scalar("select note from attendance_record where date = '2026-11-16'")
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_eq!(note, "Leave REQ-0001");
    f.act(&f.teacher.cookie, &id, "reopen", json!({})).await;
    assert_eq!(
        marks().await,
        [("2026-11-17".to_owned(), "present".to_owned())]
    );
    // Approved again, then removed: the marks go with the request.
    f.act(
        &f.teacher.cookie,
        &id,
        "decision",
        json!({"outcome": "approved"}),
    )
    .await;
    assert_eq!(marks().await.len(), 4);
    assert_eq!(
        w.delete(&format!("/v1/requests/{id}"), &f.admin)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(marks().await.len(), 1);
    assert_eq!(
        w.count("select count(*) from service_request_update").await,
        0
    );
}

async fn the_portal(f: &Fx) {
    let w = &f.world;
    let foreign = w
        .post(
            "/v1/portal/requests",
            &f.mother,
            &json!({"type": "certificate", "subject": "Bonafide", "studentId": f.stranger}),
        )
        .await;
    assert_eq!(
        (foreign.status, said(&foreign)),
        (StatusCode::BAD_REQUEST, "Choose one of your children.")
    );
    let asked = w
        .post(
            "/v1/portal/requests",
            &f.mother,
            &json!({"type": "leave", "subject": "Fever", "studentId": f.sibling, "fromDate": "2026-11-23", "toDate": "2026-11-24", "priority": "urgent", "channel": "email"}),
        )
        .await;
    assert_eq!(asked.status, StatusCode::CREATED, "{:?}", asked.body);
    let r = &asked.body["request"];
    assert_eq!(
        (r["student"]["name"].as_str(), r["canWithdraw"].as_bool()),
        (Some("Ravi Rao"), Some(true))
    );
    let id = r["id"].as_str().unwrap().to_owned();
    let staff_view = w
        .get(&format!("/v1/requests/{id}"), &f.teacher.cookie)
        .await;
    let s = &staff_view.body["request"];
    assert_eq!(
        (
            s["channel"].as_str(),
            s["priority"].as_str(),
            s["raisedBy"]["kind"].as_str()
        ),
        (Some("portal"), Some("normal"), Some("guardian"))
    );
    f.act(
        &f.teacher.cookie,
        &id,
        "comments",
        json!({"body": "Checked with the class teacher", "internal": true}),
    )
    .await;
    f.act(
        &f.teacher.cookie,
        &id,
        "comments",
        json!({"body": "Get well soon", "internal": false}),
    )
    .await;
    let reply = w
        .post(
            &format!("/v1/portal/requests/{id}/comments"),
            &f.mother,
            &json!({"body": " Thank you "}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    let mine = w.get("/v1/portal/requests", &f.mother).await;
    let updates: Vec<(String, String)> = mine.body["requests"][0]["updates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| {
            (
                u["authorName"].as_str().unwrap().to_owned(),
                u["body"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        updates,
        [
            ("You".into(), String::new()),
            ("{Institution}".into(), "Get well soon".into()),
            ("You".into(), "Thank you".into())
        ]
    );
    // A request about one of the family's children, with the father who shares only Ravi.
    assert_eq!(
        w.get("/v1/portal/requests", &f.father).await.body["requests"],
        json!([])
    );
    let not_his = w
        .post(
            &format!("/v1/portal/requests/{id}/withdraw"),
            &f.father,
            &json!({}),
        )
        .await;
    assert_eq!(not_his.status, StatusCode::NOT_FOUND);
    let single = w
        .post(
            "/v1/portal/requests",
            &f.father,
            &json!({"type": "other", "subject": "General question"}),
        )
        .await;
    assert_eq!(
        single.body["request"]["student"]["name"], "Ravi Rao",
        "the only child is named when the type needs none"
    );
    assert_eq!(
        w.post(
            &format!("/v1/portal/requests/{id}/comments"),
            &f.mother,
            &json!({"body": "  "})
        )
        .await
        .status,
        StatusCode::BAD_REQUEST
    );
    let reply_long = w
        .post(
            &format!("/v1/portal/requests/{id}/comments"),
            &f.mother,
            &json!({"body": "x".repeat(2001)}),
        )
        .await;
    assert_eq!(said(&reply_long), "Keep the reply under 2,000 characters.");
    let withdrawn = w
        .post(
            &format!("/v1/portal/requests/{id}/withdraw"),
            &f.mother,
            &json!({}),
        )
        .await;
    assert_eq!(withdrawn.body["request"]["status"], "withdrawn");
    let after = w
        .post(
            &format!("/v1/portal/requests/{id}/comments"),
            &f.mother,
            &json!({"body": "Again"}),
        )
        .await;
    assert_eq!(
        (after.status, said(&after)),
        (StatusCode::FORBIDDEN, "This request is already closed.")
    );
    let again = w
        .post(
            &format!("/v1/portal/requests/{id}/withdraw"),
            &f.mother,
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::FORBIDDEN);
}

async fn another_institution(f: &Fx) {
    let w = &f.world;
    let fee = f.fee().await;
    for world in [w, &w.without_rls()] {
        let b = &f.owner_b;
        for (method, path, body) in [
            ("GET", format!("/v1/requests/{fee}"), None),
            (
                "PATCH",
                format!("/v1/requests/{fee}/assignee"),
                Some(json!({"memberId": null})),
            ),
            (
                "POST",
                format!("/v1/requests/{fee}/decision"),
                Some(json!({"outcome": "approved"})),
            ),
            (
                "POST",
                format!("/v1/requests/{fee}/reopen"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/requests/{fee}/escalate"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/requests/{fee}/withdraw"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/requests/{fee}/comments"),
                Some(json!({"body": "x"})),
            ),
            ("DELETE", format!("/v1/requests/{fee}"), None),
        ] {
            let reply = world
                .call(
                    method,
                    &path,
                    Some(b),
                    &[("content-type", "application/json")],
                    body.as_ref(),
                )
                .await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{method} {path}: {:?}",
                reply.body
            );
        }
        assert_eq!(
            world.get("/v1/requests?queue=all", b).await.body["total"],
            0
        );
        assert_eq!(world.get("/v1/requests/counts", b).await.body["needsMe"], 0);
    }
    assert_eq!(
        w.count("select count(*) from service_request").await,
        1,
        "nothing of A's was touched"
    );
    // A parent's other-tenant student cannot be named either.
    let (_, outsider) = w.staff_member(B, "outsider", "guardian").await;
    sqlx::query("update \"user\" set email_verified = true where id = 'u-outsider'")
        .execute(&w.owner)
        .await
        .unwrap();
    let reply = w
        .post(
            "/v1/portal/requests",
            &outsider,
            &json!({"type": "fee", "subject": "x", "studentId": f.student}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn requests_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:ident) => {{
            let f = fixture(&server).await;
            $name(&f).await;
        }};
    }
    case!(numbers_and_due_days);
    case!(routing);
    case!(the_access_matrix);
    case!(complaints);
    case!(deciding);
    case!(two_decisions_at_once);
    case!(handing_over);
    case!(escalating_and_withdrawing);
    case!(leave_on_the_register);
    case!(the_portal);
    case!(another_institution);
}
