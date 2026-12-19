//! The staff register end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. The offboarding cases repeat `staff-offboarding.e2e-spec.ts`; the rest cover
//! the register, invitations, the import and the all-or-nothing writes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World, join_all};
use tower::ServiceExt;

const WS: &str = "w-staffaaa";
const OTHER: &str = "w-staffbbb";

async fn send(w: &World, method: &str, path: &str, cookie: &str, body: Option<&Value>) -> Reply {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("cookie", cookie);
    if body.is_some() {
        request = request.header("content-type", "application/json");
    }
    let payload = body.map_or_else(Body::empty, |b| Body::from(serde_json::to_vec(b).unwrap()));
    let response = w
        .router
        .clone()
        .oneshot(request.body(payload).unwrap())
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

struct Fx {
    w: World,
    owner: String,
    owner_user: String,
    admin: String,
    admin_user: String,
    teacher: String,
    guardian: String,
    stranger: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let w = World::new(server).await;
    for sql in [
        include_str!("../../../../crates/persistence/rls/parts/finance/payroll.sql"),
        include_str!("../../../../crates/persistence/rls/parts/people/staff.sql"),
    ] {
        sqlx::raw_sql(sql).execute(&w.owner).await.unwrap();
    }
    let (owner_user, owner) = w.person("owner").await;
    w.workspace(WS, &owner_user).await;
    w.member(WS, &owner_user, "owner").await;
    let (other_user, stranger) = w.person("stranger").await;
    w.workspace(OTHER, &other_user).await;
    w.member(OTHER, &other_user, "owner").await;
    let (admin_user, admin) = w.person("admin").await;
    w.member(WS, &admin_user, "admin").await;
    let (_, teacher) = w.staff_member(WS, "teacher", "teacher").await;
    let (_, guardian) = w.staff_member(WS, "guardian", "guardian").await;
    Fx {
        w,
        owner,
        owner_user,
        admin,
        admin_user,
        teacher,
        guardian,
        stranger,
    }
}

impl Fx {
    async fn get(&self, who: &str, path: &str) -> Reply {
        send(&self.w, "GET", path, who, None).await
    }

    async fn post(&self, who: &str, path: &str, body: &Value) -> Reply {
        send(&self.w, "POST", path, who, Some(body)).await
    }

    async fn patch(&self, who: &str, path: &str, body: &Value) -> Reply {
        send(&self.w, "PATCH", path, who, Some(body)).await
    }

    async fn add(&self, body: &Value) -> String {
        let made = self.post(&self.owner, "/v1/staff", body).await;
        assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
        made.body["staff"]["id"].as_str().unwrap().to_owned()
    }

    /// A colleague who signs in as `role`, with a staff record on the same address.
    async fn colleague(&self, label: &str, role: &str) -> (String, String, String) {
        let (member, cookie) = self.w.staff_member(WS, label, role).await;
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query("insert into staff_member (id, workspace_id, first_name, email) values ($1, $2, $3, $4)")
            .bind(&id)
            .bind(WS)
            .bind(format!("Person {label}"))
            .bind(format!("u-{label}@example.test"))
            .execute(&self.w.owner)
            .await
            .unwrap();
        (id, member, cookie)
    }

    async fn events(&self, kind: &str) -> i64 {
        self.w
            .count(&format!(
                "select count(*) from security_event where kind = '{kind}'"
            ))
            .await
    }

    async fn member_there(&self, member: &str) -> bool {
        self.w
            .count(&format!(
                "select count(*) from workspace_member where id = '{member}'"
            ))
            .await
            == 1
    }

    async fn status_of(&self, staff: &str) -> String {
        sqlx::query_scalar("select status from staff_member where id = $1")
            .bind(staff)
            .fetch_one(&self.w.owner)
            .await
            .unwrap()
    }
}

async fn who_may_do_what(f: &Fx) {
    assert_eq!(
        f.get(&f.teacher, "/v1/staff").await.status,
        StatusCode::OK,
        "a teacher may read the register"
    );
    assert_eq!(
        f.get(&f.guardian, "/v1/staff").await.status,
        StatusCode::FORBIDDEN
    );
    let id = f.add(&json!({"firstName": "Meera"})).await;
    for reply in [
        f.post(&f.teacher, "/v1/staff", &json!({"firstName": "X"}))
            .await,
        f.patch(
            &f.teacher,
            &format!("/v1/staff/{id}"),
            &json!({"designation": "x"}),
        )
        .await,
        f.post(&f.teacher, "/v1/staff/delete", &json!({"ids": [id]}))
            .await,
        f.post(
            &f.teacher,
            &format!("/v1/staff/{id}/invitation"),
            &json!({"role": "teacher"}),
        )
        .await,
        f.post(
            &f.teacher,
            "/v1/staff/import",
            &json!({"rows": [{"fullName": "A B"}]}),
        )
        .await,
        send(
            &f.w,
            "DELETE",
            &format!("/v1/staff/{id}/invitation"),
            &f.teacher,
            None,
        )
        .await,
    ] {
        assert_eq!(reply.status, StatusCode::FORBIDDEN);
    }
    assert_eq!(
        f.get(&f.owner, "/v1/staff/not-an-id").await.status,
        StatusCode::NOT_FOUND
    );
}

async fn the_register(f: &Fx) {
    f.add(&json!({"firstName": "Meera", "lastName": "Iyer", "category": "Teacher", "designation": "Physics teacher", "email": " Meera@School.Test ", "employeeId": "T-1", "phone": "98765 43210"})).await;
    f.add(&json!({"firstName": "Ravi", "category": "admin", "status": "left"}))
        .await;
    f.add(&json!({"firstName": "Asha", "category": "driver", "status": "on leave"}))
        .await;
    let all = f.get(&f.owner, "/v1/staff").await;
    assert_eq!(all.body["total"], 3);
    let names = |reply: &Reply| -> Vec<String> {
        reply.body["staff"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["firstName"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names(&all), ["Asha", "Meera", "Ravi"]);
    let meera = &all.body["staff"][1];
    assert_eq!(
        (
            meera["category"].as_str(),
            meera["email"].as_str(),
            meera["phone"].as_str()
        ),
        (
            Some("teaching"),
            Some("meera@school.test"),
            Some("9876543210")
        )
    );
    assert_eq!(meera["access"], json!({"state": "none"}));
    assert!(meera.get("workspaceId").is_none() && meera.get("createdAt").is_none());
    for (query, expected) in [
        ("q=physics", vec!["Meera"]),
        ("q=meera%20iyer", vec!["Meera"]),
        ("category=support", vec!["Asha"]),
        ("status=on-leave,left", vec!["Asha", "Ravi"]),
        (
            "category=teaching,support&status=bogus",
            vec!["Asha", "Meera"],
        ),
        ("sort=-name", vec!["Ravi", "Meera", "Asha"]),
        ("sort=status", vec!["Meera", "Asha", "Ravi"]),
        ("sort=email", vec!["Meera", "Asha", "Ravi"]),
        ("limit=2&offset=2", vec!["Ravi"]),
    ] {
        let reply = f.get(&f.owner, &format!("/v1/staff?{query}")).await;
        assert_eq!(names(&reply), expected, "{query}");
    }
    assert_eq!(
        f.get(&f.owner, "/v1/staff?limit=2&offset=2").await.body["total"],
        3
    );
    assert_eq!(
        f.get(&f.owner, &format!("/v1/staff?q={}", "x".repeat(81)))
            .await
            .body["detail"],
        "Search for at most 80 characters."
    );
    assert_eq!(
        f.get(&f.owner, "/v1/staff?limit=0").await.body["detail"],
        "limit must not be less than 1"
    );
    let one = f
        .get(
            &f.owner,
            &format!("/v1/staff/{}", meera["id"].as_str().unwrap()),
        )
        .await;
    assert_eq!(one.body["staff"]["designation"], "Physics teacher");
}

async fn adding(f: &Fx) {
    for (body, said) in [
        (json!({}), "Keep the name under 80 characters."),
        (json!({"firstName": "  "}), "Enter the staff member's name."),
        (
            json!({"firstName": "x".repeat(81)}),
            "Keep the name under 80 characters.",
        ),
        (
            json!({"firstName": "A", "category": "pilot"}),
            "Type of work must be teaching, administrative or support.",
        ),
        (
            json!({"firstName": "A", "status": "busy"}),
            "Status must be active, on leave or left.",
        ),
        (
            json!({"firstName": "A", "gender": "robot"}),
            "Gender must be male, female or other.",
        ),
        (
            json!({"firstName": "A", "dateOfBirth": "31/02/2014"}),
            "Enter a valid date.",
        ),
        (
            json!({"firstName": "A", "phone": "12"}),
            "Enter a valid phone number.",
        ),
        (
            json!({"firstName": "A", "email": "nope"}),
            "Enter a valid email address.",
        ),
        (
            json!({"firstName": "A", "invite": {"role": "teacher"}}),
            "Add an email address to send an invitation.",
        ),
        (
            json!({"firstName": "A", "email": "a@b.co", "invite": {"role": "wizard"}}),
            "Choose a role from the list.",
        ),
        (
            json!({"firstName": "A", "invite": 5}),
            "invite must be an object",
        ),
    ] {
        let refused = f.post(&f.owner, "/v1/staff", &body).await;
        assert_eq!(
            (refused.status, refused.body["detail"].as_str().unwrap()),
            (StatusCode::BAD_REQUEST, said)
        );
    }
    assert_eq!(
        f.w.count("select count(*) from staff_member").await,
        0,
        "nothing was kept from a refused body"
    );
    f.add(&json!({"firstName": "Meera", "employeeId": "T-1", "email": "meera@school.test"}))
        .await;
    let id_taken = f
        .post(
            &f.owner,
            "/v1/staff",
            &json!({"firstName": "B", "employeeId": "t-1"}),
        )
        .await;
    assert_eq!(
        (id_taken.status, id_taken.body["detail"].as_str().unwrap()),
        (StatusCode::CONFLICT, "Employee ID t-1 is already in use.")
    );
    let mail_taken = f
        .post(
            &f.owner,
            "/v1/staff",
            &json!({"firstName": "B", "email": "MEERA@school.test"}),
        )
        .await;
    assert_eq!(
        mail_taken.body["detail"],
        "The email address meera@school.test is already used by another staff member."
    );
    assert_eq!(
        f.w.count("select count(*) from record_activity where kind = 'staff.created'")
            .await,
        1
    );

    // With an invitation: the person, the invitation, the log entry and the mail's outbox row.
    let invited = f.post(&f.owner, "/v1/staff", &json!({"firstName": "Kiran", "email": "kiran@school.test", "invite": {"role": "teacher"}})).await;
    assert_eq!(invited.status, StatusCode::CREATED);
    assert_eq!(invited.body["invited"], true);
    assert_eq!(invited.body["staff"]["access"]["state"], "invited");
    assert_eq!(invited.body["staff"]["access"]["roleLabel"], "Teacher");
    assert_eq!(f.events("invitation.sent").await, 1);
    assert_eq!(
        f.w.count("select count(*) from workspace_invitation where email = 'kiran@school.test'")
            .await,
        1
    );
    assert_eq!(f.w.count("select count(*) from outbox_event where topic = 'invitation.issued' and payload->>'email' = 'kiran@school.test'").await, 1);
    // Someone who already signs in is kept, and the reply says why no invitation went out.
    let (_, _, _) = f.colleague("worker", "teacher").await;
    sqlx::query("update staff_member set email = '' where first_name = 'Person worker'")
        .execute(&f.w.owner)
        .await
        .unwrap();
    let member = f.post(&f.owner, "/v1/staff", &json!({"firstName": "Worker", "email": "u-worker@example.test", "invite": {"role": "teacher"}})).await;
    assert_eq!(
        (member.status, member.body["invited"].clone()),
        (StatusCode::CREATED, json!(false))
    );
    assert_eq!(
        member.body["inviteError"],
        "Worker can already sign in (Teacher)."
    );
    assert_eq!(member.body["staff"]["access"]["state"], "member");
}

async fn changing(f: &Fx) {
    let id = f.add(&json!({"firstName": "Meera", "lastName": "Iyer", "designation": "Teacher", "employeeId": "T-1"})).await;
    let other = f
        .add(&json!({"firstName": "Ravi", "employeeId": "T-2"}))
        .await;
    let changed = f.patch(&f.owner, &format!("/v1/staff/{id}"), &json!({"designation": " Head  of science ", "status": "on leave", "phone": "98765 43210"})).await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    assert_eq!(changed.body["staff"]["designation"], "Head of science");
    assert_eq!(changed.body["staff"]["status"], "on-leave");
    let said: String = sqlx::query_scalar(
        "select summary from record_activity where kind = 'staff.updated' and target_id = $1",
    )
    .bind(&id)
    .fetch_one(&f.w.owner)
    .await
    .unwrap();
    assert_eq!(said, "updated 3 details: designation, status and phone");
    f.patch(
        &f.owner,
        &format!("/v1/staff/{id}"),
        &json!({"phone": null}),
    )
    .await;
    let cleared: String = sqlx::query_scalar("select summary from record_activity where kind = 'staff.updated' and target_id = $1 order by created_at desc limit 1")
        .bind(&id)
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    assert_eq!(cleared, "cleared the phone (was 9876543210)");
    let before =
        f.w.count("select count(*) from record_activity where kind = 'staff.updated'")
            .await;
    assert_eq!(
        f.patch(&f.owner, &format!("/v1/staff/{id}"), &json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        f.patch(
            &f.owner,
            &format!("/v1/staff/{id}"),
            &json!({"designation": "Head of science"})
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(
        f.w.count("select count(*) from record_activity where kind = 'staff.updated'")
            .await,
        before,
        "nothing changed, nothing told"
    );
    for (body, said) in [
        (json!({"firstName": ""}), "Enter the staff member's name."),
        (json!({"firstName": null}), "The staff member needs a name."),
        (json!({"category": ""}), "Choose the type of work."),
        (
            json!({"category": "pilot"}),
            "Type of work must be teaching, administrative or support.",
        ),
        (json!({"status": null}), "Choose a status."),
        (json!({"email": "nope"}), "Enter a valid email address."),
    ] {
        assert_eq!(
            f.patch(&f.owner, &format!("/v1/staff/{id}"), &body)
                .await
                .body["detail"],
            said,
            "{body}"
        );
    }
    let clash = f
        .patch(
            &f.owner,
            &format!("/v1/staff/{other}"),
            &json!({"employeeId": "t-1"}),
        )
        .await;
    assert_eq!(
        (clash.status, clash.body["detail"].as_str().unwrap()),
        (StatusCode::CONFLICT, "Employee ID t-1 is already in use.")
    );
    assert_eq!(
        f.patch(
            &f.stranger,
            &format!("/v1/staff/{id}"),
            &json!({"designation": "x"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn a_staff_member_who_leaves(f: &Fx) {
    let (staff, member, cookie) = f.colleague("leaver", "teacher").await;
    assert_eq!(
        f.get(&cookie, "/v1/staff").await.status,
        StatusCode::OK,
        "the colleague could sign in to begin with"
    );
    let left = f
        .patch(
            &f.owner,
            &format!("/v1/staff/{staff}"),
            &json!({"status": "left"}),
        )
        .await;
    assert_eq!(left.status, StatusCode::OK, "{:?}", left.body);
    assert_eq!(left.body["staff"]["access"]["state"], "none");
    assert!(!f.member_there(&member).await);
    assert_eq!(f.events("member.removed").await, 1);
    let summary: String =
        sqlx::query_scalar("select summary from security_event where kind = 'member.removed'")
            .fetch_one(&f.w.owner)
            .await
            .unwrap();
    assert!(
        summary.ends_with("(Teacher) from the workspace when they left"),
        "{summary}"
    );
    assert_eq!(
        f.get(&cookie, "/v1/staff").await.status,
        StatusCode::NOT_FOUND,
        "an open session no longer reaches the records"
    );
    assert_eq!(f.w.count(&format!("select count(*) from record_activity where target_id = '{staff}' and kind = 'staff.access-ended'")).await, 1);

    // Saved again as left: nothing more happens.
    let again = f
        .patch(
            &f.owner,
            &format!("/v1/staff/{staff}"),
            &json!({"status": "left", "designation": "Former teacher"}),
        )
        .await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(f.events("member.removed").await, 1);

    // An invitation not yet accepted is withdrawn too.
    let invited = f.add(&json!({"firstName": "Kiran", "email": "kiran@school.test", "invite": {"role": "teacher"}})).await;
    f.patch(
        &f.owner,
        &format!("/v1/staff/{invited}"),
        &json!({"status": "left"}),
    )
    .await;
    assert_eq!(f.events("invitation.withdrawn").await, 1);
    assert_eq!(
        f.w.count("select count(*) from workspace_invitation").await,
        0
    );

    // Only on leave: the sign-in stays.
    let (staff2, member2, _) = f.colleague("rest", "teacher").await;
    assert_eq!(
        f.patch(
            &f.owner,
            &format!("/v1/staff/{staff2}"),
            &json!({"status": "on-leave"})
        )
        .await
        .status,
        StatusCode::OK
    );
    assert!(f.member_there(&member2).await);
}

async fn a_staff_record_that_is_deleted(f: &Fx) {
    let (staff, member, cookie) = f.colleague("deleted", "teacher").await;
    let gone = f
        .post(&f.owner, "/v1/staff/delete", &json!({"ids": [staff]}))
        .await;
    assert_eq!(
        (gone.status, gone.body["removed"].clone()),
        (StatusCode::OK, json!(1))
    );
    assert!(!f.member_there(&member).await);
    let summary: String =
        sqlx::query_scalar("select summary from security_event where kind = 'member.removed'")
            .fetch_one(&f.w.owner)
            .await
            .unwrap();
    assert!(
        summary.ends_with("when their staff record was deleted"),
        "{summary}"
    );
    assert_eq!(
        f.get(&cookie, "/v1/staff").await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from record_activity where target_id = '{staff}'"
        ))
        .await,
        0,
        "the timeline goes with the record"
    );
    for (body, said) in [
        (json!({}), "Choose at least one."),
        (json!({"ids": ["nope"]}), "One of those is not a valid id."),
    ] {
        assert_eq!(
            f.post(&f.owner, "/v1/staff/delete", &body).await.body["detail"],
            said
        );
    }
}

async fn an_offboarding_that_is_not_allowed(f: &Fx) {
    let founder = uuid::Uuid::new_v4().to_string();
    sqlx::query("insert into staff_member (id, workspace_id, first_name, email) values ($1, $2, 'Founder', $3)")
        .bind(&founder)
        .bind(WS)
        .bind(format!("{}@example.test", f.owner_user))
        .execute(&f.w.owner)
        .await
        .unwrap();
    let before = f.events("member.removed").await;
    let refused = f
        .patch(
            &f.admin,
            &format!("/v1/staff/{founder}"),
            &json!({"status": "left"}),
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert_eq!(
        refused.body["detail"],
        "This is the owner's address, and the owner's sign-in cannot be ended."
    );
    let removal = f
        .post(&f.admin, "/v1/staff/delete", &json!({"ids": [founder]}))
        .await;
    assert_eq!(removal.status, StatusCode::FORBIDDEN);
    assert_eq!(f.events("member.removed").await, before);
    assert_eq!(
        f.status_of(&founder).await,
        "active",
        "the refused change was saved anyway"
    );
    assert_eq!(
        f.w.count("select count(*) from staff_member where first_name = 'Founder'")
            .await,
        1
    );

    // Not one's own record.
    let own = uuid::Uuid::new_v4().to_string();
    sqlx::query("insert into staff_member (id, workspace_id, first_name, email) values ($1, $2, 'Admin', $3)")
        .bind(&own)
        .bind(WS)
        .bind(format!("{}@example.test", f.admin_user))
        .execute(&f.w.owner)
        .await
        .unwrap();
    let mine = f
        .patch(
            &f.admin,
            &format!("/v1/staff/{own}"),
            &json!({"status": "left"}),
        )
        .await;
    assert_eq!(
        (mine.status, mine.body["detail"].as_str().unwrap()),
        (StatusCode::FORBIDDEN, "You cannot end your own sign-in.")
    );
    assert_eq!(f.status_of(&own).await, "active");
}

async fn a_failure_undoes_the_whole_change(f: &Fx) {
    let (staff, member, _) = f.colleague("rollback", "teacher").await;
    sqlx::raw_sql(
        "create function refuse_log() returns trigger language plpgsql as $$ begin
           raise exception 'the log is full'; end $$;
         create trigger refuse_log before insert on security_event for each row execute function refuse_log();",
    )
    .execute(&f.w.owner)
    .await
    .unwrap();
    let failed = f
        .patch(
            &f.owner,
            &format!("/v1/staff/{staff}"),
            &json!({"status": "left", "designation": "Gone"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!failed.body.to_string().contains("the log is full"));
    assert_eq!(f.status_of(&staff).await, "active");
    assert!(
        f.member_there(&member).await,
        "the sign-in stays when the change cannot be logged"
    );
    assert_eq!(f.w.count(&format!("select count(*) from record_activity where target_id = '{staff}' and kind like 'staff.%'")).await, 0);
    let delete = f
        .post(&f.owner, "/v1/staff/delete", &json!({"ids": [staff]}))
        .await;
    assert_eq!(delete.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        f.w.count(&format!(
            "select count(*) from staff_member where id = '{staff}'"
        ))
        .await,
        1
    );
}

async fn invitations(f: &Fx) {
    let none = f.add(&json!({"firstName": "Nomail"})).await;
    let kiran = f
        .add(&json!({"firstName": "Kiran", "email": "kiran@school.test"}))
        .await;
    let path = |id: &str| format!("/v1/staff/{id}/invitation");
    for (id, body, said) in [
        (
            &kiran,
            json!({"role": "wizard"}),
            "Choose a role from the list.",
        ),
        (
            &kiran,
            json!({}),
            "role must be shorter than or equal to 40 characters",
        ),
        (
            &none,
            json!({"role": "teacher"}),
            "Add an email address first, so there is somewhere to send it.",
        ),
    ] {
        assert_eq!(
            f.post(&f.owner, &path(id), &body).await.body["detail"],
            said
        );
    }
    assert_eq!(
        f.post(
            &f.owner,
            &path("00000000-0000-4000-8000-000000000001"),
            &json!({"role": "teacher"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let sent = f
        .post(&f.owner, &path(&kiran), &json!({"role": "teacher"}))
        .await;
    assert_eq!(
        (sent.status, sent.body["staff"]["access"]["state"].as_str()),
        (StatusCode::OK, Some("invited"))
    );
    assert_eq!(f.events("invitation.sent").await, 1);
    let again = f
        .post(&f.owner, &path(&kiran), &json!({"role": "accountant"}))
        .await;
    assert_eq!(again.body["staff"]["access"]["roleLabel"], "Accountant");
    assert_eq!(
        (
            f.events("invitation.resent").await,
            f.w.count("select count(*) from workspace_invitation").await
        ),
        (1, 1)
    );
    assert_eq!(
        f.w.count("select count(*) from outbox_event where topic = 'invitation.issued'")
            .await,
        2
    );
    let (plain, sealed): (Option<String>, Option<String>) = sqlx::query_as(
        "select payload->>'token', payload->>'sealedToken' from outbox_event
          where topic = 'invitation.issued' order by created_at desc limit 1",
    )
    .fetch_one(&f.w.owner)
    .await
    .unwrap();
    assert_eq!(
        plain, None,
        "the mail's token never sits in the outbox in the clear"
    );
    let token = domain_operations::webhooks::secret_box::open(&sealed.unwrap(), support::SECRET)
        .expect("the sealed token opens with the server secret");
    let hash: String = sqlx::query_scalar("select token_hash from workspace_invitation")
        .fetch_one(&f.w.owner)
        .await
        .unwrap();
    let expected: String =
        sqlx::query_scalar("select encode(sha256(convert_to($1, 'UTF8')), 'hex')")
            .bind(&token)
            .fetch_one(&f.w.owner)
            .await
            .unwrap();
    assert_eq!(
        hash, expected,
        "only the digest of the link's token is stored"
    );
    let cancelled = send(&f.w, "DELETE", &path(&kiran), &f.owner, None).await;
    assert_eq!(
        (
            cancelled.status,
            cancelled.body["staff"]["access"]["state"].as_str()
        ),
        (StatusCode::OK, Some("none"))
    );
    assert_eq!(f.events("invitation.withdrawn").await, 1);
    let twice = send(&f.w, "DELETE", &path(&kiran), &f.owner, None).await;
    assert_eq!(
        (twice.status, twice.body["detail"].as_str().unwrap()),
        (
            StatusCode::NOT_FOUND,
            "There is no open invitation to cancel."
        )
    );
    // Someone who signs in already cannot be invited.
    let (staff, _, _) = f.colleague("member", "teacher").await;
    let member = f
        .post(&f.owner, &path(&staff), &json!({"role": "teacher"}))
        .await;
    assert_eq!(
        (member.status, member.body["detail"].as_str().unwrap()),
        (
            StatusCode::CONFLICT,
            "Person member can already sign in (Teacher)."
        )
    );
}

async fn importing(f: &Fx) {
    let rows = json!([
        {"line": 2, "fullName": "Meera Iyer", "employeeId": "T-1", "category": "Teacher", "email": "meera@school.test", "joinedOn": "01/06/2016"},
        {"line": 3, "firstName": "Ravi", "lastName": "Rao", "employeeId": "T-2", "status": "on leave"},
        {"line": 4, "fullName": "Bad Row", "category": "pilot"},
        {"line": 5, "fullName": "Dup Id", "employeeId": "t-1"},
    ]);
    let checked = f
        .post(
            &f.owner,
            "/v1/staff/import",
            &json!({"rows": rows, "dryRun": true}),
        )
        .await;
    assert_eq!(checked.status, StatusCode::OK, "{:?}", checked.body);
    let report = &checked.body;
    assert_eq!(
        (
            report["total"].as_i64(),
            report["valid"].as_i64(),
            report["toAdd"].as_i64(),
            report["created"].as_i64()
        ),
        (Some(4), Some(2), Some(2), Some(0))
    );
    assert_eq!(
        report["errors"][0],
        json!({"line": 4, "message": "Type of work \"pilot\" is not teaching, administrative or support."})
    );
    assert_eq!(
        report["errors"][1],
        json!({"line": 5, "message": "Employee ID t-1 appears twice in the file."})
    );
    assert!(report["importedBefore"].is_null() && report.get("importedBefore").is_some());
    assert_eq!(
        f.w.count("select count(*) from staff_member").await,
        0,
        "a check writes nothing"
    );

    let done = f
        .post(&f.owner, "/v1/staff/import", &json!({"rows": rows}))
        .await;
    assert_eq!(
        (
            done.status,
            done.body["created"].as_i64(),
            done.body["moreErrors"].as_i64()
        ),
        (StatusCode::OK, Some(2), Some(0))
    );
    assert!(done.body.get("importedBefore").is_none());
    assert_eq!(f.w.count("select count(*) from staff_member").await, 2);
    assert_eq!(
        f.w.count("select count(*) from record_activity where kind = 'staff.created'")
            .await,
        2
    );
    assert_eq!(
        f.w.count("select count(*) from data_import where kind = 'staff' and created = 2")
            .await,
        1
    );
    let meera = f.get(&f.owner, "/v1/staff?q=meera").await;
    assert_eq!(meera.body["staff"][0]["joinedOn"], "2016-06-01");
    // The same people, loaded again, are there already: nothing is added and nothing is refused.
    let same = f
        .post(&f.owner, "/v1/staff/import", &json!({"rows": rows}))
        .await;
    assert_eq!(
        (
            same.status,
            same.body["created"].as_i64(),
            same.body["alreadyThere"].as_i64()
        ),
        (StatusCode::OK, Some(0), Some(2))
    );
    let told = f
        .post(
            &f.owner,
            "/v1/staff/import",
            &json!({"rows": rows, "dryRun": true}),
        )
        .await;
    assert_eq!(told.body["importedBefore"]["created"], 2);
    // Once they are gone the same file would add them again, which is refused unless the person
    // was told and says so.
    let ids: Vec<String> = sqlx::query_scalar("select id from staff_member")
        .fetch_all(&f.w.owner)
        .await
        .unwrap();
    f.post(&f.owner, "/v1/staff/delete", &json!({"ids": ids}))
        .await;
    let again = f
        .post(&f.owner, "/v1/staff/import", &json!({"rows": rows}))
        .await;
    assert_eq!(
        (again.status, again.code()),
        (StatusCode::CONFLICT, "import-repeated")
    );
    assert_eq!(f.w.count("select count(*) from staff_member").await, 0);
    let repeated = f
        .post(
            &f.owner,
            "/v1/staff/import",
            &json!({"rows": rows, "repeat": true}),
        )
        .await;
    assert_eq!(
        (repeated.status, repeated.body["created"].as_i64()),
        (StatusCode::OK, Some(2))
    );
    let taken = f
        .post(
            &f.owner,
            "/v1/staff/import",
            &json!({"rows": [{"fullName": "Other One", "employeeId": "T-1"}]}),
        )
        .await;
    assert_eq!(
        taken.body["errors"][0]["message"],
        "Employee ID T-1 is already used by someone else."
    );
    assert_eq!(
        f.post(&f.owner, "/v1/staff/import", &json!({"rows": []}))
            .await
            .body["detail"],
        "There are no rows to import."
    );
    let many: Vec<Value> = (0..2001)
        .map(|n| json!({"fullName": format!("P {n}")}))
        .collect();
    assert_eq!(
        f.post(&f.owner, "/v1/staff/import", &json!({"rows": many}))
            .await
            .body["detail"],
        "Import at most 2000 staff at a time."
    );

    // The same file sent twice at once lands once.
    let fresh =
        json!([{"fullName": "Twin One"}, {"fullName": "Twin Two"}, {"fullName": "Twin Three"}]);
    sqlx::raw_sql(
        "create function slow_import() returns trigger language plpgsql as $$ begin
           perform pg_sleep(0.4); return new; end $$;
         create trigger slow_import before insert on data_import for each row execute function slow_import();",
    )
    .execute(&f.w.owner)
    .await
    .unwrap();
    let twice = json!({"rows": fresh});
    let both = join_all(2, |_| f.post(&f.owner, "/v1/staff/import", &twice)).await;
    let mut statuses: Vec<u16> = both.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409]);
    assert_eq!(
        f.w.count("select count(*) from staff_member where first_name = 'Twin'")
            .await,
        3
    );
}

async fn tenants_stay_apart(f: &Fx) {
    let id = f
        .add(&json!({"firstName": "Meera", "email": "meera@school.test"}))
        .await;
    let theirs = f.stranger.clone();
    assert_eq!(
        f.get(&theirs, &format!("/v1/staff/{id}")).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(f.get(&theirs, "/v1/staff").await.body["total"], 0);
    let removal = f
        .post(&theirs, "/v1/staff/delete", &json!({"ids": [id]}))
        .await;
    assert_eq!(
        (removal.status, removal.body["removed"].clone()),
        (StatusCode::OK, json!(0))
    );
    assert_eq!(
        f.post(
            &theirs,
            &format!("/v1/staff/{id}/invitation"),
            &json!({"role": "teacher"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    // Without row-level security the application keeps them apart on its own.
    let free = f.w.without_rls();
    assert_eq!(
        send(&free, "GET", &format!("/v1/staff/{id}"), &theirs, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(
            &free,
            "POST",
            "/v1/staff/delete",
            &theirs,
            Some(&json!({"ids": [id]}))
        )
        .await
        .body["removed"],
        0
    );
    assert_eq!(
        send(
            &free,
            "PATCH",
            &format!("/v1/staff/{id}"),
            &theirs,
            Some(&json!({"designation": "x"}))
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.w.count("select count(*) from staff_member where first_name = 'Meera'")
            .await,
        1
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn staff_end_to_end() {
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
    case!(the_register);
    case!(adding);
    case!(changing);
    case!(a_staff_member_who_leaves);
    case!(a_staff_record_that_is_deleted);
    case!(an_offboarding_that_is_not_allowed);
    case!(a_failure_undoes_the_whole_change);
    case!(invitations);
    case!(importing);
    case!(tenants_stay_apart);
}
