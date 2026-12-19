//! Scholarships end to end: the real router and SQL on a private PostgreSQL, as the unprivileged role
//! with row-level security on. Each case mirrors something `scholarships.e2e-spec.ts` promises: an
//! application a second person decides, an award that takes money off fee lines without ever taking
//! it off one line twice, a budget and seats that hold under pressure, and a revoked award that puts
//! every line back as it was.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/finance/mod.rs"]
mod finance_kit;

use finance_kit::{A, Fx, fail_on, fixture, learner, put, support};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};

const RLS: [&str; 2] = [
    include_str!("../../../../crates/persistence/rls/parts/finance/fees.sql"),
    include_str!("../../../../crates/persistence/rls/parts/finance/scholarships.sql"),
];

async fn fx(server: &TempPostgres) -> Fx {
    fixture(server, &RLS).await
}

/// A scheme body with sensible defaults, changed by `over`.
fn scheme_body(over: &Value) -> Value {
    let mut body = json!({
        "name": "Merit", "description": "", "funder": "The trust", "eligibility": "Top of the class",
        "kind": "percent", "value": 5000, "chargeNames": [],
        "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null
    });
    for (key, value) in over.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

async fn make_scheme(f: &Fx, over: Value) -> Value {
    let reply = f
        .world
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &scheme_body(&over),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["scheme"].clone()
}

async fn charge(f: &Fx, student: &str, name: &str, amount: i64, due: &str) {
    let reply = f
        .world
        .post(
            "/v1/fees/charges",
            &f.accountant,
            &json!({"studentIds": [student], "name": name, "amount": amount, "dueDate": due}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
}

async fn raise(f: &Fx, scheme: &str, student: &str) -> support::Reply {
    f.world
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme, "studentId": student, "statement": "Top of the class, report seen"}),
        )
        .await
}

async fn decide(f: &Fx, cookie: &str, award: &str, decision: &str, note: &str) -> support::Reply {
    f.world
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            cookie,
            &json!({"decision": decision, "note": note}),
        )
        .await
}

fn id_of(reply: &support::Reply, key: &str) -> String {
    reply.body[key]["id"].as_str().unwrap().to_owned()
}

/// A scheme, a student with three charges and an application the accountant has raised.
struct Applied {
    scheme: String,
    student: String,
    award: String,
}

async fn applied(f: &Fx, n: u32, over: Value) -> Applied {
    let scheme = make_scheme(f, over).await;
    let student = learner(&f.world, A, n, "Asha", None, None, "active").await;
    charge(f, &student, "Tuition", 100_000, "2026-06-01").await;
    charge(f, &student, "Tuition", 100_000, "2026-09-01").await;
    charge(f, &student, "Bus fee", 20_000, "2026-06-01").await;
    let award = raise(f, scheme["id"].as_str().unwrap(), &student).await;
    assert_eq!(award.status, StatusCode::CREATED, "{}", award.body);
    Applied {
        scheme: scheme["id"].as_str().unwrap().to_owned(),
        student,
        award: id_of(&award, "award"),
    }
}

/// `(name, due date, discount)` of a student's charges, in the order they fall due.
async fn charges_of(f: &Fx, student: &str) -> Vec<(String, String, i64)> {
    sqlx::query_as(
        "select name, due_date::text, discount from fee_charge where student_id = $1 order by due_date, name, id",
    )
    .bind(student)
    .fetch_all(&f.world.owner)
    .await
    .unwrap()
}

fn said(reply: &support::Reply) -> String {
    reply.body["message"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    let id = "3f2c1a9e-0000-4000-8000-000000000001";
    let gets = [
        "/v1/scholarships/schemes".to_owned(),
        format!("/v1/scholarships/schemes/{id}"),
        "/v1/scholarships/awards".to_owned(),
        format!("/v1/scholarships/awards/{id}"),
    ];
    for path in &gets {
        assert_ne!(
            w.get(path, &f.front_desk).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
        assert_eq!(
            w.get(path, &f.teacher).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
        assert_eq!(
            w.get(path, &f.guardian).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
        assert_eq!(
            w.call("GET", path, None, &[], None).await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    let writes = [
        ("POST", "/v1/scholarships/schemes".to_owned()),
        ("POST", "/v1/scholarships/awards".to_owned()),
        ("POST", format!("/v1/scholarships/awards/{id}/sync")),
        ("POST", format!("/v1/scholarships/awards/{id}/decision")),
        ("POST", format!("/v1/scholarships/awards/{id}/revoke")),
        ("POST", format!("/v1/scholarships/schemes/{id}/close")),
        ("POST", format!("/v1/scholarships/schemes/{id}/reopen")),
    ];
    for (method, path) in &writes {
        for denied in [&f.front_desk, &f.teacher, &f.guardian] {
            let reply = w
                .call(method, path, Some(denied), &[], Some(&json!({})))
                .await;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
        }
    }
    let scheme_path = format!("/v1/scholarships/schemes/{id}");
    for denied in [&f.front_desk, &f.teacher, &f.guardian] {
        assert_eq!(
            put(w, &scheme_path, denied, &scheme_body(&json!({})))
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.delete(&scheme_path, denied).await.status,
            StatusCode::FORBIDDEN
        );
    }
}

async fn an_application_waits_and_says_who_may_decide(f: &Fx) {
    let w = &f.world;
    let a = applied(f, 1, json!({})).await;
    let path = format!("/v1/scholarships/awards/{}", a.award);
    let seen = w.get(&path, &f.owner).await;
    assert_eq!(seen.status, StatusCode::OK, "{}", seen.body);
    assert_eq!(
        (
            &seen.body["award"]["status"],
            &seen.body["award"]["awarded"]
        ),
        (&json!("pending"), &json!(0))
    );
    assert_eq!(seen.body["award"]["adjustments"], json!([]));
    assert!(charges_of(f, &a.student).await.iter().all(|c| c.2 == 0));
    for (cookie, may) in [
        (&f.accountant, false),
        (&f.owner, true),
        (&f.second, true),
        (&f.front_desk, false),
    ] {
        assert_eq!(w.get(&path, cookie).await.body["award"]["mayDecide"], may);
    }
    assert_eq!(seen.body["award"]["student"]["name"], "Asha Rao");
    assert_eq!(seen.body["award"]["student"]["admissionNumber"], "AD-1");
    assert_eq!(seen.body["award"]["raisedByName"], "Person accountant");
}

async fn an_application_can_be_refused(f: &Fx) {
    let w = &f.world;
    let a = applied(f, 1, json!({})).await;
    let again = raise(f, &a.scheme, &a.student).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&again),
        "This {person} already has an application or an award under that scholarship."
    );

    let other = learner(w, A, 2, "Ravi", None, None, "active").await;
    let close = w
        .post(
            &format!("/v1/scholarships/schemes/{}/close", a.scheme),
            &f.owner,
            &json!({}),
        )
        .await;
    assert_eq!(
        (close.status, &close.body["scheme"]["status"]),
        (StatusCode::OK, &json!("closed"))
    );
    let closed = raise(f, &a.scheme, &other).await;
    assert_eq!(
        (closed.status, said(&closed)),
        (
            StatusCode::CONFLICT,
            "This scholarship takes no new applications.".to_owned()
        )
    );
    w.post(
        &format!("/v1/scholarships/schemes/{}/reopen", a.scheme),
        &f.owner,
        &json!({}),
    )
    .await;
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&other)
        .execute(&w.owner)
        .await
        .unwrap();
    let former = raise(f, &a.scheme, &other).await;
    assert_eq!(
        (former.status, said(&former)),
        (
            StatusCode::CONFLICT,
            "A former {person} cannot apply for a scholarship.".to_owned()
        )
    );

    let third = learner(w, A, 3, "Meena", None, None, "active").await;
    for statement in [" ", "ab"] {
        let short = w
            .post(
                "/v1/scholarships/awards",
                &f.accountant,
                &json!({"schemeId": a.scheme, "studentId": third, "statement": statement}),
            )
            .await;
        assert_eq!(
            (short.status, said(&short)),
            (StatusCode::BAD_REQUEST, "Say why they qualify.".to_owned())
        );
    }
    let stranger = "3f2c1a9e-0000-4000-8000-000000000009";
    assert_eq!(
        raise(f, stranger, &third).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        said(&raise(f, &a.scheme, stranger).await),
        "That {person} was not found."
    );
    let missing = w
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": "x", "studentId": third, "statement": "okay"}),
        )
        .await;
    assert_eq!(
        (missing.status, said(&missing)),
        (StatusCode::BAD_REQUEST, "Choose a scheme.".to_owned())
    );
}

async fn an_application_is_decided_once_by_someone_else(f: &Fx) {
    let a = applied(f, 1, json!({})).await;
    let own = decide(f, &f.accountant, &a.award, "approve", "").await;
    assert_eq!(
        (own.status, own.code()),
        (StatusCode::CONFLICT, "decider-is-maker")
    );
    assert_eq!(
        said(&own),
        "Someone other than the person who raised it has to decide."
    );
    let silent = decide(f, &f.owner, &a.award, "reject", "").await;
    assert_eq!(
        (silent.status, said(&silent)),
        (
            StatusCode::BAD_REQUEST,
            "Say why it is declined.".to_owned()
        )
    );
    let declined = decide(f, &f.owner, &a.award, "reject", "The report was not enough").await;
    assert_eq!(declined.status, StatusCode::OK, "{}", declined.body);
    assert_eq!(declined.body["award"]["status"], "rejected");
    assert_eq!(
        declined.body["award"]["decisionNote"],
        "The report was not enough"
    );
    assert_eq!(declined.body["award"]["decidedByName"], "Person owner");
    assert_eq!(
        (&declined.body["applied"], &declined.body["skipped"]),
        (&json!(0), &json!([]))
    );
    let late = decide(f, &f.second, &a.award, "approve", "").await;
    assert_eq!(
        (late.status, late.code()),
        (StatusCode::CONFLICT, "already-decided")
    );
    // A declined application can be followed by a new one.
    assert_eq!(
        raise(f, &a.scheme, &a.student).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        f.world
            .count("select count(*) from scholarship_award")
            .await,
        2
    );
}

async fn an_approved_award_takes_its_share(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    let done = decide(f, &f.owner, &a.award, "approve", "Seen").await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(
        (&done.body["applied"], &done.body["appliedAmount"]),
        (&json!(2), &json!(100_000))
    );
    assert_eq!(
        (
            &done.body["award"]["status"],
            &done.body["award"]["awarded"]
        ),
        (&json!("approved"), &json!(100_000))
    );
    assert_eq!(
        done.body["award"]["adjustments"].as_array().unwrap().len(),
        2
    );
    assert_eq!(
        charges_of(f, &a.student).await,
        [
            ("Bus fee".to_owned(), "2026-06-01".to_owned(), 0),
            ("Tuition".to_owned(), "2026-06-01".to_owned(), 50_000),
            ("Tuition".to_owned(), "2026-09-01".to_owned(), 50_000),
        ]
    );
    let note: String =
        sqlx::query_scalar("select discount_note from fee_charge where discount > 0 limit 1")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(note, "Scholarship: Merit");
    let mut kinds: Vec<String> =
        sqlx::query_scalar("select kind from record_activity where target_id = $1")
            .bind(&a.student)
            .fetch_all(&f.world.owner)
            .await
            .unwrap();
    kinds.sort();
    assert_eq!(
        kinds,
        ["fee.scholarship.approved", "fee.scholarship.requested"]
    );
    let summary: String = sqlx::query_scalar(
        "select summary from record_activity where kind = 'fee.scholarship.approved'",
    )
    .fetch_one(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(
        summary,
        "approved the scholarship Merit, taking $1,000.00 off 2 charges: Seen"
    );
    let ledger = f
        .world
        .get(&format!("/v1/fees/students/{}", a.student), &f.accountant)
        .await;
    let owed: Vec<i64> = ledger.body["charges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["balance"].as_i64().unwrap())
        .collect();
    assert_eq!(
        owed,
        [50_000, 20_000, 50_000],
        "the ledger shows what is still owed after the scholarship"
    );
    assert_eq!(
        ledger.body["charges"][0]["discountNote"],
        "Scholarship: Merit"
    );
}

async fn a_payment_never_becomes_a_credit(f: &Fx) {
    let student = learner(&f.world, A, 1, "Asha", None, None, "active").await;
    charge(f, &student, "Tuition", 100_000, "2026-06-01").await;
    let paid = f
        .world
        .post(
            "/v1/fees/payments",
            &f.owner,
            &json!({"studentId": student, "amount": 70_000, "method": "cash"}),
        )
        .await;
    assert_eq!(paid.status, StatusCode::CREATED, "{}", paid.body);
    let scheme = make_scheme(f, json!({"value": 10_000})).await;
    let award = raise(f, scheme["id"].as_str().unwrap(), &student).await;
    decide(f, &f.owner, &id_of(&award, "award"), "approve", "").await;
    assert_eq!(charges_of(f, &student).await[0].2, 30_000);
}

async fn a_charge_with_its_own_concession_is_left_and_reported(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    let first: String = sqlx::query_scalar("select id from fee_charge where student_id = $1 and name = 'Tuition' order by due_date limit 1")
        .bind(&a.student)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    let eased = f
        .world
        .patch(
            &format!("/v1/fees/charges/{first}"),
            &f.owner,
            &json!({"discount": 5_000, "discountNote": "Sibling"}),
        )
        .await;
    assert_eq!(eased.status, StatusCode::OK, "{}", eased.body);
    let done = decide(f, &f.owner, &a.award, "approve", "").await;
    assert_eq!(done.body["applied"], 1);
    assert_eq!(done.body["skipped"].as_array().unwrap().len(), 1);
    assert_eq!(
        (
            &done.body["skipped"][0]["chargeId"],
            &done.body["skipped"][0]["concession"]
        ),
        (&json!(first), &json!(5_000))
    );
    let note: String = sqlx::query_scalar("select discount_note from fee_charge where id = $1")
        .bind(&first)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(note, "Sibling");
}

async fn two_scholarships_never_share_a_fee_line(f: &Fx) {
    let first = applied(f, 1, json!({"chargeNames": ["tuition"], "value": 2000})).await;
    decide(f, &f.owner, &first.award, "approve", "").await;
    let second = make_scheme(
        f,
        json!({"name": "Sports", "chargeNames": ["tuition"], "value": 3000}),
    )
    .await;
    let other = raise(f, second["id"].as_str().unwrap(), &first.student).await;
    let done = decide(f, &f.owner, &id_of(&other, "award"), "approve", "").await;
    assert_eq!(done.body["applied"], 0);
    let discounts: Vec<i64> = charges_of(f, &first.student)
        .await
        .iter()
        .map(|c| c.2)
        .collect();
    assert_eq!(discounts, [0, 20_000, 20_000]);
    assert_eq!(
        f.world.count("select count(distinct charge_id) - count(*) from scholarship_adjustment where reversed_at is null").await,
        0
    );
}

async fn a_fixed_sum_is_spent_in_due_order(f: &Fx) {
    let a = applied(f, 1, json!({"kind": "fixed", "value": 120_000})).await;
    let done = decide(f, &f.owner, &a.award, "approve", "").await;
    assert_eq!(done.body["appliedAmount"], 120_000);
    assert_eq!(
        charges_of(f, &a.student).await,
        [
            ("Bus fee".to_owned(), "2026-06-01".to_owned(), 20_000),
            ("Tuition".to_owned(), "2026-06-01".to_owned(), 100_000),
            ("Tuition".to_owned(), "2026-09-01".to_owned(), 0),
        ]
    );
}

async fn fees_raised_later_are_reached(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    decide(f, &f.owner, &a.award, "approve", "").await;
    charge(f, &a.student, "Tuition", 80_000, "2026-12-01").await;
    charge(f, &a.student, "Tuition", 80_000, "2027-06-01").await;
    charge(f, &a.student, "Exam fee", 10_000, "2026-12-01").await;
    let rows = charges_of(f, &a.student).await;
    let at = |name: &str, due: &str| rows.iter().find(|r| r.0 == name && r.1 == due).unwrap().2;
    assert_eq!(at("Tuition", "2026-12-01"), 40_000);
    assert_eq!(at("Tuition", "2027-06-01"), 0, "outside the days it covers");
    assert_eq!(
        at("Exam fee", "2026-12-01"),
        0,
        "not a kind of charge it names"
    );
    let award = f
        .world
        .get(&format!("/v1/scholarships/awards/{}", a.award), &f.owner)
        .await;
    assert_eq!(award.body["award"]["awarded"], 140_000);
    // A line charged to a class reaches the award as well.
    let item = f
        .world
        .post(
            "/v1/fees/items",
            &f.accountant,
            &json!({"name": "Tuition", "amount": 60_000, "dueDate": "2026-10-01"}),
        )
        .await;
    let item_id = item.body["items"][0]["id"].as_str().unwrap().to_owned();
    f.world
        .post(
            &format!("/v1/fees/items/{item_id}/charge"),
            &f.accountant,
            &json!({}),
        )
        .await;
    let ledger = f
        .world
        .get(&format!("/v1/fees/students/{}", a.student), &f.accountant)
        .await;
    let from_line = ledger.body["charges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["feeItemId"] == item_id.as_str())
        .unwrap()
        .clone();
    assert_eq!(from_line["discount"], 30_000);
}

async fn syncing_applies_an_award_to_what_it_missed(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    let first: String = sqlx::query_scalar("select id from fee_charge where student_id = $1 and name = 'Tuition' order by due_date limit 1")
        .bind(&a.student)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    f.world
        .patch(
            &format!("/v1/fees/charges/{first}"),
            &f.owner,
            &json!({"discount": 5_000, "discountNote": "Sibling"}),
        )
        .await;
    decide(f, &f.owner, &a.award, "approve", "").await;
    f.world
        .patch(
            &format!("/v1/fees/charges/{first}"),
            &f.owner,
            &json!({"discount": 0}),
        )
        .await;
    let path = format!("/v1/scholarships/awards/{}/sync", a.award);
    let synced = f.world.post(&path, &f.accountant, &json!({})).await;
    assert_eq!(synced.status, StatusCode::OK, "{}", synced.body);
    assert_eq!(
        (&synced.body["applied"], &synced.body["appliedAmount"]),
        (&json!(1), &json!(50_000))
    );
    assert_eq!(
        f.world.post(&path, &f.accountant, &json!({})).await.body["applied"],
        0
    );
    let waiting = applied(f, 2, json!({"name": "Other"})).await;
    let not_yet = f
        .world
        .post(
            &format!("/v1/scholarships/awards/{}/sync", waiting.award),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(
        (not_yet.status, said(&not_yet)),
        (
            StatusCode::CONFLICT,
            "Only an award in force takes money off charges.".to_owned()
        )
    );
}

async fn a_charge_under_a_scholarship_is_held(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    decide(f, &f.owner, &a.award, "approve", "").await;
    let first: String = sqlx::query_scalar("select id from fee_charge where student_id = $1 and name = 'Tuition' order by due_date limit 1")
        .bind(&a.student)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    let path = format!("/v1/fees/charges/{first}");
    for change in [
        json!({"amount": 90_000}),
        json!({"discount": 0}),
        json!({"discountNote": "x"}),
    ] {
        let refused = f.world.patch(&path, &f.owner, &change).await;
        assert_eq!(
            (refused.status, refused.code()),
            (StatusCode::CONFLICT, "charge-funded"),
            "{change}"
        );
        assert!(said(&refused).starts_with("The scholarship Merit takes money off this charge."));
    }
    let renamed = f
        .world
        .patch(&path, &f.owner, &json!({"name": "Tuition, term 1"}))
        .await;
    assert_eq!(renamed.body["charge"]["name"], "Tuition, term 1");
    // Removing the charge lets go of the scholarship and the history keeps what it took off.
    assert_eq!(f.world.delete(&path, &f.owner).await.status, StatusCode::OK);
    let detail = f
        .world
        .get(&format!("/v1/scholarships/awards/{}", a.award), &f.owner)
        .await;
    assert_eq!(detail.body["award"]["awarded"], 50_000);
    let gone = detail.body["award"]["adjustments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["chargeId"].is_null())
        .unwrap()
        .clone();
    assert_eq!(
        (&gone["amount"], &gone["reversedFor"]),
        (&json!(50_000), &json!("The charge was removed."))
    );
}

async fn an_award_can_be_taken_back(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    decide(f, &f.owner, &a.award, "approve", "").await;
    let path = format!("/v1/scholarships/awards/{}/revoke", a.award);
    let silent = f.world.post(&path, &f.owner, &json!({"reason": ""})).await;
    assert_eq!(
        (silent.status, said(&silent)),
        (
            StatusCode::BAD_REQUEST,
            "Say why the award is taken back.".to_owned()
        )
    );
    let done = f
        .world
        .post(&path, &f.owner, &json!({"reason": "Left the school early"}))
        .await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(
        (
            &done.body["award"]["status"],
            &done.body["award"]["revokeReason"],
            &done.body["award"]["awarded"]
        ),
        (
            &json!("revoked"),
            &json!("Left the school early"),
            &json!(0)
        )
    );
    assert!(
        done.body["award"]["adjustments"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| !x["reversedAt"].is_null())
    );
    assert_eq!(
        f.world
            .count("select count(*) from fee_charge where discount <> 0 or discount_note <> ''")
            .await,
        0
    );
    let again = f
        .world
        .post(&path, &f.owner, &json!({"reason": "Again"}))
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (
            StatusCode::CONFLICT,
            "Only an award in force can be taken back.".to_owned()
        )
    );
    let sync = f
        .world
        .post(
            &format!("/v1/scholarships/awards/{}/sync", a.award),
            &f.owner,
            &json!({}),
        )
        .await;
    assert_eq!(sync.status, StatusCode::CONFLICT);
    charge(f, &a.student, "Tuition", 80_000, "2026-12-01").await;
    assert_eq!(
        f.world
            .count("select count(*) from fee_charge where discount <> 0")
            .await,
        0
    );
    assert_eq!(
        raise(f, &a.scheme, &a.student).await.status,
        StatusCode::CREATED
    );
    let kinds: Vec<String> = sqlx::query_scalar(
        "select kind from record_activity where kind = 'fee.scholarship.revoked'",
    )
    .fetch_all(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(kinds.len(), 1);
}

async fn the_budget_and_the_seats_hold(f: &Fx) {
    let first = applied(f, 1, json!({"chargeNames": ["tuition"], "budget": 120_000})).await;
    decide(f, &f.owner, &first.award, "approve", "").await;
    let scheme = f
        .world
        .get(
            &format!("/v1/scholarships/schemes/{}", first.scheme),
            &f.owner,
        )
        .await;
    assert_eq!(
        (
            &scheme.body["scheme"]["budgetLeft"],
            &scheme.body["scheme"]["awarded"]
        ),
        (&json!(20_000), &json!(100_000))
    );
    let other = learner(&f.world, A, 2, "Ravi", None, None, "active").await;
    charge(f, &other, "Tuition", 100_000, "2026-06-01").await;
    let second = id_of(&raise(f, &first.scheme, &other).await, "award");
    let over = decide(f, &f.owner, &second, "approve", "").await;
    assert_eq!(
        (over.status, over.code()),
        (StatusCode::CONFLICT, "budget-short")
    );
    assert_eq!(
        said(&over),
        "The budget of Merit has $200.00 left, and this award would take $500.00."
    );
    let status: String = sqlx::query_scalar("select status from scholarship_award where id = $1")
        .bind(&second)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(status, "pending", "nothing was approved");
    assert_eq!(charges_of(f, &other).await[0].2, 0);

    let seated = applied(f, 3, json!({"name": "Seats", "seats": 1})).await;
    decide(f, &f.owner, &seated.award, "approve", "").await;
    let third = learner(&f.world, A, 4, "Meena", None, None, "active").await;
    let waiting = id_of(&raise(f, &seated.scheme, &third).await, "award");
    let full = decide(f, &f.owner, &waiting, "approve", "").await;
    assert_eq!(
        (full.status, full.code()),
        (StatusCode::CONFLICT, "seats-full")
    );
    assert_eq!(
        said(&full),
        "All 1 awards of this scholarship are in force. Take one back first."
    );
    f.world
        .post(
            &format!("/v1/scholarships/awards/{}/revoke", seated.award),
            &f.owner,
            &json!({"reason": "Moved away"}),
        )
        .await;
    assert_eq!(
        decide(f, &f.owner, &waiting, "approve", "").await.body["award"]["status"],
        "approved"
    );
}

async fn two_deciders_at_once_approve_once(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    let replies = support::join_all(4, |n| {
        let cookie = if n % 2 == 0 { &f.owner } else { &f.second };
        decide(f, cookie, &a.award, "approve", "")
    })
    .await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1
    );
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
        3
    );
    assert_eq!(
        f.world
            .count("select count(*) from scholarship_adjustment")
            .await,
        2,
        "the share was taken off once"
    );

    // A budget that carries one award is spent once, whoever is quickest.
    let scheme = make_scheme(
        f,
        json!({"name": "Tight", "budget": 100_000, "value": 10_000}),
    )
    .await;
    let scheme_id = scheme["id"].as_str().unwrap().to_owned();
    let mut awards = Vec::new();
    for n in 10..14 {
        let student = learner(&f.world, A, n, "Racer", None, None, "active").await;
        charge(f, &student, "Tuition", 100_000, "2026-06-01").await;
        awards.push(id_of(&raise(f, &scheme_id, &student).await, "award"));
    }
    let replies = support::join_all(4, |n| decide(f, &f.owner, &awards[n], "approve", "")).await;
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::OK)
            .count(),
        1,
        "{:?}",
        replies.iter().map(|r| &r.body).collect::<Vec<_>>()
    );
    let spent: i64 = sqlx::query_scalar(
        "select coalesce(sum(d.amount), 0)::bigint from scholarship_adjustment d
           join scholarship_award w on w.id = d.award_id where w.scheme_id = $1",
    )
    .bind(&scheme_id)
    .fetch_one(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(spent, 100_000);
}

async fn a_scheme_is_kept_changed_and_removed(f: &Fx) {
    let w = &f.world;
    let a = applied(f, 1, json!({"budget": 500_000, "seats": 5})).await;
    let path = format!("/v1/scholarships/schemes/{}", a.scheme);
    let changed = scheme_body(&json!({"value": 2500, "budget": 500_000, "seats": 5}));
    assert_eq!(
        put(w, &path, &f.accountant, &changed).await.body["scheme"]["value"],
        2500
    );
    decide(f, &f.owner, &a.award, "approve", "").await;
    assert_eq!(
        put(w, &path, &f.accountant, &changed).await.status,
        StatusCode::OK,
        "the same terms are no change"
    );
    let terms = put(
        w,
        &path,
        &f.accountant,
        &scheme_body(&json!({"value": 4000, "budget": 500_000, "seats": 5})),
    )
    .await;
    assert_eq!(
        (terms.status, terms.code()),
        (StatusCode::CONFLICT, "terms-fixed")
    );
    let budget = put(
        w,
        &path,
        &f.accountant,
        &scheme_body(&json!({"value": 2500, "budget": 10_000})),
    )
    .await;
    assert_eq!(
        said(&budget),
        "The budget cannot be less than what its awards already take off."
    );
    let funding = put(
        w,
        &path,
        &f.accountant,
        &scheme_body(&json!({"value": 2500, "funder": "A new donor", "seats": 1})),
    )
    .await;
    assert_eq!(
        (
            funding.status,
            &funding.body["scheme"]["funder"],
            &funding.body["scheme"]["seats"]
        ),
        (StatusCode::OK, &json!("A new donor"), &json!(1))
    );
    let none = put(
        w,
        &path,
        &f.accountant,
        &scheme_body(&json!({"value": 2500, "seats": 0})),
    )
    .await;
    assert_eq!(
        (none.status, said(&none)),
        (
            StatusCode::BAD_REQUEST,
            "The number of awards must be more than nothing, or left empty for no limit."
                .to_owned()
        )
    );
    let fewer = put(
        w,
        &path,
        &f.accountant,
        &scheme_body(&json!({"value": 2500, "seats": 1, "budget": null})),
    )
    .await;
    assert_eq!(fewer.status, StatusCode::OK);

    // A scheme with applications is kept; one nobody applied to can go.
    let kept = w.delete(&path, &f.owner).await;
    assert_eq!(
        (kept.status, said(&kept)),
        (
            StatusCode::CONFLICT,
            "Applications were made to this scheme, so it is kept. Close it instead.".to_owned()
        )
    );
    let unused = make_scheme(f, json!({"name": "Unused"})).await;
    let unused_path = format!(
        "/v1/scholarships/schemes/{}",
        unused["id"].as_str().unwrap()
    );
    assert_eq!(
        w.delete(&unused_path, &f.owner).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        w.get(&unused_path, &f.owner).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.delete(&unused_path, &f.owner).await.status,
        StatusCode::NOT_FOUND
    );
    // A closed scheme's awards carry on.
    w.post(&format!("{path}/close"), &f.owner, &json!({})).await;
    charge(f, &a.student, "Tuition", 80_000, "2026-12-01").await;
    let rows = charges_of(f, &a.student).await;
    assert_eq!(rows.iter().find(|r| r.1 == "2026-12-01").unwrap().2, 20_000);
}

async fn a_scheme_must_be_fit_to_save(f: &Fx) {
    let w = &f.world;
    let bad = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &scheme_body(&json!({"value": 10_001})),
        )
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (
            StatusCode::BAD_REQUEST,
            "A scholarship cannot take off more than the whole charge.".to_owned()
        )
    );
    let several = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &scheme_body(&json!({"name": " ", "value": 0, "validTo": "2020-01-01", "budget": 0})),
        )
        .await;
    assert_eq!(
        said(&several),
        "Give the scheme a name. Enter the share it takes off. It cannot end before it starts. The budget must be more than nothing, or left empty for no limit."
    );
    let not_a_day = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &scheme_body(&json!({"validFrom": "2026-02-30"})),
        )
        .await;
    assert_eq!(
        (not_a_day.status, said(&not_a_day)),
        (
            StatusCode::BAD_REQUEST,
            "Choose the days it covers.".to_owned()
        )
    );
    let huge = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &scheme_body(&json!({"kind": "fixed", "value": 1e20})),
        )
        .await;
    assert_eq!(huge.status, StatusCode::BAD_REQUEST);
    make_scheme(f, json!({"name": "Sports award"})).await;
    let twice = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &scheme_body(&json!({"name": "sports AWARD"})),
        )
        .await;
    assert_eq!(
        (twice.status, twice.code()),
        (StatusCode::CONFLICT, "name-taken")
    );
    let listed = w.get("/v1/scholarships/schemes", &f.front_desk).await;
    assert_eq!(listed.body["schemes"].as_array().unwrap().len(), 1);
    assert_eq!(listed.body["schemes"][0]["budgetLeft"], Value::Null);
    assert_eq!(
        w.get("/v1/scholarships/schemes?status=closed", &f.front_desk)
            .await
            .body["schemes"],
        json!([])
    );
    assert_eq!(
        w.get("/v1/scholarships/schemes?status=none", &f.front_desk)
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
}

async fn the_awards_are_paged_filtered_and_counted(f: &Fx) {
    let w = &f.world;
    let a = applied(f, 1, json!({})).await;
    for n in 2..4 {
        let student = learner(w, A, n, "Other", None, None, "active").await;
        raise(f, &a.scheme, &student).await;
    }
    decide(f, &f.owner, &a.award, "approve", "").await;
    let first = w.get("/v1/scholarships/awards?limit=2", &f.owner).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    assert_eq!(
        (
            first.body["awards"].as_array().unwrap().len(),
            &first.body["total"]
        ),
        (2, &json!(3))
    );
    assert_eq!(
        (
            &first.body["counts"]["pending"],
            &first.body["counts"]["approved"]
        ),
        (&json!(2), &json!(1))
    );
    assert_eq!(
        first.body["awards"][0]["id"],
        a.award.as_str(),
        "the newest change comes first"
    );
    assert_eq!(
        w.get("/v1/scholarships/awards?status=approved", &f.owner)
            .await
            .body["awards"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        w.get(
            &format!(
                "/v1/scholarships/awards?schemeId={}&limit=1&offset=2",
                a.scheme
            ),
            &f.owner
        )
        .await
        .body["awards"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        w.get("/v1/scholarships/awards?q=OTHER", &f.owner)
            .await
            .body["total"],
        2
    );
    assert_eq!(
        w.get("/v1/scholarships/awards?q=AD-1", &f.owner).await.body["total"],
        1
    );
    assert_eq!(
        w.get(
            &format!("/v1/scholarships/awards?studentId={}", a.student),
            &f.owner
        )
        .await
        .body["total"],
        1
    );
    assert_eq!(
        w.get("/v1/scholarships/awards?status=", &f.owner)
            .await
            .body["total"],
        3,
        "a blank filter is no filter"
    );
    let bad = w.get("/v1/scholarships/awards?status=lost", &f.owner).await;
    assert_eq!(
        bad.body["message"],
        "status must be one of the following values: pending, approved, rejected, revoked"
    );
}

async fn another_institution_sees_nothing(f: &Fx) {
    let w = &f.world;
    let a = applied(f, 1, json!({})).await;
    let b_student = w.student(finance_kit::B, 90).await;
    let b_scheme = w
        .post(
            "/v1/scholarships/schemes",
            &f.owner_b,
            &scheme_body(&json!({"name": "Theirs"})),
        )
        .await;
    assert_eq!(b_scheme.status, StatusCode::CREATED);
    let answers = [
        w.get(&format!("/v1/scholarships/awards/{}", a.award), &f.owner_b).await,
        w.get(&format!("/v1/scholarships/schemes/{}", a.scheme), &f.owner_b).await,
        decide(f, &f.owner_b, &a.award, "approve", "").await,
        w.post(&format!("/v1/scholarships/awards/{}/revoke", a.award), &f.owner_b, &json!({"reason": "mine now"})).await,
        w.post(&format!("/v1/scholarships/awards/{}/sync", a.award), &f.owner_b, &json!({})).await,
        w.post(&format!("/v1/scholarships/schemes/{}/close", a.scheme), &f.owner_b, &json!({})).await,
        w.delete(&format!("/v1/scholarships/schemes/{}", a.scheme), &f.owner_b).await,
        put(w, &format!("/v1/scholarships/schemes/{}", a.scheme), &f.owner_b, &scheme_body(&json!({}))).await,
        w.post("/v1/scholarships/awards", &f.owner_b, &json!({"schemeId": a.scheme, "studentId": b_student, "statement": "borrowed"})).await,
        w.post("/v1/scholarships/awards", &f.owner_b, &json!({"schemeId": b_scheme.body["scheme"]["id"], "studentId": a.student, "statement": "borrowed"})).await,
    ];
    for reply in answers {
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.body);
    }
    assert_eq!(
        w.get("/v1/scholarships/awards", &f.owner_b).await.body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/scholarships/schemes", &f.owner_b).await.body["schemes"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let bare = w.without_rls();
    assert_eq!(
        bare.get(&format!("/v1/scholarships/awards/{}", a.award), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        decide_on(&bare, &f.owner_b, &a.award).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.get("/v1/scholarships/awards", &f.owner_b).await.body["total"],
        0
    );
}

async fn decide_on(world: &support::World, cookie: &str, award: &str) -> StatusCode {
    world
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            cookie,
            &json!({"decision": "approve", "note": ""}),
        )
        .await
        .status
}

async fn a_failure_halfway_approves_nothing(f: &Fx) {
    let a = applied(f, 1, json!({"chargeNames": ["tuition"]})).await;
    fail_on(&f.world, "scholarship_adjustment", "charge_name", "Tuition").await;
    let reply = decide(f, &f.owner, &a.award, "approve", "Seen").await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    let status: String = sqlx::query_scalar("select status from scholarship_award where id = $1")
        .bind(&a.award)
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(status, "pending");
    assert!(charges_of(f, &a.student).await.iter().all(|c| c.2 == 0));
    assert_eq!(
        f.world
            .count("select count(*) from record_activity where kind = 'fee.scholarship.approved'")
            .await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scholarships_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    macro_rules! case {
        ($name:path) => {{
            let f = fx(&server).await;
            $name(&f).await;
        }};
    }
    case!(who_may_do_what);
    case!(an_application_waits_and_says_who_may_decide);
    case!(an_application_can_be_refused);
    case!(an_application_is_decided_once_by_someone_else);
    case!(an_approved_award_takes_its_share);
    case!(a_payment_never_becomes_a_credit);
    case!(a_charge_with_its_own_concession_is_left_and_reported);
    case!(two_scholarships_never_share_a_fee_line);
    case!(a_fixed_sum_is_spent_in_due_order);
    case!(fees_raised_later_are_reached);
    case!(syncing_applies_an_award_to_what_it_missed);
    case!(a_charge_under_a_scholarship_is_held);
    case!(an_award_can_be_taken_back);
    case!(the_budget_and_the_seats_hold);
    case!(two_deciders_at_once_approve_once);
    case!(a_scheme_is_kept_changed_and_removed);
    case!(a_scheme_must_be_fit_to_save);
    case!(the_awards_are_paged_filtered_and_counted);
    case!(another_institution_sees_nothing);
    case!(a_failure_halfway_approves_nothing);
}
