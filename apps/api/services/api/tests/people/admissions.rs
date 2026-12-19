//! Admissions end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Each case mirrors something the legacy applicant, journey, paper and lead code promises.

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

struct Fx {
    world: World,
    admin: String,
    desk: String,
    desk_member: String,
    teacher: String,
    staff: String,
    guardian: String,
    owner_b: String,
    class: String,
    section: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    sqlx::raw_sql(include_str!(
        "../../../../crates/persistence/rls/parts/people/admissions.sql"
    ))
    .execute(&world.owner)
    .await
    .unwrap();
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    sqlx::query("update workspace set type = 'school' where id = $1")
        .bind(A)
        .execute(&world.owner)
        .await
        .unwrap();
    let (_, admin) = world.staff_member(A, "admin", "admin").await;
    let (desk_member, desk) = world.staff_member(A, "desk", "front-desk").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, staff) = world.staff_member(A, "staff", "staff").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    let class = "00000000-0000-4000-8000-00000000c001".to_owned();
    let section = "00000000-0000-4000-8000-00000000a001".to_owned();
    sqlx::query("insert into school_class (id, workspace_id, name) values ($1, $2, 'Class 5')")
        .bind(&class)
        .bind(A)
        .execute(&world.owner)
        .await
        .unwrap();
    sqlx::query("insert into class_section (id, class_id, name, capacity) values ($1, $2, 'A', 2)")
        .bind(&section)
        .bind(&class)
        .execute(&world.owner)
        .await
        .unwrap();
    Fx {
        world,
        admin,
        desk,
        desk_member,
        teacher,
        staff,
        guardian,
        owner_b,
        class,
        section,
    }
}

impl Fx {
    async fn enquire(&self, name: &str) -> String {
        let reply = self
            .world
            .post(
                "/v1/admissions",
                &self.desk,
                &json!({"firstName": name, "lastName": "Rao", "phone": "98765 43210", "classId": self.class,
                        "guardianName": "Meera Rao", "guardianRelation": "mother", "email": "Meera@Example.test"}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        reply.body["applicant"]["id"].as_str().unwrap().to_owned()
    }

    async fn mv(&self, id: &str, body: Value) -> Reply {
        self.world
            .post(&format!("/v1/admissions/{id}/move"), &self.desk, &body)
            .await
    }

    /// Walks an applicant to an accepted offer for the fixture's section.
    async fn accept(&self, id: &str) {
        let applied = self.mv(id, json!({"to": "applied"})).await;
        assert_eq!(applied.status, StatusCode::OK, "{:?}", applied.body);
        for paper in applied.body["applicant"]["documents"].as_array().unwrap() {
            let reply = self
                .world
                .patch(
                    &format!(
                        "/v1/admissions/{id}/papers/{}",
                        paper["id"].as_str().unwrap()
                    ),
                    &self.desk,
                    &json!({"status": "verified"}),
                )
                .await;
            assert_eq!(reply.status, StatusCode::OK);
        }
        let offered = self
            .mv(id, json!({"to": "offered", "sectionId": self.section}))
            .await;
        assert_eq!(offered.status, StatusCode::OK, "{:?}", offered.body);
        let accepted = self.mv(id, json!({"to": "accepted"})).await;
        assert_eq!(accepted.status, StatusCode::OK, "{:?}", accepted.body);
    }

    async fn stage_of(&self, id: &str) -> String {
        self.world
            .get(&format!("/v1/admissions/{id}"), &self.admin)
            .await
            .body["applicant"]["stage"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

fn said(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    for (who, cookie) in [
        ("teacher", &f.teacher),
        ("staff", &f.staff),
        ("guardian", &f.guardian),
    ] {
        for path in [
            "/v1/admissions",
            "/v1/admissions/board",
            "/v1/leads",
            "/v1/leads/matches",
        ] {
            assert_eq!(
                w.get(path, cookie).await.status,
                StatusCode::FORBIDDEN,
                "{who} {path}"
            );
        }
        assert_eq!(
            w.post("/v1/admissions", cookie, &json!({"firstName": "X"}))
                .await
                .status,
            StatusCode::FORBIDDEN,
            "{who} creates"
        );
        assert_eq!(
            w.post("/v1/admissions/delete", cookie, &json!({"ids": [NOBODY]}))
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        w.get("/v1/admissions", &f.desk).await.status,
        StatusCode::OK
    );
    assert_eq!(
        w.call("GET", "/v1/admissions", None, &[], None)
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
    // The front desk admits, but only those who may delete applicants delete them.
    let id = f.enquire("Asha").await;
    assert_eq!(
        w.post("/v1/admissions/delete", &f.desk, &json!({"ids": [id]}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/admissions/delete", &f.admin, &json!({"ids": [id]}))
            .await
            .body,
        json!({"deleted": 1})
    );
}

async fn creating(f: &Fx) {
    let w = &f.world;
    for (body, sentence) in [
        (
            json!({}),
            "firstName must be shorter than or equal to 80 characters",
        ),
        (json!({"firstName": "   "}), "Enter the applicant's name."),
        (
            json!({"firstName": 5}),
            "firstName must be shorter than or equal to 80 characters",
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
            json!({"firstName": "A", "guardianRelation": "uncle"}),
            "The relation must be father, mother, guardian or other.",
        ),
        (
            json!({"firstName": "A", "source": "billboard"}),
            "The source must be one of: walk-in, phone, website, referral, campaign, other.",
        ),
        (
            json!({"firstName": "A", "classId": NOBODY}),
            "Choose one of the groups you have set up.",
        ),
        (
            json!({"firstName": "A", "ownerId": "nope"}),
            "That is not a valid person.",
        ),
    ] {
        let reply = w.post("/v1/admissions", &f.desk, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
    let owner_unknown = w
        .post(
            "/v1/admissions",
            &f.desk,
            &json!({"firstName": "A", "ownerId": NOBODY}),
        )
        .await;
    assert_eq!(owner_unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(said(&owner_unknown), "That person is not on your team.");
    let parent_owner = w
        .post(
            "/v1/admissions",
            &f.desk,
            &json!({"firstName": "A", "ownerId": f.desk_member}),
        )
        .await;
    assert_eq!(
        parent_owner.status,
        StatusCode::BAD_REQUEST,
        "an id that is not a uuid"
    );

    let created = w
        .post(
            "/v1/admissions",
            &f.desk,
            &json!({"firstName": "  Asha  ", "lastName": "Rao", "gender": "F", "dateOfBirth": "05/03/2014",
                    "phone": "+91 98765-43210", "email": " Meera@Example.TEST ", "guardianName": "Meera",
                    "classId": f.class, "extra": "dropped"}),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{:?}", created.body);
    let a = &created.body["applicant"];
    assert_eq!(
        (
            a["firstName"].as_str(),
            a["gender"].as_str(),
            a["dateOfBirth"].as_str(),
            a["phone"].as_str(),
            a["email"].as_str(),
            a["stage"].as_str(),
            a["source"].as_str(),
            a["className"].as_str(),
            a["guardianRelation"].as_str(),
        ),
        (
            Some("Asha"),
            Some("female"),
            Some("2014-03-05"),
            Some("+919876543210"),
            Some("meera@example.test"),
            Some("enquiry"),
            Some("walk-in"),
            Some("Class 5"),
            Some("guardian"),
        )
    );
    assert_eq!(a["nextStages"], json!(["applied", "declined", "withdrawn"]));
    assert_eq!(a["papers"], json!({"total": 0, "verified": 0}));
    assert_eq!(a["documents"], json!([]));
    let id = a["id"].as_str().unwrap();
    assert_eq!(
        w.count(&format!(
            "select count(*) from record_activity where target_id = '{id}' and kind = 'applicant.created'"
        ))
        .await,
        1,
        "the timeline says the enquiry was recorded"
    );
    assert_eq!(
        w.get(&format!("/v1/admissions/{id}"), &f.desk).await.body["applicant"]["id"],
        id
    );
    assert_eq!(
        w.get("/v1/admissions/not-an-id", &f.desk).await.status,
        StatusCode::NOT_FOUND
    );
}

async fn listing(f: &Fx) {
    let w = &f.world;
    let asha = f.enquire("Asha").await;
    let bala = f.enquire("Bala").await;
    sqlx::query("update applicant set phone = '+4420711234567', last_name = 'Iyer', source = 'phone' where id = $1")
        .bind(&bala)
        .execute(&w.owner)
        .await
        .unwrap();
    let names = |r: &Reply| -> Vec<String> {
        r.body["applicants"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["firstName"].as_str().unwrap().to_owned())
            .collect()
    };
    let all = w.get("/v1/admissions", &f.desk).await;
    assert_eq!(names(&all), ["Asha", "Bala"]);
    assert_eq!(all.body["total"], 2);
    assert_eq!(all.body["counts"]["enquiry"], 2);
    assert_eq!(all.body["counts"]["enrolled"], 0);
    for (query, expected) in [
        ("q=iyer", vec!["Bala"]),
        ("q=asha%20rao", vec!["Asha"]),
        ("q=98765", vec!["Asha"]),
        ("q=%2B44%20207%2011", vec!["Bala"]),
        ("q=meera", vec!["Asha", "Bala"]),
        ("stage=applied", vec![]),
        ("stage=enquiry,nonsense", vec!["Asha", "Bala"]),
        ("stage=nonsense", vec!["Asha", "Bala"]),
        ("sort=-name", vec!["Bala", "Asha"]),
        ("sort=source", vec!["Bala", "Asha"]),
        ("limit=1&offset=1", vec!["Bala"]),
    ] {
        let reply = w.get(&format!("/v1/admissions?{query}"), &f.desk).await;
        assert_eq!(names(&reply), expected, "{query}: {:?}", reply.body);
    }
    for (query, sentence) in [
        ("limit=0", "limit must not be less than 1"),
        ("limit=2.5", "The page size must be a whole number."),
        (
            "stage=aaaaaaaaaaaaaaaaaaaaa",
            "stage must be shorter than or equal to 20 characters",
        ),
        (
            "q=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "Search for at most 80 characters.",
        ),
    ] {
        let reply = w.get(&format!("/v1/admissions?{query}"), &f.desk).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{query}"
        );
    }
    let board = w.get("/v1/admissions/board?q=asha", &f.desk).await;
    assert_eq!(board.status, StatusCode::OK);
    assert_eq!(board.body["enquiry"]["total"], 1);
    assert_eq!(board.body["enquiry"]["applicants"][0]["id"], asha);
    assert_eq!(board.body["applied"]["total"], 0);
    assert_eq!(board.body.as_object().unwrap().len(), 7);
}

async fn changing(f: &Fx) {
    let w = &f.world;
    let id = f.enquire("Asha").await;
    let path = format!("/v1/admissions/{id}");
    let changed = w
        .patch(
            &path,
            &f.desk,
            &json!({"lastName": "Iyer", "campaign": "Open day", "source": "campaign"}),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    assert_eq!(changed.body["applicant"]["lastName"], "Iyer");
    assert_eq!(changed.body["applicant"]["source"], "campaign");
    let said_so: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'applicant.updated'",
    )
    .bind(&id)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(said_so, "updated 3 details: name, source and campaign");
    let nothing = w.patch(&path, &f.desk, &json!({"lastName": "Iyer"})).await;
    assert_eq!(nothing.status, StatusCode::OK);
    assert_eq!(
        w.count(&format!(
            "select count(*) from record_activity where target_id = '{id}' and kind = 'applicant.updated'"
        ))
        .await,
        1,
        "a change that changes nothing says nothing"
    );
    let cleared = w
        .patch(
            &path,
            &f.desk,
            &json!({"phone": null, "classId": null, "firstName": "Asha"}),
        )
        .await;
    assert_eq!(cleared.body["applicant"]["phone"], "");
    assert_eq!(cleared.body["applicant"]["classId"], Value::Null);
    let nameless = w.patch(&path, &f.desk, &json!({"firstName": null})).await;
    assert_eq!(said(&nameless), "The applicant needs a name.");
    // An empty string for the owner or the group means "not given", so it changes nothing.
    let blank = w
        .patch(&path, &f.desk, &json!({"classId": "", "ownerId": ""}))
        .await;
    assert_eq!(blank.status, StatusCode::OK);
    let owned = w
        .patch(&path, &f.desk, &json!({"ownerId": f.desk_member.clone()}))
        .await;
    assert_eq!(
        owned.status,
        StatusCode::BAD_REQUEST,
        "a membership id is not a uuid here"
    );
    assert_eq!(
        w.patch(
            &format!("/v1/admissions/{NOBODY}"),
            &f.desk,
            &json!({"campaign": "x"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn papers(f: &Fx) {
    let w = &f.world;
    let id = f.enquire("Asha").await;
    let path = format!("/v1/admissions/{id}/papers");
    let missing = w.post(&path, &f.desk, &json!({"name": " "})).await;
    assert_eq!(said(&missing), "Name the document.");
    let added = w
        .post(&path, &f.desk, &json!({"name": "  Birth   certificate "}))
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{:?}", added.body);
    assert_eq!(
        added.body["applicant"]["documents"][0]["name"],
        "Birth certificate"
    );
    assert_eq!(
        added.body["applicant"]["documents"][0]["status"],
        "required"
    );
    let again = w
        .post(&path, &f.desk, &json!({"name": "BIRTH certificate"}))
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (
            StatusCode::CONFLICT,
            "BIRTH certificate is already on the list."
        )
    );
    let paper = added.body["applicant"]["documents"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let marked = w
        .patch(
            &format!("{path}/{paper}"),
            &f.desk,
            &json!({"status": "verified"}),
        )
        .await;
    assert_eq!(
        marked.body["applicant"]["papers"],
        json!({"total": 1, "verified": 1})
    );
    let bad = w
        .patch(
            &format!("{path}/{paper}"),
            &f.desk,
            &json!({"status": "lost"}),
        )
        .await;
    assert_eq!(said(&bad), "Choose the state of the document.");
    let strange = w
        .patch(
            &format!("{path}/{NOBODY}"),
            &f.desk,
            &json!({"status": "verified"}),
        )
        .await;
    assert_eq!(
        (strange.status, said(&strange)),
        (StatusCode::NOT_FOUND, "That paper was not found.")
    );
    let line: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'applicant.paper'",
    )
    .bind(&id)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(line, "marked Birth certificate as verified");
    assert_eq!(
        w.delete(&format!("{path}/{NOBODY}"), &f.desk).await.status,
        StatusCode::NOT_FOUND
    );
    let gone = w.delete(&format!("{path}/{paper}"), &f.desk).await;
    assert_eq!(gone.body["applicant"]["documents"], json!([]));
}

async fn the_road(f: &Fx) {
    let w = &f.world;
    let id = f.enquire("Asha").await;
    let bare = w
        .post("/v1/admissions", &f.desk, &json!({"firstName": "Bare"}))
        .await
        .body["applicant"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for (body, sentence) in [
        (
            json!({}),
            "to must be shorter than or equal to 20 characters",
        ),
        (json!({"to": "somewhere"}), "Choose a stage to move to."),
        (
            json!({"to": "enrolled"}),
            "Enrol them to make them {a person}; it cannot be set by hand.",
        ),
        (json!({"to": "enquiry"}), "They are already at that stage."),
        (
            json!({"to": "offered"}),
            "An application cannot go from enquiry to offered.",
        ),
        (json!({"to": "declined"}), "Say why the place is declined."),
        (
            json!({"to": "withdrawn", "reason": "  "}),
            "Say why they are withdrawing.",
        ),
    ] {
        let reply = f.mv(&id, body.clone()).await;
        assert_eq!(said(&reply), sentence, "{body}");
        assert!(reply.status == StatusCode::CONFLICT || reply.status == StatusCode::BAD_REQUEST);
    }
    let unreachable = f.mv(&bare, json!({"to": "applied"})).await;
    assert_eq!(
        (unreachable.status, said(&unreachable)),
        (
            StatusCode::CONFLICT,
            "Add a phone number or an email address, so the family can be reached."
        )
    );
    w.patch(
        &format!("/v1/admissions/{bare}"),
        &f.desk,
        &json!({"phone": "98765 43210"}),
    )
    .await;
    assert_eq!(
        said(&f.mv(&bare, json!({"to": "applied"})).await),
        "Choose what they are applying for."
    );

    let applied = f.mv(&id, json!({"to": "applied"})).await;
    assert_eq!(applied.status, StatusCode::OK, "{:?}", applied.body);
    let a = &applied.body["applicant"];
    assert_eq!(a["stage"], "applied");
    assert_eq!(
        a["nextStages"],
        json!(["offered", "enquiry", "declined", "withdrawn"])
    );
    assert_eq!(
        a["documents"].as_array().unwrap().len(),
        5,
        "a school asks for five papers"
    );
    assert!(a["appliedOn"].is_string());
    let moved: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'applicant.moved'",
    )
    .bind(&id)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(moved, "moved them from Enquiry to Applied");

    // An offer needs a section of the group they applied for, and every paper checked.
    let no_section = f.mv(&id, json!({"to": "offered"})).await;
    assert_eq!(
        said(&no_section),
        "Choose the {section} to offer a place in."
    );
    let unchecked = f
        .mv(&id, json!({"to": "offered", "sectionId": f.section}))
        .await;
    assert_eq!(said(&unchecked), "5 of 5 papers are still to be checked.");
    for paper in a["documents"].as_array().unwrap() {
        w.patch(
            &format!(
                "/v1/admissions/{id}/papers/{}",
                paper["id"].as_str().unwrap()
            ),
            &f.desk,
            &json!({"status": "verified"}),
        )
        .await;
    }
    let wrong = f
        .mv(&id, json!({"to": "offered", "sectionId": NOBODY}))
        .await;
    assert_eq!(
        (wrong.status, said(&wrong)),
        (
            StatusCode::BAD_REQUEST,
            "Choose {a section} of the {group} they applied for."
        )
    );
    let seats = w.get(&format!("/v1/admissions/{id}/seats"), &f.desk).await;
    assert_eq!(
        seats.body["seats"],
        json!([{"id": f.section, "name": "A", "capacity": 2, "students": 0, "offers": 0, "left": 2}])
    );
    let offered = f
        .mv(
            &id,
            json!({"to": "offered", "sectionId": f.section, "reason": "  welcome "}),
        )
        .await;
    assert_eq!(offered.status, StatusCode::OK, "{:?}", offered.body);
    assert_eq!(offered.body["applicant"]["offerSectionName"], "A");
    let line: String = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'applicant.moved' order by created_at desc limit 1",
    )
    .bind(&id)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        line,
        "moved them from Applied to Offered ({section} A): welcome"
    );
    // Changing the group while an offer stands would void it.
    let class2 = "00000000-0000-4000-8000-00000000c002";
    sqlx::query("insert into school_class (id, workspace_id, name) values ($1, $2, 'Class 6')")
        .bind(class2)
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let blocked = w
        .patch(
            &format!("/v1/admissions/{id}"),
            &f.desk,
            &json!({"classId": class2}),
        )
        .await;
    assert_eq!(
        (blocked.status, said(&blocked)),
        (
            StatusCode::CONFLICT,
            "An offer has been made for the group they applied for. Take the offer back first."
        )
    );
    // A step back takes the offer back and frees the seat; declining gives the seat back too.
    let back = f.mv(&id, json!({"to": "applied"})).await;
    assert_eq!(back.body["applicant"]["offerSectionId"], Value::Null);
    assert_eq!(back.body["applicant"]["offeredOn"], Value::Null);
    f.mv(&id, json!({"to": "offered", "sectionId": f.section}))
        .await;
    let declined = f
        .mv(&id, json!({"to": "declined", "reason": "Too far"}))
        .await;
    assert_eq!(declined.body["applicant"]["closedReason"], "Too far");
    assert_eq!(declined.body["applicant"]["offerSectionId"], Value::Null);
    let reopened = f.mv(&id, json!({"to": "applied"})).await;
    assert_eq!(reopened.body["applicant"]["closedReason"], "");
    assert_eq!(f.stage_of(&id).await, "applied");
    let missing = f.mv(NOBODY, json!({"to": "applied"})).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

async fn the_last_seat(f: &Fx) {
    let w = &f.world;
    let mut ids = Vec::new();
    for name in ["One", "Two", "Three"] {
        let id = f.enquire(name).await;
        let applied = f.mv(&id, json!({"to": "applied"})).await;
        for paper in applied.body["applicant"]["documents"].as_array().unwrap() {
            w.patch(
                &format!(
                    "/v1/admissions/{id}/papers/{}",
                    paper["id"].as_str().unwrap()
                ),
                &f.desk,
                &json!({"status": "verified"}),
            )
            .await;
        }
        ids.push(id);
    }
    // The section holds two; three offers made at once cannot all take a place.
    sqlx::raw_sql(
        "create function pause_offer() returns trigger language plpgsql as $$ begin perform pg_sleep(0.2); return new; end $$;
         create trigger pause_offer before update on applicant for each row when (new.stage = 'offered') execute function pause_offer();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let replies = support::join_all(3, |i| {
        let id = ids[i].clone();
        async move {
            f.mv(&id, json!({"to": "offered", "sectionId": f.section}))
                .await
        }
    })
    .await;
    let won = replies
        .iter()
        .filter(|r| r.status == StatusCode::OK)
        .count();
    assert_eq!(
        won,
        2,
        "{:?}",
        replies.iter().map(|r| &r.body).collect::<Vec<_>>()
    );
    let full = replies
        .iter()
        .find(|r| r.status == StatusCode::CONFLICT)
        .unwrap();
    assert_eq!(said(full), "{Section} A is full: 2 of 2 places are taken.");
    assert_eq!(
        w.count("select count(*) from applicant where stage = 'offered' and offer_section_id is not null")
            .await,
        2
    );
}

async fn enrolling(f: &Fx) {
    let w = &f.world;
    let id = f.enquire("Asha").await;
    let early = w
        .post(&format!("/v1/admissions/{id}/enroll"), &f.desk, &json!({}))
        .await;
    assert_eq!(
        (early.status, said(&early)),
        (
            StatusCode::CONFLICT,
            "Only an applicant who has accepted a place can be enrolled."
        )
    );
    f.accept(&id).await;
    // Taken numbers refuse the whole enrolment, and nothing of it is left behind.
    sqlx::query("insert into student (id, workspace_id, first_name, admission_number) values ('00000000-0000-4000-8000-0000000000f1', $1, 'Old', 'A-1')")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let taken = w
        .post(
            &format!("/v1/admissions/{id}/enroll"),
            &f.desk,
            &json!({"admissionNumber": " A-1 "}),
        )
        .await;
    assert_eq!(
        (taken.status, said(&taken)),
        (StatusCode::CONFLICT, "{IdNumber} A-1 is already in use.")
    );
    assert_eq!(
        w.count("select count(*) from student where workspace_id = 'w-aaaaaaaa'")
            .await,
        1
    );
    assert_eq!(f.stage_of(&id).await, "accepted");
    // A forced failure after the student and guardian are written undoes everything.
    sqlx::raw_sql(
        "create function stop_enrol() returns trigger language plpgsql as $$ begin raise exception 'stop'; end $$;
         create trigger stop_enrol before update on applicant for each row when (new.stage = 'enrolled') execute function stop_enrol();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let failed = w
        .post(
            &format!("/v1/admissions/{id}/enroll"),
            &f.desk,
            &json!({"admissionNumber": "A-2"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        w.count("select count(*) from student where workspace_id = 'w-aaaaaaaa'")
            .await,
        1
    );
    assert_eq!(w.count("select count(*) from guardian").await, 0);
    assert_eq!(
        w.count("select count(*) from outbox_event where topic = 'student.created'")
            .await,
        0
    );
    sqlx::raw_sql("drop trigger stop_enrol on applicant")
        .execute(&w.owner)
        .await
        .unwrap();

    let done = w
        .post(
            &format!("/v1/admissions/{id}/enroll"),
            &f.desk,
            &json!({"admissionNumber": "A-2"}),
        )
        .await;
    assert_eq!(done.status, StatusCode::OK, "{:?}", done.body);
    let student = done.body["studentId"].as_str().unwrap().to_owned();
    assert_eq!(done.body["applicant"]["stage"], "enrolled");
    assert_eq!(done.body["applicant"]["studentId"], student);
    let row: (String, String, Option<String>, String) = sqlx::query_as(
        "select first_name, class_id, admission_number, section_id from student where id = $1",
    )
    .bind(&student)
    .fetch_one(&w.owner)
    .await
    .map(|(a, b, c, d): (String, String, Option<String>, String)| (a, b, c, d))
    .unwrap();
    assert_eq!(
        row,
        (
            "Asha".to_owned(),
            f.class.clone(),
            Some("A-2".to_owned()),
            f.section.clone()
        )
    );
    let guardian: (String, String, bool, String) = sqlx::query_as(
        "select name, relation, is_primary, email from guardian where student_id = $1",
    )
    .bind(&student)
    .fetch_one(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        guardian,
        (
            "Meera Rao".to_owned(),
            "mother".to_owned(),
            true,
            "meera@example.test".to_owned()
        )
    );
    assert_eq!(
        w.count(&format!("select count(*) from record_activity where target_id = '{student}' and kind = 'student.created'")).await,
        1
    );
    assert_eq!(
        w.count(&format!("select count(*) from outbox_event where topic = 'student.created' and aggregate_id = '{student}'")).await,
        1
    );
    let again = w
        .post(&format!("/v1/admissions/{id}/enroll"), &f.desk, &json!({}))
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "They are already enrolled.")
    );
    let late = w
        .patch(
            &format!("/v1/admissions/{id}"),
            &f.desk,
            &json!({"campaign": "x"}),
        )
        .await;
    assert_eq!(
        (late.status, said(&late)),
        (
            StatusCode::CONFLICT,
            "They are enrolled; change their details on the {person}."
        )
    );
    let ended = f.mv(&id, json!({"to": "withdrawn", "reason": "x"})).await;
    assert_eq!(
        said(&ended),
        "An application cannot go from enrolled to withdrawn."
    );
}

async fn two_enrolments_at_once(f: &Fx) {
    let w = &f.world;
    let id = f.enquire("Asha").await;
    f.accept(&id).await;
    sqlx::raw_sql(
        "create function pause_student() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$;
         create trigger pause_student before insert on student for each row execute function pause_student();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let replies = support::join_all(2, |_| async {
        w.post(&format!("/v1/admissions/{id}/enroll"), &f.desk, &json!({}))
            .await
    })
    .await;
    let statuses: Vec<StatusCode> = replies.iter().map(|r| r.status).collect();
    assert!(
        statuses.contains(&StatusCode::OK) && statuses.contains(&StatusCode::CONFLICT),
        "{statuses:?}"
    );
    assert_eq!(
        w.count("select count(*) from student where workspace_id = 'w-aaaaaaaa'")
            .await,
        1
    );
    assert_eq!(
        w.count("select count(*) from outbox_event where topic = 'student.created'")
            .await,
        1
    );
}

async fn leads(f: &Fx) {
    let w = &f.world;
    let asha = f.enquire("Asha").await;
    let bala = f.enquire("Bala").await;
    sqlx::query("update applicant set owner_id = $2, owner_name = 'Person desk', source = 'website' where id = $1")
        .bind(&asha)
        .bind(&f.desk_member)
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("insert into record_task (id, workspace_id, target_type, target_id, title, due_on) values ('t1', $1, 'applicant', $2, 'Call back', '2020-01-01'), ('t2', $1, 'applicant', $2, 'Later', '2999-01-01')")
        .bind(A)
        .bind(&asha)
        .execute(&w.owner)
        .await
        .unwrap();
    let all = w.get("/v1/leads", &f.desk).await;
    assert_eq!(all.status, StatusCode::OK, "{:?}", all.body);
    assert_eq!(all.body["total"], 2);
    let lead = all.body["leads"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == asha)
        .unwrap();
    assert_eq!(
        lead["nextAction"],
        json!({"id": "t1", "title": "Call back", "dueOn": "2020-01-01", "overdue": true})
    );
    let other = all.body["leads"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == bala)
        .unwrap();
    assert_eq!(other["nextAction"], Value::Null);
    let ids = |q: &str| {
        let q = q.to_owned();
        async move {
            let r = w.get(&format!("/v1/leads?{q}"), &f.desk).await;
            assert_eq!(r.status, StatusCode::OK, "{q}: {:?}", r.body);
            r.body["leads"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| l["id"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(ids("owner=mine").await, [asha.as_str()]);
    assert_eq!(ids("owner=unassigned").await, [bala.as_str()]);
    assert_eq!(ids("source=website").await, [asha.as_str()]);
    assert_eq!(ids("overdue=true").await, [asha.as_str()]);
    assert_eq!(ids("owner=somebody").await.len(), 2);
    assert_eq!(ids("sort=-enquired&limit=1").await.len(), 1);
    let bad = w.get("/v1/leads?overdue=maybe", &f.desk).await;
    assert_eq!(
        said(&bad),
        "overdue must be one of the following values: true, false"
    );

    let found = w
        .get("/v1/leads/matches?phone=98765%2043210", &f.desk)
        .await;
    assert_eq!(found.body["matches"].as_array().unwrap().len(), 2);
    assert_eq!(found.body["matches"][0]["guardianName"], "Meera Rao");
    assert_eq!(
        w.get("/v1/leads/matches?phone=12345", &f.desk).await.body["matches"],
        json!([])
    );
    assert_eq!(
        w.get("/v1/leads/matches?email=MEERA@example.test", &f.desk)
            .await
            .body["matches"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        w.get("/v1/leads/matches", &f.desk).await.body["matches"],
        json!([])
    );

    let path = format!("/v1/leads/{bala}/contact");
    let wrong = w
        .post(&path, &f.desk, &json!({"channel": "carrier pigeon"}))
        .await;
    assert_eq!(said(&wrong), "Choose how the family was reached.");
    let first = w
        .post(
            &path,
            &f.desk,
            &json!({"channel": "phone", "note": " spoke to {mum} "}),
        )
        .await;
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    let day = first.body["applicant"]["contactedOn"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("update applicant set contacted_on = '2020-02-02' where id = $1")
        .bind(&bala)
        .execute(&w.owner)
        .await
        .unwrap();
    let second = w.post(&path, &f.desk, &json!({"channel": "visit"})).await;
    assert_eq!(
        second.body["applicant"]["contactedOn"], "2020-02-02",
        "counted as the first response once"
    );
    assert_ne!(day, "2020-02-02");
    let summaries: Vec<String> = sqlx::query_scalar(
        "select summary from record_activity where target_id = $1 and kind = 'applicant.contacted' order by created_at",
    )
    .bind(&bala)
    .fetch_all(&w.owner)
    .await
    .unwrap();
    assert_eq!(
        summaries,
        ["called the family: spoke to {{mum}}", "visited the family"]
    );
    assert_eq!(
        w.post(
            &format!("/v1/leads/{NOBODY}/contact"),
            &f.desk,
            &json!({"channel": "phone"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn another_institution(f: &Fx) {
    let w = &f.world;
    let id = f.enquire("Asha").await;
    let paper = w
        .post(
            &format!("/v1/admissions/{id}/papers"),
            &f.desk,
            &json!({"name": "Photo"}),
        )
        .await
        .body["applicant"]["documents"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for world in [w, &w.without_rls()] {
        let b = &f.owner_b;
        for (method, path, body) in [
            ("GET", format!("/v1/admissions/{id}"), None),
            ("GET", format!("/v1/admissions/{id}/seats"), None),
            (
                "PATCH",
                format!("/v1/admissions/{id}"),
                Some(json!({"campaign": "x"})),
            ),
            (
                "POST",
                format!("/v1/admissions/{id}/move"),
                Some(json!({"to": "applied"})),
            ),
            (
                "POST",
                format!("/v1/admissions/{id}/enroll"),
                Some(json!({})),
            ),
            (
                "POST",
                format!("/v1/admissions/{id}/papers"),
                Some(json!({"name": "x"})),
            ),
            (
                "PATCH",
                format!("/v1/admissions/{id}/papers/{paper}"),
                Some(json!({"status": "verified"})),
            ),
            (
                "DELETE",
                format!("/v1/admissions/{id}/papers/{paper}"),
                None,
            ),
            (
                "POST",
                format!("/v1/leads/{id}/contact"),
                Some(json!({"channel": "phone"})),
            ),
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
        assert_eq!(world.get("/v1/admissions", b).await.body["total"], 0);
        assert_eq!(world.get("/v1/leads", b).await.body["total"], 0);
        assert_eq!(
            world
                .get("/v1/leads/matches?phone=9876543210", b)
                .await
                .body["matches"],
            json!([])
        );
        assert_eq!(
            world
                .post("/v1/admissions/delete", b, &json!({"ids": [id]}))
                .await
                .body,
            json!({"deleted": 0})
        );
    }
    assert_eq!(
        w.count("select count(*) from applicant").await,
        1,
        "nothing of A's was touched"
    );
    let removed = w
        .post("/v1/admissions/delete", &f.admin, &json!({"ids": [id]}))
        .await;
    assert_eq!(removed.body, json!({"deleted": 1}));
    assert_eq!(w.count("select count(*) from applicant_document").await, 0);
    assert_eq!(
        w.count("select count(*) from record_activity where target_type = 'applicant'")
            .await,
        0
    );
    for (body, sentence) in [
        (json!({}), "Choose at least one."),
        (json!({"ids": []}), "Choose at least one."),
        (json!({"ids": ["nope"]}), "One of those is not a valid id."),
    ] {
        let reply = w.post("/v1/admissions/delete", &f.admin, &body).await;
        assert_eq!(said(&reply), sentence);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn admissions_end_to_end() {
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
    case!(listing);
    case!(changing);
    case!(papers);
    case!(the_road);
    case!(the_last_seat);
    case!(enrolling);
    case!(two_enrolments_at_once);
    case!(leads);
    case!(another_institution);
}
