//! The fee structure, charges, ledger and dues end to end: the real router and SQL on a private
//! PostgreSQL, as the unprivileged role with row-level security on. Each case mirrors something the
//! legacy fee code promises (`finance.e2e-spec.ts`, `split-services.e2e-spec.ts`, `services.e2e-spec.ts`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/finance/mod.rs"]
mod finance_kit;

use finance_kit::{A, B, Fx, class, fail_on, fixture, ids, learner, post_with, support};
use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};

const RLS: [&str; 2] = [
    include_str!("../../../../crates/persistence/rls/parts/finance/fees.sql"),
    include_str!("../../../../crates/persistence/rls/parts/finance/scholarships.sql"),
];

const KEY: &str = "Idempotency-Key";
const FIVE: &str = "00000000-0000-4000-a000-000000000005";
const SIX: &str = "00000000-0000-4000-a000-000000000006";

async fn fx(server: &TempPostgres) -> Fx {
    fixture(server, &RLS).await
}

fn item(name: &str) -> Value {
    json!({"name": name, "amount": 500_000, "dueDate": "2026-04-01"})
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    let id = "3f2c1a9e-0000-4000-8000-000000000001";
    let student = format!("/v1/fees/students/{id}");
    let reads = ["/v1/fees/dues", "/v1/fees/items", student.as_str()];
    for path in reads {
        assert_ne!(
            w.get(path, &f.accountant).await.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
        for denied in [&f.teacher, &f.guardian] {
            assert_eq!(
                w.get(path, denied).await.status,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
        assert_eq!(
            w.call("GET", path, None, &[], None).await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    let item_path = format!("/v1/fees/items/{id}");
    for (method, path) in [
        ("POST", "/v1/fees/items".to_owned()),
        ("POST", "/v1/fees/charges".to_owned()),
        ("POST", format!("{item_path}/charge")),
    ] {
        for denied in [&f.teacher, &f.guardian, &f.front_desk] {
            let reply = w
                .call(method, &path, Some(denied), &[], Some(&json!({})))
                .await;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
        }
    }
    for denied in [&f.teacher, &f.guardian, &f.front_desk] {
        assert_eq!(
            w.patch(&item_path, denied, &json!({})).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.patch(&format!("/v1/fees/charges/{id}"), denied, &json!({}))
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.delete(&item_path, denied).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            w.delete(&format!("/v1/fees/charges/{id}"), denied)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
}

async fn fee_items_lifecycle(f: &Fx) {
    let w = &f.world;
    let (five, _) = class(w, A, FIVE, "Class 5", 5, &[]).await;
    let (six, _) = class(w, A, SIX, "Class 6", 6, &[]).await;

    // For every student, for one class, for several at once.
    let all = w
        .post("/v1/fees/items", &f.accountant, &item("Admission"))
        .await;
    assert_eq!(all.status, StatusCode::CREATED, "{}", all.body);
    assert_eq!(all.body["items"][0]["classId"], Value::Null);
    assert_eq!(all.body["items"][0]["className"], Value::Null);
    assert_eq!(all.body["items"][0]["charged"], 0);
    let mut one = item("Tuition");
    one["classId"] = json!(five);
    assert_eq!(
        w.post("/v1/fees/items", &f.accountant, &one).await.status,
        StatusCode::CREATED
    );
    let mut many = item("Lab");
    many["classIds"] = json!([six, five, six]);
    let made = w.post("/v1/fees/items", &f.accountant, &many).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(
        ids(&made, "items", "classId"),
        [six.clone(), five.clone()],
        "one line per class named, each once, in the order named"
    );

    // Everyone's lines first, then by class order and due date.
    let list = w.get("/v1/fees/items", &f.accountant).await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(
        ids(&list, "items", "name"),
        ["Admission", "Lab", "Tuition", "Lab"],
        "{}",
        list.body
    );
    assert_eq!(list.body["items"][1]["className"], "Class 5");

    // The same fee twice for a class, or for everyone, is refused in words.
    let again = w
        .post("/v1/fees/items", &f.accountant, &item("ADMISSION"))
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(
        again.body["message"],
        "That fee already exists for: every {person}."
    );
    let mut twice = item("lab");
    twice["classIds"] = json!([five, six]);
    let refused = w.post("/v1/fees/items", &f.accountant, &twice).await;
    assert_eq!(refused.status, StatusCode::CONFLICT);
    assert_eq!(
        refused.body["message"].as_str().unwrap().split(": ").next(),
        Some("That fee already exists for")
    );
    assert_eq!(
        w.get("/v1/fees/items", &f.accountant).await.body["items"]
            .as_array()
            .unwrap()
            .len(),
        4,
        "all the lines are added or none are"
    );

    // Sentences.
    let said = |reply: &support::Reply| reply.body["message"].as_str().unwrap().to_owned();
    for (body, sentence) in [
        (
            json!({"amount": 5, "dueDate": "2026-04-01"}),
            "Keep the name under 80 characters.",
        ),
        (
            json!({"name": " ", "amount": 5, "dueDate": "2026-04-01"}),
            "Give the fee a name.",
        ),
        (
            json!({"name": "x", "amount": 0, "dueDate": "2026-04-01"}),
            "Enter an amount above zero.",
        ),
        (
            json!({"name": "x", "amount": 5, "dueDate": "1999-04-01"}),
            "Choose the date it falls due.",
        ),
        (
            json!({"name": "x", "amount": 5, "dueDate": "2026-04-01", "classIds": []}),
            "Choose at least one {group}.",
        ),
        (
            json!({"name": "x", "amount": 5, "dueDate": "2026-04-01", "classId": "nope"}),
            "Choose one of the {group.many}.",
        ),
        (
            json!({"name": "x", "amount": 5, "dueDate": "2026-04-01", "classId": "3f2c1a9e-0000-4000-8000-000000000009"}),
            "That {group} was not found.",
        ),
    ] {
        let reply = w.post("/v1/fees/items", &f.accountant, &body).await;
        assert_eq!(said(&reply), sentence, "{body}");
    }

    // Changing a line: its words, its class, back to everyone; a blank class leaves it alone.
    let tuition = ids(&list, "items", "id")[2].clone();
    let path = format!("/v1/fees/items/{tuition}");
    let changed = w
        .patch(
            &path,
            &f.accountant,
            &json!({"name": "Tuition fee", "amount": 650_000}),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    assert_eq!(changed.body["item"]["amount"], 650_000);
    let kept = w.patch(&path, &f.accountant, &json!({"classId": ""})).await;
    assert_eq!(
        kept.body["item"]["classId"], five,
        "a blank class is not a change"
    );
    let moved = w
        .patch(&path, &f.accountant, &json!({"classId": six}))
        .await;
    assert_eq!(moved.body["item"]["className"], "Class 6");
    let everyone = w
        .patch(&path, &f.accountant, &json!({"classId": null}))
        .await;
    assert_eq!(everyone.body["item"]["classId"], Value::Null);
    let taken = w
        .patch(&path, &f.accountant, &json!({"name": "admission"}))
        .await;
    assert_eq!(
        taken.status,
        StatusCode::CONFLICT,
        "now it is the same fee as the admission line"
    );
    assert_eq!(
        taken.body["message"],
        "That fee already exists for that {group}."
    );
    let unknown = w
        .patch(
            "/v1/fees/items/3f2c1a9e-0000-4000-8000-000000000009",
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(
        (unknown.status, unknown.body["message"].as_str()),
        (StatusCode::NOT_FOUND, Some("That fee was not found."))
    );
    assert_eq!(
        w.patch("/v1/fees/items/not-an-id", &f.accountant, &json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    // Removing a line keeps the charges raised from it.
    let student = learner(w, A, 1, "Asha", Some(&six), None, "active").await;
    let run = w
        .post(
            &format!("/v1/fees/items/{tuition}/charge"),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(run.body["charged"], 1, "{}", run.body);
    assert_eq!(w.delete(&path, &f.accountant).await.status, StatusCode::OK);
    assert_eq!(
        w.delete(&path, &f.accountant).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.count("select count(*) from fee_charge where fee_item_id is null")
            .await,
        1
    );
    let ledger = w
        .get(&format!("/v1/fees/students/{student}"), &f.accountant)
        .await;
    assert_eq!(ledger.body["charges"][0]["name"], "Tuition fee");
    assert_eq!(ledger.body["charges"][0]["feeItemId"], Value::Null);
}

async fn charging_a_line(f: &Fx) {
    let w = &f.world;
    let (five, _) = class(w, A, FIVE, "Class 5", 5, &[]).await;
    let (six, _) = class(w, A, SIX, "Class 6", 6, &[]).await;
    let asha = learner(w, A, 1, "Asha", Some(&five), None, "active").await;
    learner(w, A, 2, "Ravi", Some(&five), None, "active").await;
    learner(w, A, 3, "Meena", Some(&six), None, "active").await;
    learner(w, A, 4, "Old", Some(&five), None, "former").await;
    let mut line = item("Tuition");
    line["classId"] = json!(five);
    let made = w.post("/v1/fees/items", &f.accountant, &line).await;
    let id = made.body["items"][0]["id"].as_str().unwrap().to_owned();
    let path = format!("/v1/fees/items/{id}/charge");

    let dry = w.post(&path, &f.accountant, &json!({"dryRun": true})).await;
    assert_eq!(dry.status, StatusCode::OK, "{}", dry.body);
    assert_eq!(
        (
            &dry.body["students"],
            &dry.body["charged"],
            &dry.body["skipped"]
        ),
        (&json!(2), &json!(2), &json!(0))
    );
    assert_eq!(
        w.count("select count(*) from fee_charge").await,
        0,
        "a dry run writes nothing"
    );

    let first = w.post(&path, &f.accountant, &json!({})).await;
    assert_eq!(
        (
            &first.body["students"],
            &first.body["charged"],
            &first.body["skipped"]
        ),
        (&json!(2), &json!(2), &json!(0))
    );
    let ledger = w
        .get(&format!("/v1/fees/students/{asha}"), &f.accountant)
        .await;
    let charge = &ledger.body["charges"][0];
    assert_eq!(
        (&charge["name"], &charge["amount"], &charge["dueDate"]),
        (&json!("Tuition"), &json!(500_000), &json!("2026-04-01"))
    );
    assert_eq!(charge["feeItemId"], id);
    assert_eq!(w.count("select count(*) from fee_charge where student_id in (select id from student where status = 'former')").await, 0);

    // Running it again picks up whoever joined since, and charges nobody twice.
    learner(w, A, 5, "Late", Some(&five), None, "active").await;
    let second = w.post(&path, &f.accountant, &json!({})).await;
    assert_eq!(
        (
            &second.body["students"],
            &second.body["charged"],
            &second.body["skipped"]
        ),
        (&json!(3), &json!(1), &json!(2))
    );
    let items = w.get("/v1/fees/items", &f.accountant).await;
    assert_eq!(items.body["items"][0]["charged"], 3);

    // Two runs at once charge each student once.
    learner(w, A, 6, "Racer", Some(&five), None, "active").await;
    learner(w, A, 7, "Racer", Some(&five), None, "active").await;
    let runs = support::join_all(4, |_| async {
        w.post(&path, &f.accountant, &json!({})).await
    })
    .await;
    let charged: i64 = runs
        .iter()
        .map(|r| r.body["charged"].as_i64().unwrap())
        .sum();
    assert_eq!(
        charged,
        2,
        "{:?}",
        runs.iter().map(|r| &r.body).collect::<Vec<_>>()
    );
    assert_eq!(w.count("select count(*) from fee_charge").await, 5);

    // A line for everyone reaches every active student, whatever the class.
    let all = w
        .post("/v1/fees/items", &f.accountant, &item("Admission"))
        .await;
    let all_id = all.body["items"][0]["id"].as_str().unwrap().to_owned();
    let everyone = w
        .post(
            &format!("/v1/fees/items/{all_id}/charge"),
            &f.accountant,
            &json!({"dryRun": true}),
        )
        .await;
    assert_eq!(everyone.body["students"], 6);
    let bad = w
        .post(&path, &f.accountant, &json!({"dryRun": "yes"}))
        .await;
    assert_eq!(bad.body["message"], "dryRun must be a boolean value");
}

async fn charges_lifecycle(f: &Fx) {
    let w = &f.world;
    let (five, _) = class(w, A, FIVE, "Class 5", 5, &[]).await;
    let asha = learner(w, A, 1, "Asha", Some(&five), None, "active").await;
    let ravi = learner(w, A, 2, "Ravi", Some(&five), None, "active").await;
    let bill = json!({"studentIds": [asha, ravi, asha], "name": "  Library   fine ", "amount": 5000, "dueDate": "2026-05-01"});
    let made = w.post("/v1/fees/charges", &f.accountant, &bill).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(
        made.body,
        json!({"created": 2}),
        "a student named twice is charged once"
    );
    let ledger = w
        .get(&format!("/v1/fees/students/{asha}"), &f.accountant)
        .await;
    let charge = ledger.body["charges"][0].clone();
    assert_eq!(charge["name"], "Library fine");
    assert_eq!(
        (&charge["paid"], &charge["balance"], &charge["discount"]),
        (&json!(0), &json!(5000), &json!(0))
    );
    let id = charge["id"].as_str().unwrap().to_owned();
    let path = format!("/v1/fees/charges/{id}");

    let said = |reply: &support::Reply| reply.body["message"].as_str().unwrap().to_owned();
    let stranger = "3f2c1a9e-0000-4000-8000-000000000009";
    for (body, status, sentence) in [
        (
            json!({"studentIds": [], "name": "x", "amount": 5, "dueDate": "2026-05-01"}),
            400,
            "Choose at least one {person}.",
        ),
        (
            json!({"studentIds": [stranger], "name": "x", "amount": 5, "dueDate": "2026-05-01"}),
            404,
            "One of those {person.many} was not found.",
        ),
        (
            json!({"studentIds": [asha], "name": "x", "amount": 5, "dueDate": "2026-05-01", "discount": 6}),
            400,
            "The discount cannot be more than the amount.",
        ),
        (
            json!({"studentIds": [asha], "name": "x", "amount": 5, "dueDate": "1999-05-01"}),
            400,
            "Choose the date it falls due.",
        ),
        (
            json!({"studentIds": [asha], "name": "x", "amount": 5, "dueDate": "2026-05-01", "discount": -1}),
            400,
            "Enter the discount as an amount.",
        ),
    ] {
        let reply = w.post("/v1/fees/charges", &f.accountant, &body).await;
        assert_eq!(
            (reply.status.as_u16(), said(&reply)),
            (status, sentence.to_owned()),
            "{body}"
        );
    }
    assert_eq!(
        w.count("select count(*) from fee_charge").await,
        2,
        "a refused request raises nothing"
    );

    // A concession is a note beside an amount; no concession, no note.
    let eased = w
        .patch(
            &path,
            &f.accountant,
            &json!({"discount": 1000, "discountNote": "  staff  child "}),
        )
        .await;
    assert_eq!(eased.status, StatusCode::OK, "{}", eased.body);
    assert_eq!(
        (
            &eased.body["charge"]["discount"],
            &eased.body["charge"]["discountNote"],
            &eased.body["charge"]["balance"]
        ),
        (&json!(1000), &json!("staff child"), &json!(4000))
    );
    let cleared = w
        .patch(
            &path,
            &f.accountant,
            &json!({"discount": 0, "discountNote": "kept?"}),
        )
        .await;
    assert_eq!(cleared.body["charge"]["discountNote"], "");
    assert_eq!(
        said(
            &w.patch(&path, &f.accountant, &json!({"discount": 6000}))
                .await
        ),
        "The discount cannot be more than the amount."
    );
    assert_eq!(
        said(
            &w.patch(&path, &f.accountant, &json!({"discount": null}))
                .await
        ),
        "Enter the discount as an amount."
    );
    let renamed = w
        .patch(
            &path,
            &f.accountant,
            &json!({"name": "Fine", "dueDate": "2026-06-01"}),
        )
        .await;
    assert_eq!(
        (
            &renamed.body["charge"]["name"],
            &renamed.body["charge"]["dueDate"]
        ),
        (&json!("Fine"), &json!("2026-06-01"))
    );

    // Money taken against it limits what can change; a voided payment no longer counts.
    let paid = w
        .post(
            "/v1/fees/payments",
            &f.accountant,
            &json!({"studentId": asha, "amount": 3000, "method": "cash"}),
        )
        .await;
    assert_eq!(paid.status, StatusCode::CREATED, "{}", paid.body);
    let cut = w
        .patch(&path, &f.accountant, &json!({"amount": 2000}))
        .await;
    assert_eq!(cut.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        said(&cut),
        "Payments already recorded cover more than that. Void a payment first, or keep the amount."
    );
    assert_eq!(
        w.patch(&path, &f.accountant, &json!({"amount": 3000}))
            .await
            .body["charge"]["status"],
        "paid"
    );
    let blocked = w.delete(&path, &f.owner).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&blocked),
        "Payments are recorded against this charge. Void them before removing it."
    );
    let receipt = paid.body["receipt"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        w.post(
            &format!("/v1/fees/payments/{receipt}/void"),
            &f.owner,
            &json!({"reason": "mistake"})
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(
        w.patch(&path, &f.accountant, &json!({"amount": 2000}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        w.delete(&path, &f.owner).await.body,
        json!({"status": "ok"})
    );
    assert_eq!(
        w.delete(&path, &f.owner).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(w.count("select count(*) from fee_charge").await, 1);
    assert_eq!(
        w.count("select count(*) from fee_payment_line where charge_id is null")
            .await,
        1,
        "the voided receipt keeps its line"
    );
}

async fn a_retried_charge_is_not_a_second_bill(f: &Fx) {
    let w = &f.world;
    let (five, _) = class(w, A, FIVE, "Class 5", 5, &[]).await;
    let asha = learner(w, A, 1, "Asha", Some(&five), None, "active").await;
    let ravi = learner(w, A, 2, "Ravi", Some(&five), None, "active").await;
    let body =
        json!({"studentIds": [asha, ravi], "name": "Trip", "amount": 900, "dueDate": "2026-05-01"});
    let first = post_with(
        w,
        "/v1/fees/charges",
        &f.accountant,
        &[(KEY, "attempt-0001")],
        &body,
    )
    .await;
    assert_eq!(first.status, StatusCode::CREATED);
    for _ in 0..2 {
        let retry = post_with(
            w,
            "/v1/fees/charges",
            &f.accountant,
            &[(KEY, "attempt-0001")],
            &body,
        )
        .await;
        assert_eq!(retry.status, StatusCode::OK);
        assert_eq!(retry.headers["idempotent-replay"], "true");
        assert_eq!(retry.body, json!({"created": 2}));
    }
    assert_eq!(w.count("select count(*) from fee_charge").await, 2);
    // The same students in another order are the same attempt; other content is not.
    let reordered =
        json!({"studentIds": [ravi, asha], "name": "Trip", "amount": 900, "dueDate": "2026-05-01"});
    assert_eq!(
        post_with(
            w,
            "/v1/fees/charges",
            &f.accountant,
            &[(KEY, "attempt-0001")],
            &reordered
        )
        .await
        .status,
        StatusCode::OK
    );
    let other =
        json!({"studentIds": [asha, ravi], "name": "Trip", "amount": 901, "dueDate": "2026-05-01"});
    let clash = post_with(
        w,
        "/v1/fees/charges",
        &f.accountant,
        &[(KEY, "attempt-0001")],
        &other,
    )
    .await;
    assert_eq!(
        (clash.status, clash.code()),
        (StatusCode::CONFLICT, "idempotency-key-reused")
    );
    assert_eq!(
        post_with(
            w,
            "/v1/fees/charges",
            &f.accountant,
            &[(KEY, "short")],
            &body
        )
        .await
        .status,
        StatusCode::BAD_REQUEST
    );
    // Another attempt is another bill; the same key in another institution is another attempt.
    assert_eq!(
        post_with(
            w,
            "/v1/fees/charges",
            &f.accountant,
            &[(KEY, "attempt-0002")],
            &body
        )
        .await
        .status,
        StatusCode::CREATED
    );
    assert_eq!(w.count("select count(*) from fee_charge").await, 4);

    // The same attempt sent six times at once bills once.
    let racing =
        json!({"studentIds": [asha], "name": "Race", "amount": 10, "dueDate": "2026-05-01"});
    let replies = support::join_all(6, |_| async {
        post_with(
            w,
            "/v1/fees/charges",
            &f.accountant,
            &[(KEY, "attempt-race1")],
            &racing,
        )
        .await
    })
    .await;
    assert!(
        replies.iter().all(|r| r.status.is_success()),
        "{:?}",
        replies.iter().map(|r| r.status).collect::<Vec<_>>()
    );
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        w.count("select count(*) from fee_charge where name = 'Race'")
            .await,
        1
    );
}

async fn the_ledger_and_the_dues(f: &Fx) {
    let w = &f.world;
    let (five, sections) = class(w, A, FIVE, "Class 5", 5, &[("sec-five-a", "A")]).await;
    let (six, _) = class(w, A, SIX, "Class 6", 6, &[]).await;
    let asha = learner(w, A, 1, "Asha", Some(&five), Some(&sections[0]), "active").await;
    let ravi = learner(w, A, 2, "Ravi", Some(&six), None, "active").await;
    let meena = learner(w, A, 3, "Meena", None, None, "active").await;
    let _unbilled = learner(w, A, 4, "Quiet", Some(&five), None, "active").await;
    sqlx::query("insert into guardian (id, student_id, name, relation, phone, is_primary) values ('g1', $1, 'Mr Rao', 'father', '98765', true), ('g2', $1, 'Mrs Rao', 'mother', '', false)")
        .bind(&asha)
        .execute(&w.owner)
        .await
        .unwrap();
    w.charge(A, &asha, 1, "Tuition term 1", 3000, "2026-01-10")
        .await;
    w.charge(A, &asha, 2, "Tuition term 2", 4000, "2099-02-10")
        .await;
    w.charge(A, &ravi, 3, "Tuition term 1", 3000, "2026-01-10")
        .await;
    w.charge(A, &meena, 4, "Bus", 500, "2099-03-01").await;
    w.charge(B, &w.student(B, 90).await, 5, "Other", 999, "2026-01-10")
        .await;
    let pay = |student: &str, amount: i64| json!({"studentId": student, "amount": amount, "method": "cash", "paidOn": "2026-01-12"});
    let receipt = w
        .post("/v1/fees/payments", &f.accountant, &pay(&asha, 3000))
        .await;
    assert_eq!(receipt.status, StatusCode::CREATED, "{}", receipt.body);
    w.post("/v1/fees/payments", &f.accountant, &pay(&ravi, 1000))
        .await;

    let ledger = w
        .get(&format!("/v1/fees/students/{asha}"), &f.accountant)
        .await;
    assert_eq!(ledger.status, StatusCode::OK, "{}", ledger.body);
    assert_eq!(ledger.body["currency"], "USD");
    assert_eq!(
        ledger.body["student"],
        json!({
            "id": asha, "firstName": "Asha", "lastName": "Rao", "admissionNumber": "AD-1",
            "classId": five, "className": "Class 5", "sectionName": "A",
            "guardianName": "Mr Rao", "guardianPhone": "98765"
        })
    );
    let charges = ledger.body["charges"].as_array().unwrap();
    assert_eq!(charges.len(), 2);
    assert_eq!(
        (
            &charges[0]["name"],
            &charges[0]["paid"],
            &charges[0]["balance"],
            &charges[0]["status"]
        ),
        (
            &json!("Tuition term 1"),
            &json!(3000),
            &json!(0),
            &json!("paid")
        )
    );
    assert_eq!(
        (&charges[1]["status"], &charges[1]["balance"]),
        (&json!("unpaid"), &json!(4000))
    );
    assert_eq!(ledger.body["payments"][0]["amount"], 3000);
    assert_eq!(ledger.body["payments"].as_array().unwrap().len(), 1);
    let ravi_ledger = w
        .get(&format!("/v1/fees/students/{ravi}"), &f.accountant)
        .await;
    assert_eq!(
        ravi_ledger.body["charges"][0]["status"], "overdue",
        "owed after its date, though part was paid"
    );
    assert_eq!(ravi_ledger.body["student"]["guardianName"], Value::Null);
    assert_eq!(
        w.get(
            &format!("/v1/fees/students/{}", w.student(B, 91).await),
            &f.accountant
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.get("/v1/fees/students/not-an-id", &f.accountant)
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    // The dues: who owes most first, each with their next date; a paid student is listed as paid.
    let dues = w.get("/v1/fees/dues", &f.accountant).await;
    assert_eq!(dues.status, StatusCode::OK, "{}", dues.body);
    assert_eq!(dues.body["total"], 3);
    assert_eq!(ids(&dues, "dues", "firstName"), ["Asha", "Ravi", "Meena"]);
    let first = &dues.body["dues"][0];
    assert_eq!(
        (
            &first["charged"],
            &first["paid"],
            &first["balance"],
            &first["overdue"],
            &first["nextDue"],
            &first["status"]
        ),
        (
            &json!(7000),
            &json!(3000),
            &json!(4000),
            &json!(0),
            &json!("2099-02-10"),
            &json!("due")
        )
    );
    assert_eq!(
        (
            &dues.body["dues"][1]["status"],
            &dues.body["dues"][1]["overdue"]
        ),
        (&json!("overdue"), &json!(2000))
    );
    let by_name = w.get("/v1/fees/dues?sort=name", &f.accountant).await;
    assert_eq!(
        ids(&by_name, "dues", "firstName"),
        ["Asha", "Meena", "Ravi"]
    );
    let by_date = w.get("/v1/fees/dues?sort=due", &f.accountant).await;
    assert_eq!(
        ids(&by_date, "dues", "firstName"),
        ["Ravi", "Asha", "Meena"]
    );
    let overdue = w.get("/v1/fees/dues?status=overdue", &f.accountant).await;
    assert_eq!(
        (
            overdue.body["total"].as_i64(),
            ids(&overdue, "dues", "firstName")
        ),
        (Some(1), vec!["Ravi".to_owned()])
    );
    assert_eq!(
        w.get("/v1/fees/dues?status=paid", &f.accountant).await.body["total"],
        0
    );
    let in_class = w
        .get(&format!("/v1/fees/dues?classId={six}"), &f.accountant)
        .await;
    assert_eq!(ids(&in_class, "dues", "firstName"), ["Ravi"]);
    assert_eq!(in_class.body["dues"][0]["className"], "Class 6");
    let search = w.get("/v1/fees/dues?q=asha%20rao", &f.accountant).await;
    assert_eq!(ids(&search, "dues", "firstName"), ["Asha"]);
    assert_eq!(
        w.get("/v1/fees/dues?q=AD-3", &f.accountant).await.body["total"],
        1
    );
    let page = w.get("/v1/fees/dues?limit=1&offset=1", &f.accountant).await;
    assert_eq!(
        (page.body["total"].as_i64(), ids(&page, "dues", "firstName")),
        (Some(3), vec!["Ravi".to_owned()])
    );
    for (query, sentence) in [
        ("limit=0", "limit must not be less than 1"),
        (
            "status=late",
            "status must be one of the following values: due, overdue, paid",
        ),
        ("classId=x", "classId must be a UUID"),
    ] {
        let reply = w
            .get(&format!("/v1/fees/dues?{query}"), &f.accountant)
            .await;
        assert_eq!(
            (reply.status, reply.body["message"].as_str()),
            (StatusCode::BAD_REQUEST, Some(sentence))
        );
    }

    // Voiding a receipt puts the money back on the dues.
    let id = receipt.body["receipt"]["id"].as_str().unwrap();
    let voided = w
        .post(
            &format!("/v1/fees/payments/{id}/void"),
            &f.owner,
            &json!({"reason": "wrong student"}),
        )
        .await;
    assert_eq!(voided.status, StatusCode::OK, "{}", voided.body);
    let after = w.get("/v1/fees/dues?sort=name", &f.accountant).await;
    assert_eq!(after.body["dues"][0]["balance"], 7000);
    let again = w
        .get(&format!("/v1/fees/students/{asha}"), &f.accountant)
        .await;
    assert_eq!(
        (
            &again.body["charges"][0]["paid"],
            &again.body["charges"][0]["balance"],
            &again.body["charges"][0]["status"]
        ),
        (&json!(0), &json!(3000), &json!("overdue")),
        "a voided receipt no longer counts on the ledger"
    );
    assert!(
        !again.body["payments"][0]["voidedAt"].is_null(),
        "the receipt stays on the list, marked voided"
    );
}

async fn another_institution_sees_nothing(f: &Fx) {
    let w = &f.world;
    let (five, _) = class(w, A, FIVE, "Class 5", 5, &[]).await;
    let asha = learner(w, A, 1, "Asha", Some(&five), None, "active").await;
    let mut line = item("Tuition");
    line["classId"] = json!(five);
    let made = w.post("/v1/fees/items", &f.accountant, &line).await;
    let item_id = made.body["items"][0]["id"].as_str().unwrap().to_owned();
    let charge = w.charge(A, &asha, 1, "Tuition", 3000, "2026-01-10").await;

    let answers = [
        w.get(&format!("/v1/fees/students/{asha}"), &f.owner_b)
            .await,
        w.patch(
            &format!("/v1/fees/items/{item_id}"),
            &f.owner_b,
            &json!({"name": "Mine"}),
        )
        .await,
        w.delete(&format!("/v1/fees/items/{item_id}"), &f.owner_b)
            .await,
        w.post(
            &format!("/v1/fees/items/{item_id}/charge"),
            &f.owner_b,
            &json!({}),
        )
        .await,
        w.patch(
            &format!("/v1/fees/charges/{charge}"),
            &f.owner_b,
            &json!({"amount": 1}),
        )
        .await,
        w.delete(&format!("/v1/fees/charges/{charge}"), &f.owner_b)
            .await,
        w.post(
            "/v1/fees/charges",
            &f.owner_b,
            &json!({"studentIds": [asha], "name": "x", "amount": 5, "dueDate": "2026-05-01"}),
        )
        .await,
    ];
    for reply in answers {
        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "another institution's id is not found, never forbidden: {}",
            reply.body
        );
    }
    let mut mine = item("Tuition");
    mine["classId"] = json!(five);
    let theirs = w.post("/v1/fees/items", &f.owner_b, &mine).await;
    assert_eq!(
        theirs.status,
        StatusCode::NOT_FOUND,
        "a class of another institution is not found"
    );
    assert_eq!(
        w.get("/v1/fees/items", &f.owner_b).await.body,
        json!({"items": []})
    );
    assert_eq!(w.get("/v1/fees/dues", &f.owner_b).await.body["total"], 0);
    assert_eq!(w.count("select count(*) from fee_charge").await, 1);
    assert_eq!(w.count("select amount from fee_charge").await, 3000);

    // With the policies off the application still keeps the institutions apart.
    let bare = w.without_rls();
    assert_eq!(
        bare.get(&format!("/v1/fees/students/{asha}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.delete(&format!("/v1/fees/charges/{charge}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.get("/v1/fees/items", &f.owner_b).await.body,
        json!({"items": []})
    );
    assert_eq!(bare.get("/v1/fees/dues", &f.owner_b).await.body["total"], 0);
    assert_eq!(
        bare.patch(
            &format!("/v1/fees/items/{item_id}"),
            &f.owner_b,
            &json!({"name": "Mine"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bare.post(
            "/v1/fees/charges",
            &f.owner_b,
            &json!({"studentIds": [asha], "name": "x", "amount": 5, "dueDate": "2026-05-01"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
}

async fn a_failure_halfway_changes_nothing(f: &Fx) {
    let w = &f.world;
    let (five, _) = class(w, A, FIVE, "Class 5", 5, &[]).await;
    let asha = learner(w, A, 1, "Asha", Some(&five), None, "active").await;
    let ravi = learner(w, A, 2, "Ravi", Some(&five), None, "active").await;
    fail_on(w, "fee_charge", "student_id", &ravi).await;
    let body =
        json!({"studentIds": [asha, ravi], "name": "Trip", "amount": 900, "dueDate": "2026-05-01"});
    let reply = post_with(
        w,
        "/v1/fees/charges",
        &f.accountant,
        &[(KEY, "attempt-boom1")],
        &body,
    )
    .await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        !reply.body.to_string().contains("forced failure"),
        "the database's words stay in the log"
    );
    assert_eq!(
        w.count("select count(*) from fee_charge").await,
        0,
        "no student was billed"
    );
    assert_eq!(
        w.count("select count(*) from idempotency_key").await,
        0,
        "the attempt is not remembered"
    );
    // Charging a line fails the same way: nobody before the failing student is charged either.
    let made = w
        .post("/v1/fees/items", &f.accountant, &item("Admission"))
        .await;
    let id = made.body["items"][0]["id"].as_str().unwrap();
    let run = w
        .post(
            &format!("/v1/fees/items/{id}/charge"),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(run.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(w.count("select count(*) from fee_charge").await, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn fee_structure_charges_ledger_and_dues_end_to_end() {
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
    case!(fee_items_lifecycle);
    case!(charging_a_line);
    case!(charges_lifecycle);
    case!(a_retried_charge_is_not_a_second_bill);
    case!(the_ledger_and_the_dues);
    case!(another_institution_sees_nothing);
    case!(a_failure_halfway_changes_nothing);
}
