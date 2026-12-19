//! Certificates end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. Each case repeats something the legacy `certificates.e2e-spec.ts` promises: templates that
//! keep every version of their wording, a certificate filled from the record and numbered per
//! prefix and year, wording frozen at issue, what stops it being issued, revoking and replacing,
//! and the public check by the code printed on it, which shows tampering and never finds a draft.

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
use kit::{A, Fx, Person, calm, fail_inserts, send, slow_writes, uuid};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, join_all};

fn detail(reply: &Reply) -> &str {
    reply.body["detail"].as_str().unwrap_or_default()
}

fn with(mut base: Value, over: Value) -> Value {
    for (key, value) in over.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

async fn post_as(fx: &Fx, path: &str, who: &Person, body: Value) -> Reply {
    fx.world.post(path, &who.cookie, &body).await
}

async fn get_as(fx: &Fx, path: &str, who: &Person) -> Reply {
    fx.world.get(path, &who.cookie).await
}

fn wording() -> Value {
    json!({"title": "Enrolment certificate", "signatoryName": "R. Iyer", "signatoryTitle": "Principal",
           "body": "This is to certify that {{name}}, of {{group}}, is with us for {{purpose}}."})
}

async fn year(fx: &Fx) -> String {
    let today: String = sqlx::query_scalar("select (now() at time zone 'utc')::date::text")
        .fetch_one(&fx.world.owner)
        .await
        .unwrap();
    today[..4].to_owned()
}

/// A template written by an administrator; returns its id.
async fn template(fx: &Fx, name: &str, prefix: &str, over: Value) -> String {
    let body = with(
        with(
            json!({"kind": "enrolment", "name": name, "prefix": prefix}),
            wording(),
        ),
        over,
    );
    let reply = post_as(fx, "/v1/certificate-templates", &fx.admin, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["template"]["id"].as_str().unwrap().to_owned()
}

/// A draft prepared by the front desk; returns the certificate.
async fn prepare(fx: &Fx, template: &str, student: &str, over: Value) -> Value {
    let body = with(json!({"templateId": template, "studentId": student}), over);
    let reply = post_as(fx, "/v1/certificates", &fx.desk, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["certificate"].clone()
}

async fn issue(fx: &Fx, id: &str) -> Reply {
    post_as(
        fx,
        &format!("/v1/certificates/{id}/issue"),
        &fx.admin,
        json!({}),
    )
    .await
}

async fn issued(fx: &Fx, template: &str, student: &str, purpose: &str) -> Value {
    let draft = prepare(fx, template, student, json!({"purpose": purpose})).await;
    let reply = issue(fx, draft["id"].as_str().unwrap()).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["certificate"].clone()
}

fn id_of(certificate: &Value) -> String {
    certificate["id"].as_str().unwrap().to_owned()
}

async fn check(fx: &Fx, code: &str) -> Reply {
    fx.world
        .call(
            "GET",
            &format!("/v1/certificate-checks/{code}"),
            None,
            &[],
            None,
        )
        .await
}

async fn templates_keep_every_version_of_their_wording(fx: &Fx) {
    let id = template(fx, "Versions", "VER", json!({})).await;
    let path = format!("/v1/certificate-templates/{id}");
    let created = get_as(fx, &path, &fx.admin).await;
    assert_eq!(
        (
            created.body["template"]["current"]["version"].clone(),
            created.body["template"]["issuedCount"].clone(),
            created.body["template"]["archived"].clone()
        ),
        (json!(1), json!(0), json!(false))
    );
    async fn change(fx: &Fx, path: &str, over: Value) -> Reply {
        fx.world
            .patch(
                path,
                &fx.admin.cookie,
                &with(
                    with(json!({"name": "Versions", "prefix": "VER"}), wording()),
                    over,
                ),
            )
            .await
    }
    let renamed = change(fx, &path, json!({"name": "Bonafide", "prefix": "BON"})).await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.body);
    assert_eq!(
        (
            renamed.body["template"]["name"].clone(),
            renamed.body["template"]["prefix"].clone(),
            renamed.body["template"]["versions"]
                .as_array()
                .unwrap()
                .len()
        ),
        (json!("Bonafide"), json!("BON"), 1),
        "a rename adds no version"
    );
    let reworded = change(
        fx,
        &path,
        json!({"name": "Bonafide", "prefix": "BON", "body": "{{name}} is enrolled in {{group}}."}),
    )
    .await;
    assert_eq!(reworded.body["template"]["current"]["version"], json!(2));
    let versions: Vec<i64> = reworded.body["template"]["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["version"].as_i64().unwrap())
        .collect();
    assert_eq!(versions, [2, 1], "newest first");
    assert_eq!(
        reworded.body["template"]["versions"][1]["body"],
        wording()["body"]
    );
    assert_eq!(
        reworded.body["template"]["versions"][0]["createdByName"],
        json!("Person admin")
    );
    let same = change(fx, &path, json!({"name": "Bonafide", "prefix": "BON", "body": "  {{name}} is enrolled in {{group}}.  "})).await;
    assert_eq!(
        same.body["template"]["current"]["version"],
        json!(2),
        "the same wording, trimmed, is not a new version"
    );
    let signer = change(fx, &path, json!({"name": "Bonafide", "prefix": "BON", "body": "{{name}} is enrolled in {{group}}.", "signatoryTitle": "Head"})).await;
    assert_eq!(
        signer.body["template"]["current"]["version"],
        json!(3),
        "who signs is part of the wording"
    );
}

async fn wording_must_use_real_fields_and_name_the_person(fx: &Fx) {
    let make = |over: Value| {
        let body = with(
            with(
                json!({"kind": "letter", "name": "Refusals", "prefix": "LTR"}),
                wording(),
            ),
            over,
        );
        async move { post_as(fx, "/v1/certificate-templates", &fx.admin, body).await }
    };
    let typo = make(json!({"body": "{{name}} of {{gruop}}"})).await;
    assert_eq!(typo.status, StatusCode::BAD_REQUEST);
    assert!(
        detail(&typo).contains("{{{{gruop}}}}")
            && detail(&typo).ends_with("is not a field a certificate can use."),
        "{}",
        detail(&typo)
    );
    let two = make(json!({"body": "{{name}} {{gruop}} {{typo}} {{typo}}"})).await;
    assert!(
        detail(&two).starts_with("{{{{gruop}}}}, {{{{typo}}}} are not fields"),
        "{}",
        detail(&two)
    );
    let nameless = make(json!({"body": "Hello."})).await;
    assert_eq!(
        (nameless.status, detail(&nameless)),
        (
            StatusCode::BAD_REQUEST,
            "The wording must name the person, with {{{{name}}}}."
        )
    );
    assert_eq!(
        detail(&make(json!({"title": "   "})).await),
        "Give the certificate a heading."
    );
    assert_eq!(
        detail(&make(json!({"body": "   "})).await),
        "Write the wording of the certificate."
    );
    assert_eq!(
        detail(&make(json!({"name": "   "})).await),
        "Give the template a name."
    );
    assert_eq!(
        detail(&make(json!({"prefix": "lower"})).await),
        "Use one to eight capital letters or digits."
    );
    assert_eq!(
        detail(&make(json!({"kind": "diploma"})).await),
        "Choose the kind of certificate."
    );
    assert_eq!(
        detail(&make(json!({"title": "x".repeat(121)})).await),
        "Keep the heading under 120 characters."
    );
    let first = make(json!({})).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let twice = make(json!({})).await;
    assert_eq!(
        (twice.status, twice.code(), detail(&twice)),
        (
            StatusCode::CONFLICT,
            "name-taken",
            "Another template already has that name."
        )
    );
    assert_eq!(
        fx.world
            .count("select count(*) from certificate_template where name = 'Refusals'")
            .await,
        1
    );
    assert_eq!(fx.world.count("select count(*) from certificate_template_version v join certificate_template t on t.id = v.template_id where t.name = 'Refusals'").await, 1, "the refused one left no version behind");
    // The same name in another institution is fine.
    let elsewhere = post_as(
        fx,
        "/v1/certificate-templates",
        &fx.owner_b,
        with(
            json!({"kind": "letter", "name": "Refusals", "prefix": "LTR"}),
            wording(),
        ),
    )
    .await;
    assert_eq!(elsewhere.status, StatusCode::CREATED);
}

async fn archived_templates_are_listed_only_when_asked(fx: &Fx) {
    let keep = template(fx, "Kept in use", "KEP", json!({})).await;
    let gone = template(fx, "Archived one", "ARC", json!({})).await;
    async fn archive(fx: &Fx, id: &str, archived: Value) -> Reply {
        post_as(
            fx,
            &format!("/v1/certificate-templates/{id}/archive"),
            &fx.admin,
            json!({"archived": archived}),
        )
        .await
    }
    let done = archive(fx, &gone, json!(true)).await;
    assert_eq!(
        (done.status, done.body["template"]["archived"].clone()),
        (StatusCode::OK, json!(true))
    );
    let ids = |reply: Reply| -> Vec<String> {
        reply.body["templates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["id"].as_str().unwrap().to_owned())
            .collect()
    };
    let in_use = ids(get_as(fx, "/v1/certificate-templates", &fx.desk).await);
    assert!(in_use.contains(&keep) && !in_use.contains(&gone));
    let every = ids(get_as(fx, "/v1/certificate-templates?archived=1", &fx.desk).await);
    assert!(every.contains(&keep) && every.contains(&gone));
    let draft = post_as(
        fx,
        "/v1/certificates",
        &fx.desk,
        json!({"templateId": gone, "studentId": fx.asha}),
    )
    .await;
    assert_eq!(
        (draft.status, detail(&draft)),
        (
            StatusCode::BAD_REQUEST,
            "That template is archived. Choose one in use."
        )
    );
    assert_eq!(
        archive(fx, &gone, json!(false)).await.body["template"]["archived"],
        json!(false)
    );
    assert_eq!(
        post_as(
            fx,
            "/v1/certificates",
            &fx.desk,
            json!({"templateId": gone, "studentId": fx.asha})
        )
        .await
        .status,
        StatusCode::CREATED
    );
    assert_eq!(
        archive(fx, &gone, json!("yes")).await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        archive(fx, &uuid(8, 8), json!(true)).await.status,
        StatusCode::NOT_FOUND
    );
    // An archived template cannot be issued from, even by a draft prepared before.
    let old = prepare(fx, &keep, &fx.asha, json!({"purpose": "a bank"})).await;
    archive(fx, &keep, json!(true)).await;
    let refused = issue(fx, &id_of(&old)).await;
    assert_eq!(
        (refused.status, refused.code(), detail(&refused)),
        (
            StatusCode::CONFLICT,
            "template-archived",
            "Its template was archived. Prepare it again from a template in use."
        )
    );
    archive(fx, &keep, json!(false)).await;
}

async fn issuing_fills_the_wording_and_numbers_per_prefix_and_year(fx: &Fx) {
    let enrol = template(fx, "Enrolment", "ENR", json!({})).await;
    let draft = prepare(
        fx,
        &enrol,
        &fx.asha,
        json!({"purpose": "a passport application"}),
    )
    .await;
    assert_eq!(
        (
            draft["status"].clone(),
            draft["number"].clone(),
            draft["missing"].clone(),
            draft["verification"].clone()
        ),
        (json!("draft"), Value::Null, json!([]), Value::Null)
    );
    assert_eq!(
        draft["body"],
        json!(
            "This is to certify that Asha Rao, of Class A, is with us for a passport application."
        )
    );
    assert_eq!(
        draft["can"],
        json!({"edit": true, "issue": false, "revoke": false, "reissue": false, "discard": false})
    );
    assert_eq!(
        draft["student"],
        json!({"id": fx.asha, "name": "Asha Rao", "className": "Class A"})
    );
    assert_eq!(draft["preparedByName"], json!("Person desk"));
    let as_admin = get_as(
        fx,
        &format!("/v1/certificates/{}", id_of(&draft)),
        &fx.admin,
    )
    .await;
    assert_eq!(
        as_admin.body["certificate"]["can"],
        json!({"edit": true, "issue": true, "revoke": false, "reissue": false, "discard": true})
    );

    let first = issue(fx, &id_of(&draft)).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    let year = year(fx).await;
    let c = &first.body["certificate"];
    assert_eq!(
        (
            c["status"].clone(),
            c["number"].clone(),
            c["issuedByName"].clone()
        ),
        (
            json!("issued"),
            json!(format!("ENR-{year}-0001")),
            json!("Person admin")
        )
    );
    assert_eq!(
        (c["signatory"].clone(), c["template"]["version"].clone()),
        (json!({"name": "R. Iyer", "title": "Principal"}), json!(1))
    );
    let code = c["verification"]["code"].as_str().unwrap();
    assert_eq!(code.len(), 19, "16 characters in groups of four");
    assert_eq!(
        c["verification"]["url"],
        json!(format!("http://localhost:3000/verify-certificate/{code}"))
    );
    assert_eq!(c["verification"]["fingerprint"].as_str().unwrap().len(), 19);
    assert_eq!(
        (
            c["missing"].clone(),
            c["issuedOn"].as_str().unwrap().len(),
            c["can"]["revoke"].clone(),
            c["can"]["reissue"].clone()
        ),
        (json!([]), 10, json!(true), json!(true))
    );

    let second = issued(fx, &enrol, &fx.asha, "a bank").await;
    let bonafide = template(fx, "Second prefix", "BON", json!({})).await;
    let third = issued(fx, &bonafide, &fx.asha, "a bank").await;
    assert_eq!(
        (second["number"].clone(), third["number"].clone()),
        (
            json!(format!("ENR-{year}-0002")),
            json!(format!("BON-{year}-0001"))
        )
    );
    let again = issue(fx, &id_of(c)).await;
    assert_eq!(
        (again.status, again.code(), detail(&again)),
        (
            StatusCode::CONFLICT,
            "already-issued",
            "This certificate is already issued."
        )
    );
    let change = fx
        .world
        .patch(
            &format!("/v1/certificates/{}", id_of(c)),
            &fx.desk.cookie,
            &json!({"purpose": "changed"}),
        )
        .await;
    assert_eq!(
        (change.status, detail(&change)),
        (
            StatusCode::CONFLICT,
            "This certificate is issued, so it cannot be changed. Revoke it or issue a replacement."
        )
    );
    let discard = fx
        .world
        .delete(&format!("/v1/certificates/{}", id_of(c)), &fx.admin.cookie)
        .await;
    assert_eq!(discard.status, StatusCode::CONFLICT);
    let summary: String = sqlx::query_scalar("select summary from record_activity where target_id = $1 and kind = 'certificate.issued' order by created_at limit 1").bind(&fx.asha).fetch_one(&fx.world.owner).await.unwrap();
    assert_eq!(
        summary,
        format!("issued Enrolment certificate ENR-{year}-0001")
    );
    let issued_count = get_as(fx, &format!("/v1/certificate-templates/{enrol}"), &fx.admin).await;
    assert_eq!(issued_count.body["template"]["issuedCount"], json!(2));
}

async fn wording_is_frozen_when_it_is_issued(fx: &Fx) {
    let id = template(fx, "Frozen", "FRZ", json!({})).await;
    let done = issued(fx, &id, &fx.asha, "a visa").await;
    fx.world
        .patch(
            &format!("/v1/certificate-templates/{id}"),
            &fx.admin.cookie,
            &with(
                json!({"name": "Frozen", "prefix": "FRZ"}),
                with(
                    wording(),
                    json!({"body": "{{name}} is a different wording."}),
                ),
            ),
        )
        .await;
    sqlx::query("update student set first_name = 'Renamed' where id = $1")
        .bind(&fx.asha)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let reread = get_as(fx, &format!("/v1/certificates/{}", id_of(&done)), &fx.admin)
        .await
        .body["certificate"]
        .clone();
    sqlx::query("update student set first_name = 'Asha' where id = $1")
        .bind(&fx.asha)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(
        (
            reread["body"].clone(),
            reread["student"]["name"].clone(),
            reread["template"]["version"].clone()
        ),
        (done["body"].clone(), json!("Asha Rao"), json!(1))
    );
}

async fn it_is_refused_while_the_record_lacks_what_the_wording_needs(fx: &Fx) {
    let id = template(fx, "Transfer", "TC", json!({"kind": "transfer", "body": "{{name}}, born on {{dateOfBirth}}, leaves for {{purpose}}."})).await;
    let draft = prepare(fx, &id, &fx.asha, json!({})).await;
    assert_eq!(draft["missing"], json!(["dateOfBirth", "purpose"]));
    let refused = issue(fx, &id_of(&draft)).await;
    assert_eq!(
        (refused.status, detail(&refused)),
        (
            StatusCode::BAD_REQUEST,
            "It cannot be issued without the date of birth and purpose or reason. Add them first."
        )
    );
    assert_eq!(
        fx.world
            .count("select count(*) from certificate_counter where prefix = 'TC'")
            .await,
        0,
        "no number was burnt"
    );
    sqlx::query("update student set date_of_birth = '2014-05-01' where id = $1")
        .bind(&fx.asha)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let one = issue(fx, &id_of(&draft)).await;
    assert_eq!(
        detail(&one),
        "It cannot be issued without the purpose or reason. Add it first."
    );
    let patched = fx
        .world
        .patch(
            &format!("/v1/certificates/{}", id_of(&draft)),
            &fx.desk.cookie,
            &json!({"purpose": "  another city  "}),
        )
        .await;
    assert_eq!(
        (
            patched.status,
            patched.body["certificate"]["purpose"].clone()
        ),
        (StatusCode::OK, json!("another city"))
    );
    let done = issue(fx, &id_of(&draft)).await;
    assert_eq!(
        done.body["certificate"]["body"],
        json!("Asha Rao, born on 1 May 2014, leaves for another city.")
    );
    assert_eq!(
        done.body["certificate"]["number"],
        json!(format!("TC-{}-0001", year(fx).await))
    );
    sqlx::query("update student set date_of_birth = null where id = $1")
        .bind(&fx.asha)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    // A field the wording only mentions as optional never stops it.
    let remarks = template(
        fx,
        "Remarks",
        "RMK",
        json!({"body": "{{name}}.\n\n{{remarks}}"}),
    )
    .await;
    let plain = issued(fx, &remarks, &fx.asha, "").await;
    assert_eq!(plain["body"], json!("Asha Rao."));
    let gone = issue(fx, &uuid(8, 8)).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

async fn a_request_is_answered_when_its_certificate_is_issued(fx: &Fx) {
    let id = template(fx, "For requests", "REQ", json!({})).await;
    let request = |n: u32, kind: &str, status: &str, student: Option<&str>| {
        let (kind, status, student) = (
            kind.to_owned(),
            status.to_owned(),
            student.map(str::to_owned),
        );
        async move {
            let rid = uuid(6, n);
            sqlx::query("insert into service_request (id, workspace_id, number, type, subject, status, student_id, raised_by_kind, raised_by_name, due_on) values ($1, $2, $3, $4, 'Bonafide', $5, $6, 'staff', 'Desk', '2099-01-01')")
                .bind(&rid).bind(A).bind(i32::try_from(n).unwrap()).bind(kind).bind(status).bind(student)
                .execute(&fx.world.owner).await.unwrap();
            rid
        }
    };
    let wrong_type = request(1, "other", "open", None).await;
    let closed = request(2, "certificate", "resolved", None).await;
    let other_child = request(3, "certificate", "open", Some(&fx.bala)).await;
    let asked = request(4, "certificate", "open", Some(&fx.asha)).await;
    let attempt = |request: String| {
        let body = json!({"templateId": id, "studentId": fx.asha, "requestId": request, "purpose": "a passport"});
        async move { post_as(fx, "/v1/certificates", &fx.desk, body).await }
    };
    for (request, said) in [
        (wrong_type, "That request is not for a certificate."),
        (closed, "That request is already closed."),
        (other_child, "That request is about another {person}."),
        (uuid(6, 99), "That request was not found."),
    ] {
        let reply = attempt(request).await;
        assert_eq!(
            (reply.status, detail(&reply)),
            (StatusCode::BAD_REQUEST, said)
        );
    }
    let draft = attempt(asked.clone()).await;
    assert_eq!(draft.status, StatusCode::CREATED, "{}", draft.body);
    assert_eq!(
        draft.body["certificate"]["request"],
        json!({"id": asked, "number": 4})
    );
    let done = issue(fx, &id_of(&draft.body["certificate"])).await;
    let number = done.body["certificate"]["number"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, note, by): (String, String, String) = sqlx::query_as(
        "select status, decision_note, decided_by_name from service_request where id = $1",
    )
    .bind(&asked)
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        (status, note, by),
        (
            "resolved".into(),
            format!("Issued as {number}."),
            "Person admin".into()
        )
    );
    let line: (String, String, String) = sqlx::query_as(
        "select kind, body, author_name from service_request_update where request_id = $1",
    )
    .bind(&asked)
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!(
        line,
        (
            "status".into(),
            format!("Resolved: Issued as {number}."),
            "Person admin".into()
        )
    );
    // A request already closed meanwhile is left alone.
    let second = request(5, "certificate", "open", Some(&fx.asha)).await;
    let draft = attempt(second.clone()).await;
    sqlx::query("update service_request set status = 'declined' where id = $1")
        .bind(&second)
        .execute(&fx.world.owner)
        .await
        .unwrap();
    issue(fx, &id_of(&draft.body["certificate"])).await;
    let status: String = sqlx::query_scalar("select status from service_request where id = $1")
        .bind(&second)
        .fetch_one(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(status, "declined");
}

async fn another_institution_finds_nothing(fx: &Fx) {
    let id = template(fx, "Tenancy", "TEN", json!({})).await;
    let draft = prepare(fx, &id, &fx.asha, json!({"purpose": "a bank"})).await;
    let done = issued(fx, &id, &fx.asha, "a bank").await;
    for world in [&fx.world, &fx.world.without_rls()] {
        for (method, path) in [
            ("GET", format!("/v1/certificates/{}", id_of(&draft))),
            ("GET", format!("/v1/certificates/{}/paper", id_of(&draft))),
            ("PATCH", format!("/v1/certificates/{}", id_of(&draft))),
            ("DELETE", format!("/v1/certificates/{}", id_of(&draft))),
            ("POST", format!("/v1/certificates/{}/issue", id_of(&draft))),
            ("POST", format!("/v1/certificates/{}/revoke", id_of(&done))),
            ("POST", format!("/v1/certificates/{}/reissue", id_of(&done))),
            ("GET", format!("/v1/certificate-templates/{id}")),
            ("PATCH", format!("/v1/certificate-templates/{id}")),
            ("POST", format!("/v1/certificate-templates/{id}/archive")),
        ] {
            let body = if path.contains("templates") {
                with(
                    json!({"name": "Hijacked", "prefix": "HI", "archived": true}),
                    wording(),
                )
            } else {
                json!({"reason": "x", "purpose": "x"})
            };
            let reply = send(world, method, &path, &fx.owner_b.cookie, &body).await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{method} {path}: {}",
                reply.body
            );
        }
        let list = world.get("/v1/certificates", &fx.owner_b.cookie).await;
        assert_eq!(list.body["total"], json!(0));
        let templates = world
            .get("/v1/certificate-templates?archived=1", &fx.owner_b.cookie)
            .await;
        assert!(
            templates.body["templates"]
                .as_array()
                .unwrap()
                .iter()
                .all(|t| t["id"] != json!(id))
        );
    }
    let theirs = post_as(
        fx,
        "/v1/certificates",
        &fx.owner_b,
        json!({"templateId": id, "studentId": fx.chitra}),
    )
    .await;
    assert_eq!(
        (theirs.status, detail(&theirs)),
        (StatusCode::BAD_REQUEST, "That template was not found.")
    );
    let foreign = post_as(
        fx,
        "/v1/certificates",
        &fx.desk,
        json!({"templateId": id, "studentId": fx.chitra}),
    )
    .await;
    assert_eq!(
        (foreign.status, detail(&foreign)),
        (StatusCode::BAD_REQUEST, "That {person} was not found.")
    );
    assert_eq!(
        get_as(
            fx,
            &format!("/v1/certificates/{}", id_of(&draft)),
            &fx.admin
        )
        .await
        .body["certificate"]["purpose"],
        json!("a bank"),
        "nothing changed"
    );
}

async fn revoking_says_why_and_the_check_says_so(fx: &Fx) {
    let id = template(fx, "Revoking", "REV", json!({})).await;
    let done = issued(fx, &id, &fx.asha, "a bank").await;
    let path = format!("/v1/certificates/{}/revoke", id_of(&done));
    let blank = post_as(fx, &path, &fx.admin, json!({"reason": "  "})).await;
    assert_eq!(
        (blank.status, detail(&blank)),
        (
            StatusCode::BAD_REQUEST,
            "Say why it is revoked. It stays on the record beside the certificate."
        )
    );
    assert_eq!(
        detail(&post_as(fx, &path, &fx.admin, json!({"reason": "x".repeat(501)})).await),
        "Keep the reason under 500 characters."
    );
    assert_eq!(
        post_as(fx, &path, &fx.desk, json!({"reason": "x"}))
            .await
            .status,
        StatusCode::FORBIDDEN,
        "revoking signs for the institution"
    );
    let revoked = post_as(
        fx,
        &path,
        &fx.admin,
        json!({"reason": "  Issued in error  "}),
    )
    .await;
    assert_eq!(revoked.status, StatusCode::OK, "{}", revoked.body);
    let c = &revoked.body["certificate"];
    assert_eq!(
        (
            c["status"].clone(),
            c["revokeReason"].clone(),
            c["revokedByName"].clone()
        ),
        (
            json!("revoked"),
            json!("Issued in error"),
            json!("Person admin")
        )
    );
    assert_eq!(
        (c["can"]["revoke"].clone(), c["can"]["reissue"].clone()),
        (json!(false), json!(false))
    );
    let again = post_as(fx, &path, &fx.admin, json!({"reason": "Again"})).await;
    assert_eq!(
        (again.status, again.code(), detail(&again)),
        (
            StatusCode::CONFLICT,
            "already-revoked",
            "This certificate is already revoked."
        )
    );
    let draft = prepare(fx, &id, &fx.asha, json!({})).await;
    let refused = post_as(
        fx,
        &format!("/v1/certificates/{}/revoke", id_of(&draft)),
        &fx.admin,
        json!({"reason": "x"}),
    )
    .await;
    assert_eq!(
        (refused.status, detail(&refused)),
        (StatusCode::CONFLICT, "A draft is discarded, not revoked.")
    );
    let code = done["verification"]["code"].as_str().unwrap();
    let seen = check(fx, code).await;
    assert_eq!(
        (
            seen.status,
            seen.body["check"]["status"].clone(),
            seen.body["check"]["intact"].clone(),
            seen.body["check"]["number"].clone()
        ),
        (
            StatusCode::OK,
            json!("revoked"),
            json!(true),
            done["number"].clone()
        )
    );
    assert!(seen.body["check"]["revokedOn"].is_string());
    let said: String = sqlx::query_scalar("select summary from record_activity where kind = 'certificate.revoked' order by created_at desc limit 1").fetch_one(&fx.world.owner).await.unwrap();
    assert!(
        said.ends_with(": Issued in error")
            && said.starts_with("revoked Enrolment certificate REV-"),
        "{said}"
    );
}

async fn a_replacement_revokes_the_old_one_only_when_it_is_issued(fx: &Fx) {
    let id = template(fx, "Replacing", "RPL", json!({})).await;
    let old = issued(fx, &id, &fx.asha, "a bank").await;
    let again = post_as(
        fx,
        &format!("/v1/certificates/{}/reissue", id_of(&old)),
        &fx.desk,
        json!({}),
    )
    .await;
    assert_eq!(again.status, StatusCode::CREATED, "{}", again.body);
    let replacement = again.body["certificate"].clone();
    assert_eq!(
        (
            replacement["status"].clone(),
            replacement["purpose"].clone(),
            replacement["replaces"].clone()
        ),
        (
            json!("draft"),
            json!("a bank"),
            json!({"id": id_of(&old), "number": old["number"]})
        )
    );
    let twice = post_as(
        fx,
        &format!("/v1/certificates/{}/reissue", id_of(&old)),
        &fx.desk,
        json!({}),
    )
    .await;
    assert_eq!(
        (twice.status, twice.code(), detail(&twice)),
        (
            StatusCode::CONFLICT,
            "already-replaced",
            "This certificate already has a replacement."
        )
    );
    let still = get_as(fx, &format!("/v1/certificates/{}", id_of(&old)), &fx.admin)
        .await
        .body["certificate"]
        .clone();
    assert_eq!(
        (
            still["status"].clone(),
            still["can"]["reissue"].clone(),
            still["replacedBy"]["status"].clone()
        ),
        (json!("issued"), json!(false), json!("draft"))
    );
    let done = issue(fx, &id_of(&replacement)).await.body["certificate"].clone();
    let before = get_as(fx, &format!("/v1/certificates/{}", id_of(&old)), &fx.admin)
        .await
        .body["certificate"]
        .clone();
    assert_eq!(
        (before["status"].clone(), before["revokeReason"].clone()),
        (
            json!("revoked"),
            json!(format!("Replaced by {}", done["number"].as_str().unwrap()))
        )
    );
    assert_eq!(
        before["replacedBy"],
        json!({"id": id_of(&done), "number": done["number"], "status": "issued"})
    );
    let seen = check(fx, old["verification"]["code"].as_str().unwrap()).await;
    assert_eq!(
        (
            seen.body["check"]["status"].clone(),
            seen.body["check"]["replacedBy"].clone()
        ),
        (json!("revoked"), done["number"].clone())
    );
    let summary: String = sqlx::query_scalar("select summary from record_activity where kind = 'certificate.issued' order by created_at desc limit 1").fetch_one(&fx.world.owner).await.unwrap();
    assert!(summary.contains(", replacing RPL-"), "{summary}");
    // Not a draft, not a revoked one, and not for someone whose record is gone.
    let draft = prepare(fx, &id, &fx.asha, json!({})).await;
    let r = post_as(
        fx,
        &format!("/v1/certificates/{}/reissue", id_of(&draft)),
        &fx.desk,
        json!({}),
    )
    .await;
    assert_eq!(
        (r.status, detail(&r)),
        (
            StatusCode::CONFLICT,
            "Only an issued certificate can be replaced."
        )
    );
    let r = post_as(
        fx,
        &format!("/v1/certificates/{}/reissue", id_of(&old)),
        &fx.desk,
        json!({}),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let gone = issued(fx, &id, &fx.bala, "a bank").await;
    sqlx::query("update certificate set student_id = null where id = $1")
        .bind(id_of(&gone))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    let r = post_as(
        fx,
        &format!("/v1/certificates/{}/reissue", id_of(&gone)),
        &fx.desk,
        json!({}),
    )
    .await;
    assert_eq!(
        (r.status, detail(&r)),
        (
            StatusCode::CONFLICT,
            "The {person}'s record was removed, so it cannot be issued again."
        )
    );
}

async fn issuing_and_replacing_hold_up_under_races(fx: &Fx) {
    let id = template(fx, "Racing", "RAC", json!({})).await;
    let draft = prepare(fx, &id, &fx.asha, json!({"purpose": "a bank"})).await;
    let path = format!("/v1/certificates/{}/issue", id_of(&draft));
    slow_writes(&fx.world, "certificate_counter", 0.4).await;
    let twice = join_all(3, |_| post_as(fx, &path, &fx.admin, json!({}))).await;
    calm(&fx.world, "certificate_counter").await;
    let (ok, conflict) = (
        twice.iter().filter(|r| r.status == StatusCode::OK).count(),
        twice
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
    );
    assert_eq!(
        (ok, conflict),
        (1, 2),
        "{:?}",
        twice.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        fx.world
            .count(
                "select count(*) from certificate_counter c where c.prefix = 'RAC' and c.last = 1"
            )
            .await,
        1,
        "it was numbered once"
    );

    let mut ids = Vec::new();
    for n in 0..4 {
        ids.push(id_of(
            &prepare(fx, &id, &fx.asha, json!({"purpose": format!("reason {n}")})).await,
        ));
    }
    let numbers = join_all(4, |n| {
        let path = format!("/v1/certificates/{}/issue", ids[n]);
        async move { post_as(fx, &path, &fx.admin, json!({})).await }
    })
    .await;
    assert!(
        numbers.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        numbers
            .iter()
            .map(|r| (r.status, r.body.clone()))
            .collect::<Vec<_>>()
    );
    let mut given: Vec<String> = numbers
        .iter()
        .map(|r| r.body["certificate"]["number"].as_str().unwrap().to_owned())
        .collect();
    given.sort();
    let year = year(fx).await;
    assert_eq!(
        given,
        (2..=5)
            .map(|n| format!("RAC-{year}-{n:04}"))
            .collect::<Vec<_>>(),
        "distinct numbers with no gap"
    );

    let old = issued(fx, &id, &fx.asha, "a bank").await;
    let path = format!("/v1/certificates/{}/reissue", id_of(&old));
    let replies = join_all(3, |_| post_as(fx, &path, &fx.desk, json!({}))).await;
    let (made, refused) = (
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
    );
    assert_eq!((made, refused), (1, 2), "one replacement, whoever wins");
}

async fn the_public_check_is_open_to_anyone_with_the_code(fx: &Fx) {
    let id = template(fx, "Checking", "CHK", json!({})).await;
    let done = issued(fx, &id, &fx.asha, "a passport").await;
    let code = done["verification"]["code"].as_str().unwrap().to_owned();
    let typed = [
        code.to_lowercase(),
        code.replace('-', ""),
        code.replace('-', " "),
        format!("  {code}  "),
    ];
    for text in typed {
        let reply = check(fx, &text.replace(' ', "%20")).await;
        assert_eq!(reply.status, StatusCode::OK, "{text}: {}", reply.body);
        assert_eq!(
            reply.body["check"],
            json!({
                "status": "issued", "intact": true, "number": done["number"], "title": "Enrolment certificate", "holder": "Asha Rao",
                "institution": "Synthetic w-aaaaaaaa", "issuedOn": done["issuedOn"], "revokedOn": null, "replacedBy": null,
                "fingerprint": done["verification"]["fingerprint"]
            })
        );
        let text = reply.body.to_string();
        assert!(
            !text.contains("passport") && !text.contains(done["body"].as_str().unwrap()),
            "the wording is not given out"
        );
    }
    // The same answer for a code that is not one, that is too long to be one, and one nobody holds.
    let strange: Vec<Reply> = vec![
        check(fx, "0000-0000-0000-0000").await,
        check(fx, "not-a-code").await,
        check(fx, &"7KQ2".repeat(500)).await,
        check(fx, &format!("{}-{}", &code[..9], "0".repeat(70))).await,
    ];
    for reply in &strange {
        assert_eq!(
            (reply.status, reply.code(), detail(reply)),
            (
                StatusCode::NOT_FOUND,
                "not-found",
                "No certificate has that code. Check it against the one printed on the paper."
            )
        );
    }
    let shapes: Vec<Vec<String>> = strange
        .iter()
        .map(|r| r.body.as_object().unwrap().keys().cloned().collect())
        .collect();
    assert!(
        shapes.windows(2).all(|w| w[0] == w[1]),
        "one shape for every refusal"
    );
    // Tampering shows; the wording in the register no longer matches the hash.
    for world in [&fx.world, &fx.world.without_rls()] {
        let reply = world
            .call(
                "GET",
                &format!("/v1/certificate-checks/{code}"),
                None,
                &[],
                None,
            )
            .await;
        assert_eq!(reply.body["check"]["intact"], json!(true));
    }
    sqlx::query("update certificate set body = body || ' And a prize.' where id = $1")
        .bind(id_of(&done))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    assert_eq!(check(fx, &code).await.body["check"]["intact"], json!(false));
    sqlx::query("update certificate set body = replace(body, ' And a prize.', '') where id = $1")
        .bind(id_of(&done))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    // A cookie of any institution changes nothing, and the answer needs none.
    let with_cookie = fx
        .world
        .call(
            "GET",
            &format!("/v1/certificate-checks/{code}"),
            Some(&fx.owner_b.cookie),
            &[],
            None,
        )
        .await;
    assert_eq!(with_cookie.status, StatusCode::OK);
    assert_eq!(
        fx.world
            .call(
                "POST",
                &format!("/v1/certificate-checks/{code}"),
                None,
                &[],
                None
            )
            .await
            .status,
        StatusCode::METHOD_NOT_ALLOWED
    );
    // Never a draft, even one that carries a code.
    let draft = prepare(fx, &id, &fx.asha, json!({})).await;
    sqlx::query("update certificate set verification_code = '7KQ2M9XD0A1B3C4E' where id = $1")
        .bind(id_of(&draft))
        .execute(&fx.world.owner)
        .await
        .unwrap();
    for world in [&fx.world, &fx.world.without_rls()] {
        let reply = world
            .call(
                "GET",
                "/v1/certificate-checks/7KQ2-M9XD-0A1B-3C4E",
                None,
                &[],
                None,
            )
            .await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.body);
    }
    sqlx::query("update certificate set verification_code = null where id = $1")
        .bind(id_of(&draft))
        .execute(&fx.world.owner)
        .await
        .unwrap();
}

async fn the_register_is_listed_counted_and_printed(fx: &Fx) {
    let id = template(fx, "Register", "REG", json!({"kind": "character"})).await;
    let a = issued(fx, &id, &fx.asha, "a bank").await;
    let b = prepare(fx, &id, &fx.bala, json!({})).await;
    let ids = |reply: Reply| -> Vec<String> {
        reply.body["certificates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        ids(get_as(fx, "/v1/certificates?kind=character", &fx.desk).await),
        [id_of(&b), id_of(&a)],
        "newest first"
    );
    assert_eq!(
        ids(get_as(fx, "/v1/certificates?kind=character&status=draft", &fx.desk).await),
        [id_of(&b)]
    );
    assert_eq!(
        ids(get_as(
            fx,
            &format!("/v1/certificates?kind=character&studentId={}", fx.asha),
            &fx.desk
        )
        .await),
        [id_of(&a)]
    );
    assert_eq!(
        ids(get_as(fx, "/v1/certificates?q=bala", &fx.desk).await).first(),
        Some(&id_of(&b)),
        "the holder's name is searched"
    );
    let number = a["number"].as_str().unwrap();
    assert_eq!(
        ids(get_as(
            fx,
            &format!("/v1/certificates?q={}", number.to_lowercase()),
            &fx.desk
        )
        .await),
        [id_of(&a)]
    );
    assert_eq!(
        ids(get_as(
            fx,
            "/v1/certificates?kind=character&limit=1&offset=1",
            &fx.desk
        )
        .await),
        [id_of(&a)]
    );
    assert_eq!(
        get_as(fx, "/v1/certificates?kind=character", &fx.desk)
            .await
            .body["total"],
        json!(2)
    );
    assert_eq!(
        get_as(fx, "/v1/certificates?q=%25", &fx.desk).await.body["total"],
        json!(0)
    );
    assert_eq!(
        get_as(fx, "/v1/certificates?kind=&status=", &fx.desk)
            .await
            .status,
        StatusCode::OK,
        "blank filters are no filters"
    );
    let long = format!("q={}", "x".repeat(81));
    for bad in [
        "status=gone",
        "kind=diploma",
        "studentId=nope",
        "limit=0",
        long.as_str(),
    ] {
        assert_eq!(
            get_as(fx, &format!("/v1/certificates?{bad}"), &fx.desk)
                .await
                .status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    let counts = get_as(fx, "/v1/certificates/counts", &fx.desk).await;
    let (drafts, this_year, revoked) = (
        counts.body["drafts"].as_i64().unwrap(),
        counts.body["issuedThisYear"].as_i64().unwrap(),
        counts.body["revoked"].as_i64().unwrap(),
    );
    assert_eq!(drafts, fx.world.count("select count(*) from certificate where status = 'draft' and workspace_id = 'w-aaaaaaaa'").await);
    assert_eq!(this_year, fx.world.count("select count(*) from certificate where status <> 'draft' and workspace_id = 'w-aaaaaaaa'").await);
    assert_eq!(revoked, fx.world.count("select count(*) from certificate where status = 'revoked' and workspace_id = 'w-aaaaaaaa'").await);
    sqlx::query("update workspace set branding = jsonb_set(jsonb_set(branding, '{certificateHeader}', '\"data:header\"'), '{institutionLogo}', '\"data:logo\"') where id = $1").bind(A).execute(&fx.world.owner).await.unwrap();
    sqlx::query("update workspace set address = '1 High Street', city = 'Pune', state = 'MH', pin_code = '411001', phone = '123', contact_email = 'school@example.test' where id = $1").bind(A).execute(&fx.world.owner).await.unwrap();
    let paper = get_as(
        fx,
        &format!("/v1/certificates/{}/paper", id_of(&a)),
        &fx.desk,
    )
    .await;
    assert_eq!(paper.status, StatusCode::OK, "{}", paper.body);
    assert_eq!(
        paper.body["institution"],
        json!({"name": "Synthetic w-aaaaaaaa", "address": "1 High Street", "city": "Pune", "state": "MH", "pinCode": "411001", "phone": "123", "email": "school@example.test", "logo": "data:logo", "header": "data:header"})
    );
    assert_eq!(paper.body["certificate"]["id"], json!(id_of(&a)));
    assert_eq!(
        get_as(
            fx,
            &format!("/v1/certificates/{}/paper", uuid(8, 8)),
            &fx.desk
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn drafts_are_changed_and_thrown_away(fx: &Fx) {
    let id = template(fx, "Drafts", "DRF", json!({})).await;
    let draft = prepare(
        fx,
        &id,
        &fx.asha,
        json!({"purpose": "  first  ", "remarks": "  note  "}),
    )
    .await;
    assert_eq!(
        (draft["purpose"].clone(), draft["remarks"].clone()),
        (json!("first"), json!("note"))
    );
    let path = format!("/v1/certificates/{}", id_of(&draft));
    let changed = fx
        .world
        .patch(&path, &fx.desk.cookie, &json!({"remarks": ""}))
        .await;
    assert_eq!(
        (
            changed.body["certificate"]["purpose"].clone(),
            changed.body["certificate"]["remarks"].clone()
        ),
        (json!("first"), json!("")),
        "what is not named stays"
    );
    assert_eq!(
        detail(
            &fx.world
                .patch(&path, &fx.desk.cookie, &json!({"purpose": "x".repeat(301)}))
                .await
        ),
        "Keep the purpose under 300 characters."
    );
    assert_eq!(
        detail(
            &fx.world
                .patch(
                    &path,
                    &fx.desk.cookie,
                    &json!({"remarks": "x".repeat(2001)})
                )
                .await
        ),
        "Keep the remarks under 2,000 characters."
    );
    assert_eq!(
        fx.world
            .patch(&path, &fx.desk.cookie, &json!({}))
            .await
            .status,
        StatusCode::OK,
        "nothing to change is fine"
    );
    assert_eq!(
        fx.world
            .patch(
                &format!("/v1/certificates/{}", uuid(8, 8)),
                &fx.desk.cookie,
                &json!({"purpose": "x"})
            )
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        fx.world.delete(&path, &fx.desk.cookie).await.status,
        StatusCode::FORBIDDEN,
        "throwing away needs certificates.delete"
    );
    let gone = fx.world.delete(&path, &fx.admin.cookie).await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    assert_eq!(
        get_as(fx, &path, &fx.admin).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        fx.world.delete(&path, &fx.admin.cookie).await.status,
        StatusCode::NOT_FOUND
    );
    let bad = |over: Value| {
        post_as(
            fx,
            "/v1/certificates",
            &fx.desk,
            with(json!({"templateId": id, "studentId": fx.asha}), over),
        )
    };
    assert_eq!(
        detail(&bad(json!({"templateId": "nope"})).await),
        "Choose a template."
    );
    assert_eq!(
        detail(&bad(json!({"studentId": "nope"})).await),
        "Choose {a person}."
    );
    assert_eq!(
        detail(&bad(json!({"templateId": uuid(8, 8)})).await),
        "That template was not found."
    );
    assert_eq!(
        detail(&bad(json!({"studentId": uuid(8, 8)})).await),
        "That {person} was not found."
    );
    assert_eq!(
        detail(&bad(json!({"requestId": "nope"})).await),
        "That request was not found."
    );
}

async fn the_roles_decide_who_may_do_what(fx: &Fx) {
    let id = template(fx, "Roles", "ROL", json!({})).await;
    let draft = prepare(fx, &id, &fx.asha, json!({"purpose": "x"})).await;
    let status = |r: Reply| r.status;
    for who in [&fx.reader, &fx.gate, &fx.author, &fx.mother] {
        assert_eq!(
            status(get_as(fx, "/v1/certificates", who).await),
            StatusCode::FORBIDDEN,
            "{}",
            who.user
        );
        assert_eq!(
            status(get_as(fx, "/v1/certificate-templates", who).await),
            StatusCode::FORBIDDEN,
            "{}",
            who.user
        );
    }
    assert_eq!(
        status(get_as(fx, "/v1/certificate-templates", &fx.desk).await),
        StatusCode::OK,
        "those who read the register read the templates"
    );
    assert_eq!(
        status(
            post_as(
                fx,
                "/v1/certificate-templates",
                &fx.desk,
                with(
                    json!({"kind": "letter", "name": "Desk", "prefix": "DSK"}),
                    wording()
                )
            )
            .await
        ),
        StatusCode::FORBIDDEN,
        "only those who run the institution write them"
    );
    assert_eq!(
        status(
            post_as(
                fx,
                &format!("/v1/certificates/{}/issue", id_of(&draft)),
                &fx.desk,
                json!({})
            )
            .await
        ),
        StatusCode::FORBIDDEN,
        "issuing signs for the institution"
    );
    assert_eq!(
        status(
            post_as(
                fx,
                "/v1/certificates",
                &fx.accountant,
                json!({"templateId": id, "studentId": fx.asha})
            )
            .await
        ),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(
            fx.world
                .call("GET", "/v1/certificates", None, &[], None)
                .await
        ),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(
            fx.world
                .call("GET", "/v1/certificates/counts", None, &[], None)
                .await
        ),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(
            fx.world
                .call("GET", "/v1/certificate-templates", None, &[], None)
                .await
        ),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(get_as(fx, "/v1/certificates/not-an-id", &fx.admin).await),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(get_as(fx, "/v1/certificates/counts", &fx.owner).await),
        StatusCode::OK,
        "counts is not an id"
    );
}

/// A failure while writing the timeline undoes the issue, the number and the replacement's revoking.
async fn a_failure_undoes_the_whole_request(fx: &Fx) {
    let id = template(fx, "Failing", "FAI", json!({})).await;
    let old = issued(fx, &id, &fx.asha, "a bank").await;
    let draft = prepare(fx, &id, &fx.asha, json!({"purpose": "a bank"})).await;
    let replacement = post_as(
        fx,
        &format!("/v1/certificates/{}/reissue", id_of(&old)),
        &fx.desk,
        json!({}),
    )
    .await
    .body["certificate"]
        .clone();
    let before = fx
        .world
        .count("select last from certificate_counter where prefix = 'FAI'")
        .await;
    fail_inserts(&fx.world, "record_activity").await;
    let failed = issue(fx, &id_of(&replacement)).await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    let revoke = post_as(
        fx,
        &format!("/v1/certificates/{}/revoke", id_of(&old)),
        &fx.admin,
        json!({"reason": "x"}),
    )
    .await;
    calm(&fx.world, "record_activity").await;
    assert_eq!(revoke.status, StatusCode::INTERNAL_SERVER_ERROR);
    let statuses: Vec<String> =
        sqlx::query_scalar("select status from certificate where id = any($1) order by id")
            .bind(vec![id_of(&old), id_of(&replacement)])
            .fetch_all(&fx.world.owner)
            .await
            .unwrap();
    let mut want = [(id_of(&old), "issued"), (id_of(&replacement), "draft")];
    want.sort();
    assert_eq!(
        statuses,
        want.iter()
            .map(|(_, s)| (*s).to_owned())
            .collect::<Vec<_>>(),
        "neither the issue nor the revoking happened"
    );
    assert_eq!(
        fx.world
            .count("select last from certificate_counter where prefix = 'FAI'")
            .await,
        before,
        "the number was not burnt"
    );
    let ok = issue(fx, &id_of(&draft)).await;
    assert_eq!(
        ok.body["certificate"]["number"],
        json!(format!("FAI-{}-{:04}", year(fx).await, before + 1)),
        "the next number follows with no gap"
    );
    // A template change that fails half way leaves the template as it was.
    fail_inserts(&fx.world, "certificate_template_version").await;
    let failed = fx
        .world
        .patch(
            &format!("/v1/certificate-templates/{id}"),
            &fx.admin.cookie,
            &with(
                json!({"name": "Renamed", "prefix": "ZZZ"}),
                with(wording(), json!({"body": "{{name}} changed."})),
            ),
        )
        .await;
    calm(&fx.world, "certificate_template_version").await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    let (name, prefix, version): (String, String, i32) = sqlx::query_as(
        "select name, prefix, current_version from certificate_template where id = $1",
    )
    .bind(&id)
    .fetch_one(&fx.world.owner)
    .await
    .unwrap();
    assert_eq!((name, prefix, version), ("Failing".into(), "FAI".into(), 1));
}

#[tokio::test]
async fn certificates_end_to_end() {
    let server = TempPostgres::start().await.unwrap();
    let fx = kit::school(&server).await;
    templates_keep_every_version_of_their_wording(&fx).await;
    wording_must_use_real_fields_and_name_the_person(&fx).await;
    archived_templates_are_listed_only_when_asked(&fx).await;
    issuing_fills_the_wording_and_numbers_per_prefix_and_year(&fx).await;
    wording_is_frozen_when_it_is_issued(&fx).await;
    it_is_refused_while_the_record_lacks_what_the_wording_needs(&fx).await;
    a_request_is_answered_when_its_certificate_is_issued(&fx).await;
    another_institution_finds_nothing(&fx).await;
    revoking_says_why_and_the_check_says_so(&fx).await;
    a_replacement_revokes_the_old_one_only_when_it_is_issued(&fx).await;
    issuing_and_replacing_hold_up_under_races(&fx).await;
    the_public_check_is_open_to_anyone_with_the_code(&fx).await;
    the_register_is_listed_counted_and_printed(&fx).await;
    drafts_are_changed_and_thrown_away(&fx).await;
    the_roles_decide_who_may_do_what(&fx).await;
    a_failure_undoes_the_whole_request(&fx).await;
}
