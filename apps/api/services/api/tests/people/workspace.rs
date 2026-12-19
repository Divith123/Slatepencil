//! The workspace routes end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role, with the row-level security parts applied. Each case repeats something the
//! legacy `security-log`, `services`, `tenancy` and `access-matrix` e2e specs promise about who is in
//! an institution, who may change that, and how an invitation link is followed.

#![allow(
    clippy::needless_pass_by_value,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;
#[path = "../kits/workspace/mod.rs"]
mod workspace_kit;

use domain_institution::password::verify_password;
use domain_operations::{integrations::api_keys::hash_key, webhooks::secret_box::open};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, SECRET, join_all};
use uuid::Uuid;
use workspace_kit::{A, B, Kit, Person};

/// Roles that hold neither `settings.members` nor `settings.roles`.
const OTHER_ROLES: [&str; 6] = [
    "teacher",
    "accountant",
    "front-desk",
    "gate",
    "canteen",
    "staff",
];

struct Fx {
    kit: Kit,
    owner: Person,
    admin: Person,
    teacher: Person,
    parent: Person,
    owner_b: Person,
    teacher_b: Person,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let kit = Kit::new(server).await;
    let owner = kit.institution(A, "owner-a").await;
    let owner_b = kit.institution(B, "owner-b").await;
    let admin = kit.member(A, "admin", "admin").await;
    let teacher = kit.member(A, "teacher", "teacher").await;
    let parent = kit.member(A, "parent", "guardian").await;
    let teacher_b = kit.member(B, "teacher-b", "teacher").await;
    Fx {
        kit,
        owner,
        admin,
        teacher,
        parent,
        owner_b,
        teacher_b,
    }
}

fn detail(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

fn expect(reply: &Reply, status: u16, sentence: &str) {
    assert_eq!(
        (reply.status.as_u16(), detail(reply)),
        (status, sentence),
        "{}",
        reply.body
    );
}

fn names(list: &Value, key: &str) -> Vec<String> {
    list[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["email"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// A link that is long enough to be one.
fn token(n: u32) -> String {
    format!("synthetic-invitation-link-{n:04}-abcdefghijklmnopqrstuvwxyz")
}

/// An open invitation whose link is `token`, expiring `expires` from now (a SQL interval).
async fn invitation(
    kit: &Kit,
    workspace: &str,
    email: &str,
    role: &str,
    token: &str,
    expires: &str,
    invited_by: Option<&str>,
) -> String {
    let id = Uuid::new_v4().to_string();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into workspace_invitation (id, workspace_id, email, role, token_hash, invited_by, expires_at)
         values ($1, $2, $3, $4, $5, $6, (now() at time zone 'utc') + interval '{expires}')"
    )))
    .bind(&id)
    .bind(workspace)
    .bind(email)
    .bind(role)
    .bind(hash_key(token))
    .bind(invited_by)
    .execute(&kit.world.owner)
    .await
    .unwrap();
    id
}

/// Makes the database refuse every entry in the security log of `workspace` while `run` goes on.
async fn refusing_entries<T>(
    kit: &Kit,
    workspace: &str,
    run: impl std::future::Future<Output = T>,
) -> T {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "alter table security_event add constraint refuse_entries check (workspace_id <> '{workspace}') not valid"
    )))
    .execute(&kit.world.owner)
    .await
    .unwrap();
    let out = run.await;
    sqlx::query("alter table security_event drop constraint refuse_entries")
        .execute(&kit.world.owner)
        .await
        .unwrap();
    out
}

/// The link the outbox announced for an invitation to `email`, opened.
async fn announced_link(kit: &Kit, email: &str) -> String {
    let sealed: String = sqlx::query_scalar(
        "select payload->>'sealedToken' from outbox_event
          where topic = 'invitation.sent' and payload->>'email' = $1 order by created_at desc, id desc limit 1",
    )
    .bind(email)
    .fetch_one(&kit.world.owner)
    .await
    .unwrap();
    open(&sealed, SECRET).unwrap()
}

// ---------------------------------------------------------------------------------------------
// Who is calling and what the roles are

async fn the_caller_and_the_roles(f: &Fx) {
    let k = &f.kit;
    let reply = k.get("/v1/workspace/access", &f.teacher).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["memberId"], f.teacher.member.as_str());
    assert_eq!(
        (
            reply.body["role"].as_str(),
            reply.body["roleLabel"].as_str()
        ),
        (Some("teacher"), Some("Teacher"))
    );
    let permissions = reply.body["permissions"].as_array().unwrap();
    assert!(permissions.contains(&json!("attendance.edit")));
    assert!(!permissions.contains(&json!("settings.members")));

    let reply = k.get("/v1/workspace/access", &f.parent).await;
    assert_eq!(
        (
            reply.body["roleLabel"].as_str(),
            reply.body["permissions"].clone()
        ),
        (Some("Parent"), json!([]))
    );
    assert_eq!(
        k.anonymous("GET", "/v1/workspace/access", None)
            .await
            .status,
        401
    );
    // Someone who belongs to nothing has no workspace to describe.
    let nobody = k.newcomer("nobody").await;
    assert_eq!(k.get("/v1/workspace/access", &nobody).await.status, 404);

    // The roles, with who holds them, said in the institution's words.
    for who in [&f.owner, &f.admin] {
        let reply = k.get("/v1/workspace/roles", who).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        let roles = reply.body["roles"].as_array().unwrap();
        let ids: Vec<&str> = roles.iter().map(|r| r["id"].as_str().unwrap()).collect();
        assert_eq!(
            ids,
            [
                "owner",
                "admin",
                "teacher",
                "accountant",
                "front-desk",
                "gate",
                "canteen",
                "staff"
            ]
        );
        let teacher = &roles[2];
        assert_eq!(
            (
                teacher["memberCount"].as_i64(),
                teacher["assignable"].as_bool()
            ),
            (Some(1), Some(true))
        );
        assert_eq!(teacher["members"][0]["id"], f.teacher.member.as_str());
        assert!(!teacher["description"].as_str().unwrap().contains('{'));
        assert!(teacher["description"].as_str().unwrap().contains("exams"));
        // Parents are looked after from the student's record, not the roles.
        assert_eq!(
            roles
                .iter()
                .map(|r| r["memberCount"].as_i64().unwrap())
                .sum::<i64>(),
            3
        );
    }
    for role in OTHER_ROLES {
        let person = k.member(A, &format!("reader-{role}"), role).await;
        assert_eq!(
            k.get("/v1/workspace/roles", &person).await.status,
            403,
            "{role}"
        );
    }
    assert_eq!(k.get("/v1/workspace/roles", &f.parent).await.status, 403);

    // A role shows its first six holders by name and counts them all.
    for n in 0..8 {
        k.member(A, &format!("clerk-{n}"), "staff").await;
    }
    let reply = k.get("/v1/workspace/roles", &f.owner).await;
    let staff = &reply.body["roles"][7];
    assert_eq!(
        (staff["id"].as_str(), staff["memberCount"].as_i64()),
        (Some("staff"), Some(9))
    );
    assert_eq!(staff["members"].as_array().unwrap().len(), 6);
    // The other institution's people are not counted in this one's.
    let reply = k.get("/v1/workspace/roles", &f.owner_b).await;
    assert_eq!(reply.body["roles"][7]["memberCount"], 0);
}

// ---------------------------------------------------------------------------------------------
// The team

async fn the_team(f: &Fx) {
    let k = &f.kit;
    let reply = k.get("/v1/workspace/members", &f.teacher).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    // In the order they joined; the parent is not on the team.
    assert_eq!(
        names(&reply.body, "members"),
        [&f.owner, &f.admin, &f.teacher].map(|p| p.email.clone())
    );
    let me = &reply.body["members"][2];
    assert_eq!(
        (
            me["isCurrentUser"].as_bool(),
            me["roleLabel"].as_str(),
            me["role"].as_str()
        ),
        (Some(true), Some("Teacher"), Some("teacher"))
    );
    assert_eq!(reply.body["members"][0]["isCurrentUser"], false);
    assert!(me["joinedAt"].as_str().unwrap().ends_with('Z'));
    assert_eq!(me["name"], "Person teacher");
    // Parents may not read the team; nobody signed in may not either.
    assert_eq!(k.get("/v1/workspace/members", &f.parent).await.status, 403);
    assert_eq!(
        k.anonymous("GET", "/v1/workspace/members", None)
            .await
            .status,
        401
    );

    let reply = k
        .get(
            &format!("/v1/workspace/members/{}", f.admin.member),
            &f.teacher,
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["member"]["email"], f.admin.email.as_str());
    let missing = Uuid::new_v4();
    expect(
        &k.get(&format!("/v1/workspace/members/{missing}"), &f.teacher)
            .await,
        404,
        "That member was not found.",
    );
    expect(
        &k.get("/v1/workspace/members/not-an-id", &f.teacher).await,
        404,
        "That record was not found.",
    );
    // A parent's membership is not a team member's, and neither is another institution's.
    expect(
        &k.get(
            &format!("/v1/workspace/members/{}", f.parent.member),
            &f.teacher,
        )
        .await,
        404,
        "That member was not found.",
    );
    for world in [k, &k.without_rls()] {
        expect(
            &world
                .get(
                    &format!("/v1/workspace/members/{}", f.teacher_b.member),
                    &f.teacher,
                )
                .await,
            404,
            "That member was not found.",
        );
    }
}

async fn changing_a_role(f: &Fx) {
    let k = &f.kit;
    let accountant = k.member(A, "to-change", "accountant").await;
    let path = format!("/v1/workspace/members/{}", accountant.member);
    // Every role that does not manage people is refused, whatever the target.
    for role in OTHER_ROLES {
        let person = k.member(A, &format!("meddler-{role}"), role).await;
        let reply = k.patch(&path, &person, &json!({"role": "staff"})).await;
        assert_eq!(reply.status, 403, "{role}");
    }
    assert_eq!(
        k.patch(&path, &f.parent, &json!({"role": "staff"}))
            .await
            .status,
        403
    );
    assert_eq!(
        k.send("PATCH", &path, None, &[], Some(&json!({"role": "staff"})))
            .await
            .status,
        401
    );
    assert!(k.log(A).await.is_empty(), "refusals leave no entry");

    let reply = k.patch(&path, &f.owner, &json!({"role": "teacher"})).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        (
            reply.body["member"]["role"].as_str(),
            reply.body["member"]["roleLabel"].as_str()
        ),
        (Some("teacher"), Some("Teacher"))
    );
    let log = k.log(A).await;
    assert_eq!(log.len(), 1);
    assert_eq!(
        log[0],
        (
            "member.role-changed".to_owned(),
            "changed Person to-change's role from Accountant to Teacher".to_owned(),
            "Person owner-a".to_owned()
        )
    );
    let details = k
        .text("select details::text from security_event where kind = 'member.role-changed'")
        .await;
    let details: Value = serde_json::from_str(&details).unwrap();
    assert_eq!(
        details,
        json!({"memberId": accountant.member, "userId": accountant.user, "from": "accountant", "to": "teacher"})
    );
    let actor = k.text("select actor_id from security_event limit 1").await;
    assert_eq!(actor, f.owner.user);
    // An administrator may do it too.
    assert_eq!(
        k.patch(&path, &f.admin, &json!({"role": "front-desk"}))
            .await
            .status,
        200
    );

    // What is not allowed, in the legacy's words.
    let before = k.log(A).await.len();
    expect(
        &k.patch(&path, &f.owner, &json!({"role": "owner"})).await,
        400,
        "Choose a role from the list.",
    );
    expect(
        &k.patch(&path, &f.owner, &json!({"role": "wizard"})).await,
        400,
        "Choose a role from the list.",
    );
    expect(
        &k.patch(&path, &f.owner, &json!({"role": "guardian"})).await,
        400,
        "Choose a role from the list.",
    );
    expect(
        &k.patch(&path, &f.owner, &json!({"role": "x".repeat(41)}))
            .await,
        400,
        "role must be shorter than or equal to 40 characters",
    );
    expect(
        &k.patch(&path, &f.owner, &json!({})).await,
        400,
        "role must be shorter than or equal to 40 characters",
    );
    expect(
        &k.patch(
            "/v1/workspace/members/nope",
            &f.owner,
            &json!({"role": "staff"}),
        )
        .await,
        404,
        "That record was not found.",
    );
    expect(
        &k.patch(
            &format!("/v1/workspace/members/{}", Uuid::new_v4()),
            &f.owner,
            &json!({"role": "staff"}),
        )
        .await,
        404,
        "That member was not found.",
    );
    // The owner's role and your own are not yours to change.
    let owner_path = format!("/v1/workspace/members/{}", f.owner.member);
    expect(
        &k.patch(&owner_path, &f.admin, &json!({"role": "staff"}))
            .await,
        403,
        "The owner's role cannot be changed.",
    );
    expect(
        &k.patch(&owner_path, &f.owner, &json!({"role": "staff"}))
            .await,
        403,
        "The owner's role cannot be changed.",
    );
    let own = format!("/v1/workspace/members/{}", f.admin.member);
    expect(
        &k.patch(&own, &f.admin, &json!({"role": "teacher"})).await,
        403,
        "You cannot change your own role.",
    );
    assert_eq!(
        k.log(A).await.len(),
        before,
        "a refused change leaves no entry"
    );
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where id = '{}'",
            f.owner.member
        ))
        .await,
        "owner"
    );

    // The legacy lets whoever manages people give a parent's membership a team role; so does this.
    let reply = k
        .patch(
            &format!("/v1/workspace/members/{}", f.parent.member),
            &f.owner,
            &json!({"role": "staff"}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["member"]["role"], "staff");
}

async fn removing_a_member(f: &Fx) {
    let k = &f.kit;
    let leaver = k.member(A, "leaver", "teacher").await;
    let path = format!("/v1/workspace/members/{}", leaver.member);
    for who in [&f.teacher, &f.parent] {
        assert_eq!(k.delete(&path, who).await.status, 403);
    }
    assert_eq!(k.send("DELETE", &path, None, &[], None).await.status, 401);
    assert_eq!(
        k.count("select count(*) from workspace_member where user_id = 'u-leaver'")
            .await,
        1
    );

    let reply = k.delete(&path, &f.admin).await;
    assert_eq!(
        (reply.status, reply.body["status"].as_str()),
        (StatusCode::OK, Some("ok"))
    );
    assert_eq!(
        k.count("select count(*) from workspace_member where user_id = 'u-leaver'")
            .await,
        0
    );
    assert_eq!(
        k.log(A).await,
        [(
            "member.removed".to_owned(),
            "removed Person leaver (Teacher) from the workspace".to_owned(),
            "Person admin".to_owned()
        )]
    );
    let details = k.text("select details::text from security_event").await;
    assert_eq!(
        serde_json::from_str::<Value>(&details).unwrap(),
        json!({"memberId": leaver.member, "userId": leaver.user, "role": "teacher"})
    );
    // The person is out at once: they belong to nothing now.
    assert_eq!(k.get("/v1/workspace/access", &leaver).await.status, 404);
    expect(
        &k.delete(&path, &f.admin).await,
        404,
        "That member was not found.",
    );

    let owner_path = format!("/v1/workspace/members/{}", f.owner.member);
    expect(
        &k.delete(&owner_path, &f.admin).await,
        403,
        "The owner cannot be removed from the workspace.",
    );
    expect(
        &k.delete(&owner_path, &f.owner).await,
        403,
        "The owner cannot be removed from the workspace.",
    );
    let own = format!("/v1/workspace/members/{}", f.admin.member);
    expect(
        &k.delete(&own, &f.admin).await,
        403,
        "You cannot remove yourself from the workspace.",
    );
    expect(
        &k.delete("/v1/workspace/members/nope", &f.admin).await,
        404,
        "That record was not found.",
    );
    assert_eq!(k.log(A).await.len(), 1);
    assert_eq!(
        k.count("select count(*) from workspace_member where role = 'owner'")
            .await,
        2
    );
}

// ---------------------------------------------------------------------------------------------
// Invitations

async fn inviting(f: &Fx) {
    let k = &f.kit;
    for role in OTHER_ROLES {
        let person = k.member(A, &format!("inviter-{role}"), role).await;
        assert_eq!(
            k.post(
                "/v1/workspace/invitations",
                &person,
                &json!({"emails": ["a@x.io"]})
            )
            .await
            .status,
            403,
            "{role}"
        );
        assert_eq!(
            k.get("/v1/workspace/invitations", &person).await.status,
            403,
            "{role}"
        );
    }
    assert_eq!(
        k.post(
            "/v1/workspace/invitations",
            &f.parent,
            &json!({"emails": ["a@x.io"]})
        )
        .await
        .status,
        403
    );
    assert_eq!(
        k.anonymous(
            "POST",
            "/v1/workspace/invitations",
            Some(&json!({"emails": ["a@x.io"]}))
        )
        .await
        .status,
        401
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        0
    );

    // New addresses are mailed in the order given, an existing member is skipped, and a repeated
    // address is sent once.
    let fresh: Vec<String> = (0..9).map(|n| format!("new-{n}@example.test")).collect();
    let mut emails = vec![json!(f.teacher.email), json!(" NEW-0@Example.test ")];
    emails.extend(fresh.iter().map(|e| json!(e)));
    let reply = k
        .post(
            "/v1/workspace/invitations",
            &f.owner,
            &json!({"emails": emails, "role": "teacher"}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    assert_eq!(reply.body["sent"], json!(fresh));
    assert_eq!(
        reply.body["skipped"],
        json!([{"email": f.teacher.email, "reason": "Already a member."}])
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation where role = 'teacher'")
            .await,
        9
    );
    assert_eq!(
        k.count("select count(*) from outbox_event where topic = 'invitation.sent'")
            .await,
        9
    );
    let log = k.log(A).await;
    assert_eq!(log.len(), 9);
    // One entry each, whatever the order a single transaction stamps them in.
    let mut said: Vec<&str> = log.iter().map(|entry| entry.1.as_str()).collect();
    said.sort_unstable();
    let mut wanted: Vec<String> = fresh
        .iter()
        .map(|e| format!("invited {e} as Teacher"))
        .collect();
    wanted.sort_unstable();
    assert_eq!(said, wanted);
    assert!(log.iter().all(|entry| entry.0 == "invitation.sent"));

    // The announced link is the one whose SHA-256 is stored, and it is not stored itself.
    let link = announced_link(k, "new-3@example.test").await;
    assert!(link.len() >= 40);
    let stored = k
        .text("select token_hash from workspace_invitation where email = 'new-3@example.test'")
        .await;
    assert_eq!(stored, hash_key(&link));
    assert_eq!(
        k.count(&format!(
            "select count(*) from outbox_event where payload::text like '%{link}%'"
        ))
        .await,
        0
    );

    // The list: oldest first, with the flag for a link that has run out.
    sqlx::query("update workspace_invitation set expires_at = (now() at time zone 'utc') - interval '1 minute' where email = 'new-1@example.test'")
        .execute(&k.world.owner).await.unwrap();
    for who in [&f.owner, &f.admin] {
        let reply = k.get("/v1/workspace/invitations", who).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(names(&reply.body, "invitations"), fresh);
        assert_eq!(reply.body["invitations"][1]["expired"], true);
        assert_eq!(reply.body["invitations"][2]["expired"], false);
        assert_eq!(reply.body["invitations"][0]["role"], "teacher");
        assert!(
            reply.body["invitations"][0]["sentAt"]
                .as_str()
                .unwrap()
                .ends_with('Z')
        );
    }
    // Another institution sees none of them, and a parent's invitation is not listed.
    assert_eq!(
        k.get("/v1/workspace/invitations", &f.owner_b).await.body["invitations"],
        json!([])
    );
    invitation(
        k,
        A,
        "mother@example.test",
        "guardian",
        &token(1),
        "1 day",
        None,
    )
    .await;
    assert_eq!(
        k.get("/v1/workspace/invitations", &f.owner).await.body["invitations"]
            .as_array()
            .unwrap()
            .len(),
        9
    );

    // Sending the same list again refreshes the open invitations: the old link stops working.
    let reply = k
        .post(
            "/v1/workspace/invitations",
            &f.owner,
            &json!({"emails": fresh}),
        )
        .await;
    assert_eq!(reply.body["sent"], json!(fresh));
    assert_eq!(
        k.count("select count(*) from workspace_invitation where role = 'staff'")
            .await,
        9
    );
    assert_eq!(
        k.count("select count(*) from outbox_event where topic = 'invitation.sent'")
            .await,
        18
    );
    let newer = announced_link(k, "new-3@example.test").await;
    assert_ne!(newer, link);
    assert_eq!(
        k.anonymous("GET", &format!("/v1/invitations/{link}"), None)
            .await
            .body["status"],
        "invalid"
    );
    assert_eq!(
        k.anonymous("GET", &format!("/v1/invitations/{newer}"), None)
            .await
            .body["status"],
        "valid"
    );
    let log = k.log(A).await;
    let again: Vec<&(String, String, String)> =
        log.iter().filter(|e| e.0 == "invitation.resent").collect();
    assert_eq!(again.len(), 9);
    assert!(
        again
            .iter()
            .any(|e| e.1 == "sent the invitation again to new-8@example.test as Staff")
    );
}

async fn what_an_invitation_must_say(f: &Fx) {
    let k = &f.kit;
    let send =
        |body: Value| async move { k.post("/v1/workspace/invitations", &f.owner, &body).await };
    expect(
        &send(json!({"emails": ["nope"]})).await,
        400,
        "Invalid email: nope",
    );
    expect(
        &send(json!({"emails": ["nope", "also nope", "a@x.io"]})).await,
        400,
        "Invalid emails: nope, also nope",
    );
    expect(
        &send(json!({"emails": []})).await,
        400,
        "Enter at least one email address.",
    );
    expect(
        &send(json!({"emails": ["", "  "]})).await,
        400,
        "Enter at least one email address.",
    );
    expect(
        &send(json!({"emails": ["a@x.io"], "role": "wizard"})).await,
        400,
        "Choose a role from the list.",
    );
    expect(
        &send(json!({"emails": ["a@x.io"], "role": "owner"})).await,
        400,
        "Choose a role from the list.",
    );
    expect(
        &send(json!({"emails": ["a@x.io"], "role": "guardian"})).await,
        400,
        "Choose a role from the list.",
    );
    expect(
        &send(json!({"emails": ["a@x.io"], "role": null})).await,
        400,
        "Choose a role from the list.",
    );
    let many: Vec<String> = (0..21).map(|n| format!("p{n}@x.io")).collect();
    expect(
        &send(json!({"emails": many})).await,
        400,
        "emails must contain no more than 20 elements",
    );
    expect(
        &send(json!({})).await,
        400,
        "each value in emails must be shorter than or equal to 320 characters",
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        0
    );
    assert_eq!(k.log(A).await.len(), 0);
    // No role, or an empty one, is the default role.
    for (n, body) in [
        json!({"emails": ["a1@x.io"]}),
        json!({"emails": ["a2@x.io"], "role": ""}),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(send(body).await.status, 201, "{n}");
    }
    assert_eq!(
        k.count("select count(*) from workspace_invitation where role = 'staff'")
            .await,
        2
    );
    // Twenty is the most.
    let twenty: Vec<String> = (0..20).map(|n| format!("q{n}@x.io")).collect();
    assert_eq!(
        send(json!({"emails": twenty})).await.body["sent"]
            .as_array()
            .unwrap()
            .len(),
        20
    );
}

async fn sending_again_and_taking_back(f: &Fx) {
    let k = &f.kit;
    let first = token(10);
    let id = invitation(
        k,
        A,
        "later@example.test",
        "accountant",
        &first,
        "1 day",
        Some(&f.owner.user),
    )
    .await;
    let path = format!("/v1/workspace/invitations/{id}");
    assert_eq!(
        k.post(&format!("{path}/resend"), &f.teacher, &json!({}))
            .await
            .status,
        403
    );
    assert_eq!(k.delete(&path, &f.teacher).await.status, 403);

    let reply = k
        .post(&format!("{path}/resend"), &f.admin, &json!({}))
        .await;
    assert_eq!(
        (reply.status, reply.body["status"].as_str()),
        (StatusCode::OK, Some("ok"))
    );
    let link = announced_link(k, "later@example.test").await;
    assert_eq!(
        k.text("select token_hash from workspace_invitation").await,
        hash_key(&link)
    );
    assert_eq!(
        k.text("select role from workspace_invitation").await,
        "accountant"
    );
    assert_eq!(
        k.anonymous("GET", &format!("/v1/invitations/{first}"), None)
            .await
            .body["status"],
        "invalid"
    );
    assert_eq!(
        k.log(A).await,
        [(
            "invitation.resent".to_owned(),
            "sent the invitation again to later@example.test as Accountant".to_owned(),
            "Person admin".to_owned()
        )]
    );

    let reply = k.delete(&path, &f.owner).await;
    assert_eq!(
        (reply.status, reply.body["status"].as_str()),
        (StatusCode::OK, Some("ok"))
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        0
    );
    assert_eq!(
        k.log(A).await.last().unwrap().1,
        "withdrew the invitation to later@example.test (Accountant)"
    );
    expect(
        &k.delete(&path, &f.owner).await,
        404,
        "That invitation was not found.",
    );
    expect(
        &k.post(&format!("{path}/resend"), &f.owner, &json!({}))
            .await,
        404,
        "That invitation was not found.",
    );
    expect(
        &k.delete("/v1/workspace/invitations/nope", &f.owner).await,
        404,
        "That record was not found.",
    );
    // A parent's invitation, and another institution's, are not these routes' to touch.
    let parents = invitation(
        k,
        A,
        "dad@example.test",
        "guardian",
        &token(11),
        "1 day",
        None,
    )
    .await;
    let theirs = invitation(
        k,
        B,
        "other@example.test",
        "teacher",
        &token(12),
        "1 day",
        None,
    )
    .await;
    for world in [k, &k.without_rls()] {
        for id in [&parents, &theirs] {
            expect(
                &world
                    .delete(&format!("/v1/workspace/invitations/{id}"), &f.owner)
                    .await,
                404,
                "That invitation was not found.",
            );
            expect(
                &world
                    .post(
                        &format!("/v1/workspace/invitations/{id}/resend"),
                        &f.owner,
                        &json!({}),
                    )
                    .await,
                404,
                "That invitation was not found.",
            );
        }
    }
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        2
    );
    assert_eq!(
        k.count(&format!(
            "select count(*) from outbox_event where workspace_id = '{B}'"
        ))
        .await,
        0
    );
}

// ---------------------------------------------------------------------------------------------
// The public side: following a link

async fn looking_up_a_link(f: &Fx) {
    let k = &f.kit;
    let (a_link, b_link, old_link) = (token(20), token(21), token(22));
    invitation(
        k,
        A,
        "ann@example.test",
        "accountant",
        &a_link,
        "2 days",
        Some(&f.owner.user),
    )
    .await;
    invitation(k, B, "ben@example.test", "teacher", &b_link, "2 days", None).await;
    invitation(
        k,
        A,
        "old@example.test",
        "teacher",
        &old_link,
        "-1 minute",
        None,
    )
    .await;
    let look = |t: String| async move {
        k.anonymous("GET", &format!("/v1/invitations/{t}"), None)
            .await
    };

    let reply = look(a_link.clone()).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.body,
        json!({"status": "valid", "email": "ann@example.test", "workspaceName": format!("Synthetic {A}"),
               "roleLabel": "Accountant", "inviterName": "Person owner-a", "hasAccount": false})
    );
    // Each link shows its own institution and nothing of any other.
    let reply = look(b_link.clone()).await;
    assert_eq!(reply.body["workspaceName"], format!("Synthetic {B}"));
    assert_eq!(reply.body["inviterName"], Value::Null);
    assert!(!reply.body.to_string().contains(&f.owner.email));
    // An address that has an account says so, and a parent's link says "Parent".
    invitation(
        k,
        A,
        &f.teacher.email,
        "guardian",
        &token(23),
        "1 day",
        None,
    )
    .await;
    let reply = look(token(23)).await;
    assert_eq!(
        (
            reply.body["hasAccount"].as_bool(),
            reply.body["roleLabel"].as_str()
        ),
        (Some(true), Some("Parent"))
    );
    assert_eq!(look(old_link).await.body, json!({"status": "expired"}));
    // What is not a link is answered without a fuss, and a link needs no sign-in.
    for nothing in [
        "nope".to_owned(),
        "x".repeat(19),
        "x".repeat(201),
        token(99),
        "😀".repeat(101),
    ] {
        assert_eq!(look(nothing).await.body, json!({"status": "invalid"}));
    }
    // Row-level security shows a request only the invitation its token names.
    let seen: i64 = sqlx::query_scalar("select count(*) from workspace_invitation")
        .fetch_one(&k.world.app_pool)
        .await
        .unwrap();
    assert_eq!(seen, 0);
    // A wrong method is not a lookup.
    assert_eq!(
        k.anonymous("DELETE", &format!("/v1/invitations/{a_link}"), None)
            .await
            .status,
        405
    );
}

async fn joining_as_a_newcomer(f: &Fx) {
    let k = &f.kit;
    let link = token(30);
    invitation(
        k,
        A,
        "joan@example.test",
        "accountant",
        &link,
        "1 day",
        Some(&f.owner.user),
    )
    .await;
    let accept = |t: String, body: Value| async move {
        k.anonymous("POST", &format!("/v1/invitations/{t}/accept"), Some(&body))
            .await
    };
    expect(
        &accept(link.clone(), json!({})).await,
        400,
        "Enter your name.",
    );
    expect(
        &accept(link.clone(), json!({"name": " J "})).await,
        400,
        "Enter your name.",
    );
    expect(
        &accept(link.clone(), json!({"name": "x".repeat(81)})).await,
        400,
        "name must be shorter than or equal to 80 characters",
    );
    expect(
        &accept(link.clone(), json!({"name": "Joan Joiner"})).await,
        400,
        "Use a password between 10 and 128 characters.",
    );
    expect(
        &accept(
            link.clone(),
            json!({"name": "Joan Joiner", "password": "short"}),
        )
        .await,
        400,
        "Use a password between 10 and 128 characters.",
    );
    expect(
        &accept(
            link.clone(),
            json!({"name": "Joan Joiner", "password": "x".repeat(129)}),
        )
        .await,
        400,
        "password must be shorter than or equal to 128 characters",
    );
    expect(
        &accept("nope".to_owned(), json!({})).await,
        404,
        "This invitation is not valid.",
    );
    expect(
        &accept(
            token(98),
            json!({"name": "Joan Joiner", "password": "long enough 1"}),
        )
        .await,
        404,
        "This invitation is not valid.",
    );
    assert_eq!(
        k.count("select count(*) from \"user\" where email = 'joan@example.test'")
            .await,
        0
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        1
    );

    let password = "A-long-synthetic-password-1";
    let reply = accept(
        link.clone(),
        json!({"name": "  Joan Joiner  ", "password": password}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        reply.body,
        json!({"status": "joined", "accountCreated": true})
    );
    // The account is verified, named, and holds a password the sign-in library would accept.
    assert_eq!(
        k.text("select name from \"user\" where email = 'joan@example.test'")
            .await,
        "Joan Joiner"
    );
    assert_eq!(
        k.count(
            "select count(*) from \"user\" where email = 'joan@example.test' and email_verified"
        )
        .await,
        1
    );
    let hash = k.text("select a.password from account a join \"user\" u on u.id = a.user_id where u.email = 'joan@example.test' and a.provider_id = 'credential'").await;
    assert_eq!(verify_password(&hash, password), Some(true));
    assert_eq!(
        verify_password(&hash, "A-long-synthetic-password-2"),
        Some(false)
    );
    // They are a member in the role of the invitation, the link is used up, and the log says who.
    assert_eq!(
        k.text(&format!("select m.role from workspace_member m join \"user\" u on u.id = m.user_id where u.email = 'joan@example.test' and m.workspace_id = '{A}'")).await,
        "accountant"
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        0
    );
    assert_eq!(
        k.log(A).await,
        [(
            "member.joined".to_owned(),
            "joined as Accountant by invitation".to_owned(),
            "Joan Joiner".to_owned()
        )]
    );
    // The link works once.
    expect(
        &accept(link, json!({"name": "Joan Joiner", "password": password})).await,
        404,
        "This invitation is not valid.",
    );
    // A password with characters Unicode folds is hashed as the sign-in library hashes it.
    invitation(
        k,
        A,
        "ines@example.test",
        "staff",
        &token(31),
        "1 day",
        None,
    )
    .await;
    let reply = accept(
        token(31),
        json!({"name": "Ines", "password": "ﬁsh-and-ünïcode-pässword"}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let hash = k.text("select a.password from account a join \"user\" u on u.id = a.user_id where u.email = 'ines@example.test'").await;
    assert_eq!(
        verify_password(&hash, "fish-and-ünïcode-pässword"),
        Some(true)
    );
    // An invitation that has run out is gone.
    invitation(
        k,
        A,
        "late@example.test",
        "staff",
        &token(32),
        "-1 second",
        None,
    )
    .await;
    expect(
        &accept(
            token(32),
            json!({"name": "Late Larry", "password": password}),
        )
        .await,
        410,
        "This invitation has expired. Ask for a new one.",
    );
    assert_eq!(
        k.count("select count(*) from \"user\" where email = 'late@example.test'")
            .await,
        0
    );
}

async fn joining_with_an_account(f: &Fx) {
    let k = &f.kit;
    let colleague = k.newcomer("colleague").await;
    let stranger = k.newcomer("stranger").await;
    let link = token(40);
    invitation(
        k,
        A,
        &colleague.email,
        "accountant",
        &link,
        "1 day",
        Some(&f.owner.user),
    )
    .await;
    let accept = |cookie: Option<String>, t: String| async move {
        k.send(
            "POST",
            &format!("/v1/invitations/{t}/accept"),
            cookie.as_deref(),
            &[],
            Some(&json!({})),
        )
        .await
    };
    // The address has an account: only that account, signed in, joins.
    expect(
        &accept(None, link.clone()).await,
        401,
        "Sign in to accept this invitation.",
    );
    expect(
        &accept(Some("session_token=garbage".to_owned()), link.clone()).await,
        401,
        "Sign in to accept this invitation.",
    );
    expect(
        &accept(Some(stranger.cookie.clone()), link.clone()).await,
        403,
        &format!("Sign in as {} to accept this invitation.", colleague.email),
    );
    assert_eq!(
        k.count("select count(*) from workspace_member where role = 'accountant'")
            .await,
        0
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        1
    );

    let reply = accept(Some(colleague.cookie.clone()), link.clone()).await;
    assert_eq!(
        reply.body,
        json!({"status": "joined", "accountCreated": false}),
        "{}",
        reply.body
    );
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where user_id = '{}' and workspace_id = '{A}'",
            colleague.user
        ))
        .await,
        "accountant"
    );
    assert_eq!(
        k.log(A).await.last().unwrap().1,
        "joined as Accountant by invitation"
    );
    assert_eq!(k.log(A).await.last().unwrap().2, "Person colleague");
    // The institution they joined is the one they work in next, whatever else they belong to.
    assert_eq!(
        k.get("/v1/workspace/access", &colleague).await.body["role"],
        "accountant"
    );
    // The same person using the link again changes nothing and is still answered "joined".
    invitation(k, A, &colleague.email, "admin", &token(41), "1 day", None).await;
    let log_len = k.log(A).await.len();
    let reply = accept(Some(colleague.cookie.clone()), token(41)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where user_id = '{}' and workspace_id = '{A}'",
            colleague.user
        ))
        .await,
        "accountant",
        "an invitation must not change the role of someone already in"
    );
    assert_eq!(
        k.log(A).await.len(),
        log_len,
        "nobody joined, so nothing is logged"
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        0
    );
    // Joining a second institution keeps the first.
    invitation(k, B, &colleague.email, "teacher", &token(42), "1 day", None).await;
    assert_eq!(
        accept(Some(colleague.cookie.clone()), token(42))
            .await
            .status,
        200
    );
    let list = k.get("/v1/workspaces", &colleague).await;
    assert_eq!(list.body["workspaces"].as_array().unwrap().len(), 2);
    assert_eq!(list.body["workspaces"][1]["active"], true);
}

async fn a_link_taken_back_or_replaced_in_the_meantime(f: &Fx) {
    let k = &f.kit;
    let password = "A-long-synthetic-password-1";
    // Two people open the same link at once: one joins, the other is told it is not valid, and
    // only one account is made.
    let link = token(50);
    invitation(k, A, "twin@example.test", "staff", &link, "1 day", None).await;
    let results = join_all(2, |n| {
        let body = json!({"name": format!("Twin {n}"), "password": password});
        let path = format!("/v1/invitations/{link}/accept");
        async move { k.anonymous("POST", &path, Some(&body)).await }
    })
    .await;
    let mut statuses: Vec<u16> = results.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 404],
        "{:?}",
        results
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        k.count("select count(*) from \"user\" where email = 'twin@example.test'")
            .await,
        1
    );
    assert_eq!(k.count("select count(*) from workspace_member m join \"user\" u on u.id = m.user_id where u.email = 'twin@example.test'").await, 1);

    // The invitation is taken back while the new person's password is being hashed.
    let link = token(51);
    let id = invitation(k, A, "taken@example.test", "staff", &link, "1 day", None).await;
    let (joined, withdrawn) = {
        let path = format!("/v1/invitations/{link}/accept");
        let body = json!({"name": "Taken Back", "password": password});
        let revoke = format!("/v1/workspace/invitations/{id}");
        let mut out = join_all(2, |n| {
            let (path, body, revoke) = (path.clone(), body.clone(), revoke.clone());
            async move {
                if n == 0 {
                    ("accept", k.anonymous("POST", &path, Some(&body)).await)
                } else {
                    ("revoke", k.delete(&revoke, &f.owner).await)
                }
            }
        })
        .await;
        out.sort_by_key(|(name, _)| *name);
        let revoked = out.pop().unwrap().1;
        (out.pop().unwrap().1, revoked)
    };
    assert_eq!(withdrawn.status, 200);
    expect(&joined, 404, "This invitation is not valid.");
    assert_eq!(
        k.count("select count(*) from \"user\" where email = 'taken@example.test'")
            .await,
        0
    );

    // The invitation is sent again meanwhile: the link the person holds names nothing now.
    let link = token(52);
    let id = invitation(k, A, "resent@example.test", "staff", &link, "1 day", None).await;
    let results = join_all(2, |n| {
        let (path, body) = (
            format!("/v1/invitations/{link}/accept"),
            json!({"name": "Resent Rita", "password": password}),
        );
        let resend = format!("/v1/workspace/invitations/{id}/resend");
        async move {
            if n == 0 {
                k.anonymous("POST", &path, Some(&body)).await
            } else {
                k.post(&resend, &f.owner, &json!({})).await
            }
        }
    })
    .await;
    let mut statuses: Vec<u16> = results.iter().map(|r| r.status.as_u16()).collect();
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 404]);
    assert_eq!(
        k.count("select count(*) from \"user\" where email = 'resent@example.test'")
            .await,
        0
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation where email = 'resent@example.test'")
            .await,
        1
    );
}

async fn two_changes_to_one_member_at_once(f: &Fx) {
    let k = &f.kit;
    let target = k.member(A, "target", "teacher").await;
    // A slow write widens the window in which a second change could read the role the first is
    // about to replace.
    sqlx::raw_sql(
        "create function slow_member() returns trigger language plpgsql as $$ begin perform pg_sleep(0.4); return new; end $$;
         create trigger slow_member before update on workspace_member for each row execute function slow_member();",
    )
    .execute(&k.world.owner)
    .await
    .unwrap();
    let path = format!("/v1/workspace/members/{}", target.member);
    let results = join_all(2, |n| {
        let (path, body) = (
            path.clone(),
            json!({"role": if n == 0 { "accountant" } else { "front-desk" }}),
        );
        let who = if n == 0 {
            f.owner.clone()
        } else {
            f.admin.clone()
        };
        async move { k.patch(&path, &who, &body).await }
    })
    .await;
    assert!(
        results.iter().all(|r| r.status == 200),
        "{:?}",
        results
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    // Each entry says what the role was when it changed it: the second starts where the first ended.
    let rows: Vec<(String, String)> = sqlx::query_as(
        "select details->>'from', details->>'to' from security_event where kind = 'member.role-changed' order by created_at, id",
    )
    .fetch_all(&k.world.owner)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    let mut chain = rows.clone();
    chain.sort_by_key(|(from, _)| from != "teacher");
    assert_eq!(chain[0].0, "teacher");
    assert_eq!(
        chain[1].0, chain[0].1,
        "the second change read the role the first had set: {rows:?}"
    );
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where id = '{}'",
            target.member
        ))
        .await,
        chain[1].1
    );
}

async fn the_same_invitation_twice_at_once(f: &Fx) {
    let k = &f.kit;
    let results = join_all(2, |n| {
        let who = if n == 0 {
            f.owner.clone()
        } else {
            f.admin.clone()
        };
        async move {
            k.post(
                "/v1/workspace/invitations",
                &who,
                &json!({"emails": ["twice@example.test"], "role": "teacher"}),
            )
            .await
        }
    })
    .await;
    assert!(
        results.iter().all(|r| r.status == 201),
        "{:?}",
        results
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        1
    );
    let mut kinds: Vec<String> = k.log(A).await.into_iter().map(|e| e.0).collect();
    kinds.sort_unstable();
    assert_eq!(kinds, ["invitation.resent", "invitation.sent"]);
    // Two links were mailed and only the one written last works: the stored hash is exactly one of theirs.
    let sealed: Vec<String> = sqlx::query_scalar(
        "select payload->>'sealedToken' from outbox_event where payload->>'email' = 'twice@example.test'",
    )
    .fetch_all(&k.world.owner)
    .await
    .unwrap();
    assert_eq!(sealed.len(), 2);
    let stored = k.text("select token_hash from workspace_invitation").await;
    let working = sealed
        .iter()
        .filter(|s| hash_key(&open(s, SECRET).unwrap()) == stored)
        .count();
    assert_eq!(working, 1);
}

// ---------------------------------------------------------------------------------------------
// Moving between institutions

async fn switching_institution(f: &Fx) {
    let k = &f.kit;
    // A person in two institutions: the list keeps the order they joined in; the last used is active.
    let both = k.member(A, "both", "accountant").await;
    k.enrol(B, &both.user, "teacher").await;
    sqlx::query("update workspace_member set last_active_at = last_active_at - interval '10 seconds' where user_id = $1 and workspace_id = $2")
        .bind(&both.user).bind(A).execute(&k.world.owner).await.unwrap();
    sqlx::query("update workspace set branding = '{\"institutionLogo\": \"https://cdn.example.test/logo.png\"}' where id = $1")
        .bind(A).execute(&k.world.owner).await.unwrap();
    let reply = k.get("/v1/workspaces", &both).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let list = reply.body["workspaces"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(
        (
            list[0]["workspaceId"].as_str(),
            list[0]["role"].as_str(),
            list[0]["roleLabel"].as_str(),
            list[0]["active"].as_bool()
        ),
        (Some(A), Some("accountant"), Some("Accountant"), Some(false))
    );
    assert_eq!(list[0]["logo"], "https://cdn.example.test/logo.png");
    assert_eq!(
        (
            list[1]["workspaceId"].as_str(),
            list[1]["active"].as_bool(),
            list[1]["logo"].clone()
        ),
        (Some(B), Some(true), Value::Null)
    );
    assert!(
        list[0].get("id").is_none(),
        "the membership id stays private"
    );
    assert_eq!(
        k.get("/v1/workspace/access", &both).await.body["role"],
        "teacher"
    );

    let reply = k
        .post(&format!("/v1/workspaces/{A}/activate"), &both, &json!({}))
        .await;
    assert_eq!(
        (reply.status, reply.body["status"].as_str()),
        (StatusCode::OK, Some("ok"))
    );
    let list = k.get("/v1/workspaces", &both).await;
    assert_eq!(
        (
            list.body["workspaces"][0]["active"].as_bool(),
            list.body["workspaces"][1]["active"].as_bool()
        ),
        (Some(true), Some(false))
    );
    assert_eq!(
        k.get("/v1/workspace/access", &both).await.body["role"],
        "accountant"
    );

    // A parent's institution is labelled for them.
    let reply = k.get("/v1/workspaces", &f.parent).await;
    assert_eq!(reply.body["workspaces"][0]["roleLabel"], "Parent");
    // Not an institution the account belongs to: 404, and nothing moves.
    for world in [k, &k.without_rls()] {
        expect(
            &world
                .post(
                    &format!("/v1/workspaces/{B}/activate"),
                    &f.teacher,
                    &json!({}),
                )
                .await,
            404,
            "You do not belong to that institution.",
        );
    }
    assert_eq!(
        k.get("/v1/workspace/access", &f.teacher).await.body["role"],
        "teacher"
    );
    let listed = k.get("/v1/workspaces", &f.teacher).await;
    assert!(!listed.body.to_string().contains(B));
    expect(
        &k.post("/v1/workspaces/nope/activate", &f.teacher, &json!({}))
            .await,
        404,
        "That record was not found.",
    );
    assert_eq!(
        k.anonymous(
            "POST",
            &format!("/v1/workspaces/{A}/activate"),
            Some(&json!({}))
        )
        .await
        .status,
        401
    );
    assert_eq!(k.anonymous("GET", "/v1/workspaces", None).await.status, 401);
    // Someone who belongs to nothing has an empty list.
    let nobody = k.newcomer("nobody").await;
    assert_eq!(
        k.get("/v1/workspaces", &nobody).await.body,
        json!({"workspaces": []})
    );
}

async fn a_tab_that_shows_another_institution(f: &Fx) {
    let k = &f.kit;
    let both = k.member(A, "both", "admin").await;
    k.enrol(B, &both.user, "teacher").await;
    // The account now works in B; a tab still showing A is refused rather than let write to B.
    for (method, path, body) in [
        ("GET", "/v1/workspace/access", None),
        ("GET", "/v1/workspace/members", None),
        ("GET", "/v1/workspace/invitations", None),
        ("GET", "/v1/workspace/roles", None),
    ] {
        let reply = k
            .send(
                method,
                path,
                Some(&both.cookie),
                &[("x-workspace-id", A)],
                body,
            )
            .await;
        assert_eq!(
            (reply.status.as_u16(), reply.code()),
            (409, "workspace-changed"),
            "{path}"
        );
    }
    let reply = k
        .send(
            "GET",
            "/v1/workspace/access",
            Some(&both.cookie),
            &[("x-workspace-id", B)],
            None,
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK);
}

// ---------------------------------------------------------------------------------------------
// Isolation, sessions, and all-or-nothing

async fn another_institution_is_never_reached(f: &Fx) {
    let k = &f.kit;
    let theirs_invitation = invitation(
        k,
        B,
        "theirs@example.test",
        "teacher",
        &token(60),
        "1 day",
        None,
    )
    .await;
    for world in [k, &k.without_rls()] {
        let path = format!("/v1/workspace/members/{}", f.teacher_b.member);
        expect(
            &world
                .patch(&path, &f.owner, &json!({"role": "staff"}))
                .await,
            404,
            "That member was not found.",
        );
        expect(
            &world.delete(&path, &f.owner).await,
            404,
            "That member was not found.",
        );
        expect(
            &world.get(&path, &f.owner).await,
            404,
            "That member was not found.",
        );
        let path = format!("/v1/workspace/invitations/{theirs_invitation}");
        expect(
            &world.delete(&path, &f.admin).await,
            404,
            "That invitation was not found.",
        );
        // Their people are not on this institution's list, nor mine on theirs.
        let team = world.get("/v1/workspace/members", &f.owner).await;
        assert!(!names(&team.body, "members").contains(&f.teacher_b.email));
        let reply = world
            .post(
                "/v1/workspace/invitations",
                &f.owner,
                &json!({"emails": [f.teacher_b.email.clone()]}),
            )
            .await;
        assert_eq!(
            reply.body["sent"].as_array().unwrap().len(),
            1,
            "belonging elsewhere is not belonging here"
        );
        sqlx::query("delete from workspace_invitation where workspace_id = $1")
            .bind(A)
            .execute(&k.world.owner)
            .await
            .unwrap();
    }
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where id = '{}'",
            f.teacher_b.member
        ))
        .await,
        "teacher"
    );
    assert_eq!(
        k.count(&format!(
            "select count(*) from security_event where workspace_id = '{B}'"
        ))
        .await,
        0
    );
}

async fn a_signed_out_person_reaches_nothing_private(f: &Fx) {
    let k = &f.kit;
    let id = Uuid::new_v4();
    for (method, path) in [
        ("GET", "/v1/workspace/access".to_owned()),
        ("GET", "/v1/workspace/members".to_owned()),
        ("GET", format!("/v1/workspace/members/{id}")),
        ("PATCH", format!("/v1/workspace/members/{id}")),
        ("DELETE", format!("/v1/workspace/members/{id}")),
        ("GET", "/v1/workspace/roles".to_owned()),
        ("GET", "/v1/workspace/invitations".to_owned()),
        ("POST", "/v1/workspace/invitations".to_owned()),
        ("POST", format!("/v1/workspace/invitations/{id}/resend")),
        ("DELETE", format!("/v1/workspace/invitations/{id}")),
        ("GET", "/v1/workspaces".to_owned()),
        ("POST", "/v1/workspaces".to_owned()),
        ("POST", format!("/v1/workspaces/{id}/activate")),
    ] {
        let reply = k.anonymous(method, &path, Some(&json!({}))).await;
        assert_eq!(reply.status, 401, "{method} {path}");
    }
    // A session that has run out is as good as none.
    sqlx::query("update session set expires_at = (now() at time zone 'utc') - interval '1 minute'")
        .execute(&k.world.owner)
        .await
        .unwrap();
    assert_eq!(k.get("/v1/workspace/access", &f.owner).await.status, 401);
}

async fn the_change_and_its_entry_stand_or_fall_together(f: &Fx) {
    let k = &f.kit;
    let target = k.member(A, "target", "teacher").await;
    let path = format!("/v1/workspace/members/{}", target.member);

    let reply = refusing_entries(
        k,
        A,
        k.patch(&path, &f.owner, &json!({"role": "accountant"})),
    )
    .await;
    assert!(reply.status.as_u16() >= 400, "{}", reply.body);
    assert_eq!(
        k.text(&format!(
            "select role from workspace_member where id = '{}'",
            target.member
        ))
        .await,
        "teacher"
    );

    let reply = refusing_entries(k, A, k.delete(&path, &f.owner)).await;
    assert!(reply.status.as_u16() >= 400, "{}", reply.body);
    assert_eq!(
        k.count(&format!(
            "select count(*) from workspace_member where id = '{}'",
            target.member
        ))
        .await,
        1
    );

    let reply = refusing_entries(
        k,
        A,
        k.post(
            "/v1/workspace/invitations",
            &f.owner,
            &json!({"emails": ["unlogged@example.test", "unlogged2@example.test"]}),
        ),
    )
    .await;
    assert!(reply.status.as_u16() >= 400, "{}", reply.body);
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        0
    );
    assert_eq!(
        k.count("select count(*) from outbox_event").await,
        0,
        "nothing is announced for an invitation with no trace"
    );

    let id = invitation(
        k,
        A,
        "kept@example.test",
        "staff",
        &token(70),
        "1 day",
        None,
    )
    .await;
    let reply = refusing_entries(
        k,
        A,
        k.delete(&format!("/v1/workspace/invitations/{id}"), &f.owner),
    )
    .await;
    assert!(reply.status.as_u16() >= 400);
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        1
    );
    let reply = refusing_entries(
        k,
        A,
        k.post(
            &format!("/v1/workspace/invitations/{id}/resend"),
            &f.owner,
            &json!({}),
        ),
    )
    .await;
    assert!(reply.status.as_u16() >= 400);
    assert_eq!(
        k.text("select token_hash from workspace_invitation").await,
        hash_key(&token(70)),
        "the old link still works"
    );
    assert_eq!(k.count("select count(*) from outbox_event").await, 0);

    // Joining: no account, no membership, and the link still works once the log can be written.
    let reply = refusing_entries(
        k,
        A,
        k.anonymous(
            "POST",
            &format!("/v1/invitations/{}/accept", token(70)),
            Some(&json!({"name": "Kept Kim", "password": "A-long-synthetic-password-1"})),
        ),
    )
    .await;
    assert!(reply.status.as_u16() >= 400, "{}", reply.body);
    assert_eq!(
        k.count("select count(*) from \"user\" where email = 'kept@example.test'")
            .await,
        0
    );
    assert_eq!(k.count("select count(*) from account").await, 0);
    assert_eq!(
        k.count("select count(*) from workspace_invitation").await,
        1
    );
    let again = k
        .anonymous(
            "POST",
            &format!("/v1/invitations/{}/accept", token(70)),
            Some(&json!({"name": "Kept Kim", "password": "A-long-synthetic-password-1"})),
        )
        .await;
    assert_eq!(again.status, 200, "{}", again.body);
}

async fn the_database_is_down(f: &Fx) {
    let down = f.kit.world.with_closed_pool();
    let reply = down
        .call(
            "GET",
            "/v1/invitations/synthetic-invitation-link-0001-abcdefghijklmnopq",
            None,
            &[],
            None,
        )
        .await;
    assert_eq!(reply.status, 503, "{}", reply.body);
    let reply = down
        .call(
            "GET",
            "/v1/workspace/access",
            Some(&f.owner.cookie),
            &[],
            None,
        )
        .await;
    assert_eq!(reply.status, 503, "{}", reply.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn workspace_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    let only = std::env::var("ONLY").ok();
    macro_rules! case {
        ($name:ident) => {{
            if only
                .as_deref()
                .is_none_or(|o| stringify!($name).contains(o))
            {
                let f = fixture(&server).await;
                $name(&f).await;
            }
        }};
    }
    case!(the_caller_and_the_roles);
    case!(the_team);
    case!(changing_a_role);
    case!(removing_a_member);
    case!(inviting);
    case!(what_an_invitation_must_say);
    case!(the_same_invitation_twice_at_once);
    case!(two_changes_to_one_member_at_once);
    case!(sending_again_and_taking_back);
    case!(looking_up_a_link);
    case!(joining_as_a_newcomer);
    case!(joining_with_an_account);
    case!(a_link_taken_back_or_replaced_in_the_meantime);
    case!(switching_institution);
    case!(a_tab_that_shows_another_institution);
    case!(another_institution_is_never_reached);
    case!(a_signed_out_person_reaches_nothing_private);
    case!(the_change_and_its_entry_stand_or_fall_together);
    case!(the_database_is_down);
}
