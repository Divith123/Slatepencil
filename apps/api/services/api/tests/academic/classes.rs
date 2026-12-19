//! Classes and sections end to end: the real router and SQL on a private PostgreSQL, as the
//! unprivileged role. Each case mirrors something the legacy class code promises.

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

struct Fx {
    world: World,
    admin: String,
    teacher_member: String,
    teacher: String,
    guardian: String,
    owner_b: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    let (_, admin) = world.staff_member(A, "admin", "admin").await;
    let (teacher_member, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    Fx {
        world,
        admin,
        teacher_member,
        teacher,
        guardian,
        owner_b,
    }
}

fn names(reply: &support::Reply, key: &str) -> Vec<String> {
    reply.body[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect()
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    assert_eq!(
        w.get("/v1/classes", &f.teacher).await.status,
        StatusCode::OK,
        "a teacher may read the register's classes"
    );
    assert_eq!(
        w.get("/v1/classes", &f.guardian).await.status,
        StatusCode::FORBIDDEN
    );
    for reply in [
        w.post("/v1/classes", &f.teacher, &json!({"names": "Class 1"}))
            .await,
        w.post(
            "/v1/classes/delete",
            &f.teacher,
            &json!({"ids": ["3f2c1a9e-0000-4000-8000-000000000001"]}),
        )
        .await,
        w.patch(
            "/v1/classes/3f2c1a9e-0000-4000-8000-000000000001",
            &f.teacher,
            &json!({"name": "x"}),
        )
        .await,
    ] {
        assert_eq!(
            (reply.status, reply.code()),
            (StatusCode::FORBIDDEN, "forbidden")
        );
    }
    assert_eq!(
        w.get("/v1/classes", "garbage").await.status,
        StatusCode::UNAUTHORIZED
    );
}

async fn creating(f: &Fx) {
    let w = &f.world;
    let made = w.post("/v1/classes", &f.admin, &json!({"names": "Class 2, class 2;\nClass 10 ,Nursery", "stage": "primary", "sections": "B, A,a"})).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(names(&made, "created"), ["Class 2", "Class 10", "Nursery"]);
    assert_eq!(made.body["skipped"], json!([]));
    let first = &made.body["created"][0];
    assert_eq!(
        (
            first["stage"].as_str(),
            first["position"].as_i64(),
            first["studentCount"].as_i64()
        ),
        (Some("primary"), Some(0), Some(0))
    );
    let sections: Vec<&str> = first["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(sections, ["A", "B"], "deduplicated and in name order");
    assert_eq!(made.body["created"][2]["position"], 2);

    // Names already taken are skipped, ignoring case; the rest are added after the highest position.
    let again = w.post("/v1/classes", &f.admin, &json!({"classes": [{"name": "CLASS 2"}, {"name": "Class 3", "stage": "middle"}, {"name": "Class 3"}]})).await;
    assert_eq!(again.status, StatusCode::CREATED);
    assert_eq!(
        (names(&again, "created"), again.body["skipped"].clone()),
        (vec!["Class 3".to_owned()], json!(["CLASS 2"]))
    );
    assert_eq!(
        (
            again.body["created"][0]["position"].clone(),
            again.body["created"][0]["stage"].clone()
        ),
        (json!(3), json!("middle"))
    );
    let none = w
        .post("/v1/classes", &f.admin, &json!({"names": "class 3"}))
        .await;
    assert_eq!(
        (none.status, none.body["created"].clone()),
        (StatusCode::CREATED, json!([]))
    );

    // The list is in display order; the legacy sorted by position then name.
    assert_eq!(
        names(&w.get("/v1/classes", &f.teacher).await, "classes"),
        ["Class 2", "Class 10", "Nursery", "Class 3"]
    );

    for (body, message) in [
        (json!({}), "Enter at least one {group} name."),
        (
            json!({"names": "  , ;"}),
            "Enter at least one {group} name.",
        ),
        (json!({"names": 5}), "Enter at least one {group} name."),
        (
            json!({"names": "A", "stage": "college"}),
            "Choose a stage from the list.",
        ),
        (
            json!({"names": "A", "sections": 5}),
            "Enter the {section} names.",
        ),
        (
            json!({"classes": [{"name": "x".repeat(41)}]}),
            "Use at most 40 characters.",
        ),
        (
            json!({"names": "A", "sections": ["x".repeat(21)]}),
            "{Section} names can have at most 20 characters.",
        ),
        (
            json!({"names": (0..41).map(|i| format!("C{i}")).collect::<Vec<_>>().join(",")}),
            "Add at most 40 {group.many} at a time.",
        ),
        (
            json!({"names": "A", "sections": (0..27).map(|i| format!("S{i}")).collect::<Vec<_>>().join(",")}),
            "{A group} can have at most 26 {section.many}.",
        ),
    ] {
        let reply = w.post("/v1/classes", &f.admin, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str().unwrap()),
            (StatusCode::BAD_REQUEST, message),
            "{body}"
        );
    }
    assert_eq!(
        w.count("select count(*) from school_class").await,
        4,
        "no refused request left a class behind"
    );
}

async fn two_requests_for_one_name(f: &Fx) {
    let body = json!({"names": "Class 7", "sections": "A"});
    let replies = support::join_all(4, |_| f.world.post("/v1/classes", &f.admin, &body)).await;
    let created = replies
        .iter()
        .filter(|r| r.body["created"].as_array().is_some_and(|c| c.len() == 1))
        .count();
    let refused = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .count();
    let skipped = replies
        .iter()
        .filter(|r| r.body["skipped"].as_array().is_some_and(|c| c.len() == 1))
        .count();
    assert_eq!(
        created,
        1,
        "{:?}",
        replies
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        created + refused + skipped,
        4,
        "every other copy was told it already exists"
    );
    assert_eq!(f.world.count("select count(*) from school_class").await, 1);
    assert_eq!(
        f.world.count("select count(*) from class_section").await,
        1,
        "a losing request leaves no orphan section"
    );
}

async fn updating_and_removing(f: &Fx) {
    let w = &f.world;
    let one = w
        .post(
            "/v1/classes",
            &f.admin,
            &json!({"names": "Class 1, Class 2", "stage": "primary"}),
        )
        .await;
    let (id1, id2) = (
        one.body["created"][0]["id"].as_str().unwrap().to_owned(),
        one.body["created"][1]["id"].as_str().unwrap().to_owned(),
    );

    let renamed = w
        .patch(
            &format!("/v1/classes/{id1}"),
            &f.admin,
            &json!({"name": "  Class   One ", "stage": null}),
        )
        .await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.body);
    assert_eq!(
        (
            renamed.body["class"]["name"].clone(),
            renamed.body["class"]["stage"].clone()
        ),
        (json!("Class One"), Value::Null)
    );
    let clash = w
        .patch(
            &format!("/v1/classes/{id1}"),
            &f.admin,
            &json!({"name": "class 2"}),
        )
        .await;
    assert_eq!(
        (clash.status, clash.body["detail"].as_str().unwrap()),
        (StatusCode::CONFLICT, "class 2 already exists.")
    );
    let same = w
        .patch(&format!("/v1/classes/{id1}"), &f.admin, &json!({}))
        .await;
    assert_eq!(
        same.body["class"]["name"], "Class One",
        "an empty change changes nothing"
    );
    for (body, message) in [
        (json!({"name": ""}), "Enter {a group} name."),
        (
            json!({"name": "x".repeat(41)}),
            "Use at most 40 characters.",
        ),
        (json!({"stage": "x"}), "Choose a stage from the list."),
        (json!({"name": 5}), "Enter {a group} name."),
    ] {
        let reply = w
            .patch(&format!("/v1/classes/{id1}"), &f.admin, &body)
            .await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str().unwrap()),
            (StatusCode::BAD_REQUEST, message),
            "{body}"
        );
    }
    assert_eq!(
        w.patch(
            &format!("/v1/classes/{id1}"),
            &f.owner_b,
            &json!({"name": "Mine"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.patch("/v1/classes/nope", &f.admin, &json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get(&format!("/v1/classes/{id1}"), &f.owner_b).await.body["detail"],
        "That {group} was not found."
    );
    assert_eq!(
        w.get(&format!("/v1/classes/{id1}"), &f.teacher).await.body["class"]["name"],
        "Class One"
    );

    // Deleting: another institution cannot, a class with exams cannot, the rest can.
    assert_eq!(
        w.delete(&format!("/v1/classes/{id1}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let year = "00000000-0000-4000-8000-0000000000y1".replace('y', "a");
    sqlx::query("insert into academic_year (id, workspace_id, name, start_date, end_date) values ($1, $2, '2026', '2026-01-01', '2026-12-31')").bind(&year).bind(A).execute(&w.owner).await.unwrap();
    sqlx::query("insert into exam (id, workspace_id, class_id, name, academic_year_id) values ('e1', $1, $2, 'Term 1', $3)").bind(A).bind(&id1).bind(&year).execute(&w.owner).await.unwrap();
    let blocked = w.delete(&format!("/v1/classes/{id1}"), &f.admin).await;
    assert_eq!(
        (blocked.status, blocked.code()),
        (StatusCode::CONFLICT, "has-exams")
    );
    assert_eq!(
        blocked.body["detail"],
        "This {group} has {exam.many} on record, so it cannot be deleted. Delete its {exam.many} first."
    );
    let many = w
        .post("/v1/classes/delete", &f.admin, &json!({"ids": [id1, id2]}))
        .await;
    assert_eq!(
        (many.status, many.body["detail"].as_str().unwrap()),
        (
            StatusCode::CONFLICT,
            "This {group} has {exam.many} on record, so it cannot be deleted. Delete its {exam.many} first."
        )
    );
    assert_eq!(
        w.count("select count(*) from school_class").await,
        2,
        "nothing was deleted when one was protected"
    );

    let gone = w.delete(&format!("/v1/classes/{id2}"), &f.admin).await;
    assert_eq!(
        (gone.status, gone.body.clone()),
        (StatusCode::OK, json!({"status": "ok"}))
    );
    assert_eq!(
        w.delete(&format!("/v1/classes/{id2}"), &f.admin)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // A bulk delete only touches this institution's classes and counts what it removed.
    let b_class = w
        .post("/v1/classes", &f.owner_b, &json!({"names": "Theirs"}))
        .await;
    assert_eq!(
        b_class.status,
        StatusCode::CREATED,
        "in B the founder is the owner"
    );
    let theirs = b_class.body["created"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("delete from exam")
        .execute(&w.owner)
        .await
        .unwrap();
    let swept = w
        .post(
            "/v1/classes/delete",
            &f.admin,
            &json!({"ids": [id1, theirs]}),
        )
        .await;
    assert_eq!(
        (swept.status, swept.body),
        (StatusCode::OK, json!({"removed": 1})),
        "only this institution's class goes"
    );
    assert_eq!(
        w.count(&format!(
            "select count(*) from school_class where workspace_id = '{B}'"
        ))
        .await,
        1,
        "B's class is untouched"
    );
    for (body, message) in [
        (json!({}), "Choose at least one."),
        (json!({"ids": []}), "Choose at least one."),
        (json!({"ids": ["nope"]}), "One of those is not a valid id."),
    ] {
        assert_eq!(
            w.post("/v1/classes/delete", &f.admin, &body).await.body["detail"],
            message,
            "{body}"
        );
    }
}

async fn sections(f: &Fx) {
    let w = &f.world;
    let class = w
        .post("/v1/classes", &f.admin, &json!({"names": "Class 5"}))
        .await
        .body["created"][0]
        .clone();
    let id = class["id"].as_str().unwrap();
    for name in ["Section 10", "Section 2", "b", "A"] {
        let added = w
            .post(
                &format!("/v1/classes/{id}/sections"),
                &f.admin,
                &json!({"name": name}),
            )
            .await;
        assert_eq!(added.status, StatusCode::CREATED, "{}", added.body);
    }
    let shown = w.get(&format!("/v1/classes/{id}"), &f.teacher).await;
    let order: Vec<&str> = shown.body["class"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        order,
        ["A", "b", "Section 2", "Section 10"],
        "natural order, ignoring case"
    );
    let dup = w
        .post(
            &format!("/v1/classes/{id}/sections"),
            &f.admin,
            &json!({"name": "a"}),
        )
        .await;
    assert_eq!(
        (dup.status, dup.body["detail"].as_str().unwrap()),
        (StatusCode::CONFLICT, "{Section} a already exists.")
    );
    for (body, message) in [
        (json!({}), "Enter {a section} name."),
        (json!({"name": "  "}), "Enter {a section} name."),
        (
            json!({"name": "x".repeat(21)}),
            "Use at most 20 characters.",
        ),
        (json!({"name": 5}), "Enter {a section} name."),
    ] {
        assert_eq!(
            w.post(&format!("/v1/classes/{id}/sections"), &f.admin, &body)
                .await
                .body["detail"],
            message,
            "{body}"
        );
    }
    assert_eq!(
        w.post(
            &format!("/v1/classes/{id}/sections"),
            &f.owner_b,
            &json!({"name": "Z"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // The cap is 26 sections, even when many are added at once.
    for i in 0..21 {
        assert_eq!(
            w.post(
                &format!("/v1/classes/{id}/sections"),
                &f.admin,
                &json!({"name": format!("S{i}")})
            )
            .await
            .status,
            StatusCode::CREATED
        );
    }
    let url = format!("/v1/classes/{id}/sections");
    let bodies: Vec<Value> = (0..12).map(|i| json!({"name": format!("R{i}")})).collect();
    let racing = support::join_all(12, |i| w.post(&url, &f.admin, &bodies[i])).await;
    let created = racing
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    assert_eq!(
        created, 1,
        "with 25 sections there is room for exactly one more"
    );
    let refused: Vec<_> = racing
        .iter()
        .filter(|r| r.status == StatusCode::BAD_REQUEST)
        .collect();
    assert_eq!(refused.len(), 11);
    assert_eq!(
        refused[0].body["detail"],
        "{A group} can have at most 26 {section.many}."
    );
    assert_eq!(w.count("select count(*) from class_section").await, 26);

    // Changing a section: name, capacity, class teacher.
    let section = shown.body["class"]["sections"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let url = format!("/v1/classes/sections/{section}");
    let set = w
        .patch(
            &url,
            &f.admin,
            &json!({"name": "  Alpha ", "capacity": "40", "classTeacherId": f.teacher_member}),
        )
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    let s = set.body["class"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == section.as_str())
        .unwrap()
        .clone();
    assert_eq!(
        (
            s["name"].clone(),
            s["capacity"].clone(),
            s["classTeacher"]["name"].clone()
        ),
        (json!("Alpha"), json!(40), json!("Person teacher"))
    );
    let cleared = w
        .patch(
            &url,
            &f.admin,
            &json!({"capacity": null, "classTeacherId": ""}),
        )
        .await;
    let s = cleared.body["class"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == section.as_str())
        .unwrap()
        .clone();
    assert_eq!(
        (
            s["capacity"].clone(),
            s["classTeacher"].clone(),
            s["name"].clone()
        ),
        (Value::Null, Value::Null, json!("Alpha"))
    );
    let capacity = "Enter a whole number of places from 1 to 5000, or leave it empty.";
    for (body, message) in [
        (json!({"capacity": 0}), capacity),
        (json!({"capacity": 5001}), capacity),
        (json!({"capacity": "abc"}), capacity),
        (json!({"capacity": "1e2"}), capacity),
        (
            json!({"classTeacherId": "00000000-0000-4000-8000-0000000000aa"}),
            "Choose a member of this workspace.",
        ),
        (
            json!({"classTeacherId": 5}),
            "Choose a member of this workspace.",
        ),
        (json!({"name": ""}), "Enter {a section} name."),
    ] {
        let reply = w.patch(&url, &f.admin, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str().unwrap()),
            (StatusCode::BAD_REQUEST, message),
            "{body}"
        );
    }
    // A parent in the portal cannot be a class teacher, and a member of another institution cannot either.
    let (guardian_member, _) = w.staff_member(A, "portal-parent", "guardian").await;
    assert_eq!(
        w.patch(&url, &f.admin, &json!({"classTeacherId": guardian_member}))
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    let taken = w.patch(&url, &f.admin, &json!({"name": "b"})).await;
    assert_eq!(
        (taken.status, taken.body["detail"].as_str().unwrap()),
        (StatusCode::CONFLICT, "{Section} b already exists.")
    );
    assert_eq!(
        w.patch(&url, &f.owner_b, &json!({"name": "Mine"}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    let removed = w.delete(&url, &f.admin).await;
    assert_eq!(removed.status, StatusCode::OK);
    assert_eq!(
        removed.body["class"]["sections"].as_array().unwrap().len(),
        25
    );
    assert_eq!(w.delete(&url, &f.admin).await.status, StatusCode::NOT_FOUND);
}

/// Row-level security is the second defence. With it switched off the application still keeps one
/// institution out of another's classes and sections.
async fn the_application_isolates_on_its_own(f: &Fx) {
    let bare = f.world.without_rls();
    let made = bare
        .post(
            "/v1/classes",
            &f.admin,
            &json!({"names": "Private", "sections": "A"}),
        )
        .await;
    let class = made.body["created"][0]["id"].as_str().unwrap().to_owned();
    let section = made.body["created"][0]["sections"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        bare.get(&format!("/v1/classes/{class}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.patch(
            &format!("/v1/classes/{class}"),
            &f.owner_b,
            &json!({"name": "Mine"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.delete(&format!("/v1/classes/{class}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.post(
            &format!("/v1/classes/{class}/sections"),
            &f.owner_b,
            &json!({"name": "Z"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.patch(
            &format!("/v1/classes/sections/{section}"),
            &f.owner_b,
            &json!({"name": "Z"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.delete(&format!("/v1/classes/sections/{section}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        names(&bare.get("/v1/classes", &f.owner_b).await, "classes"),
        Vec::<String>::new(),
        "B lists none of A's classes"
    );
    let swept = bare
        .post("/v1/classes/delete", &f.owner_b, &json!({"ids": [class]}))
        .await;
    assert_eq!(swept.body, json!({"removed": 0}));
    assert_eq!(
        bare.count("select count(*) from school_class").await,
        1,
        "nothing of A's was touched"
    );
}

async fn counts(f: &Fx) {
    let w = &f.world;
    let class = w
        .post(
            "/v1/classes",
            &f.admin,
            &json!({"names": "Class 9", "sections": "A,B"}),
        )
        .await
        .body["created"][0]
        .clone();
    let (id, a_id) = (
        class["id"].as_str().unwrap().to_owned(),
        class["sections"][0]["id"].as_str().unwrap().to_owned(),
    );
    for n in 1..=3 {
        let student = w.student(A, 100 + n).await;
        sqlx::query("update student set class_id = $1, section_id = $2 where id = $3")
            .bind(&id)
            .bind(if n < 3 { Some(&a_id) } else { None })
            .bind(&student)
            .execute(&w.owner)
            .await
            .unwrap();
    }
    sqlx::query("insert into fee_item (id, workspace_id, class_id, name, amount, due_date) values ('fi1', $1, $2, 'Tuition', 100, '2026-06-01')").bind(A).bind(&id).execute(&w.owner).await.unwrap();
    let got = w.get(&format!("/v1/classes/{id}"), &f.teacher).await.body["class"].clone();
    assert_eq!(
        (got["studentCount"].clone(), got["feeCount"].clone()),
        (json!(3), json!(1))
    );
    assert_eq!(got["sections"][0]["studentCount"], 2);
    assert_eq!(got["sections"][1]["studentCount"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn classes_end_to_end() {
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
    case!(creating);
    case!(two_requests_for_one_name);
    case!(updating_and_removing);
    case!(sections);
    case!(the_application_isolates_on_its_own);
    case!(counts);
}
