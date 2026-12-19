//! How the books open, change currency and follow bills that are edited and removed.

use http::StatusCode;
use persistence::{ledger, tenant::TenantTx};
use serde_json::json;

use crate::{
    finance_kit::{
        A,
        support::{Reply, join_all},
    },
    fixture::Ledgerfx,
};

/// Six bills for six different students, sent together. Raising a bill takes no lock the others
/// share (a payment takes the receipt counter, which would line the requests up before they reached
/// the books), so they really do arrive at the ledger at the same moment.
async fn six_bills_at_once(f: &Ledgerfx, students: &[String], name: &str) -> Vec<Reply> {
    join_all(students.len(), |i| async move {
        f.keyed(
            "/v1/fees/charges",
            &f.accountant,
            &format!("race-{name}-{i}"),
            &json!({"studentIds": [students[i]], "name": name, "amount": 10_000, "dueDate": "2026-06-01"}),
        )
        .await
    })
    .await
}

pub(crate) async fn the_chart_opens_once_even_when_requests_race(f: &Ledgerfx) {
    assert_eq!(
        f.w().count("select count(*) from ledger_account").await,
        0,
        "nothing is opened before anything is posted"
    );
    let mut students = Vec::new();
    for n in 1..=6_u32 {
        students.push(f.student(n).await);
    }
    // Each account takes a moment to insert, so the six requests are all inside the opening of the
    // chart together.
    f.slow_inserts("ledger_account", 120).await;
    let replies = six_bills_at_once(f, &students, "Tuition").await;
    f.quick_inserts("ledger_account").await;
    for reply in &replies {
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    let ids: Vec<String> =
        sqlx::query_scalar("select id from ledger_account where workspace_id = $1 order by code")
            .bind(A)
            .fetch_all(&f.w().owner)
            .await
            .unwrap();
    assert_eq!(
        ids.first().map(String::as_str),
        Some(format!("acct:{A}:1000").as_str()),
        "the ids are made from the institution and the code, so every opener writes the same rows"
    );
    assert_eq!(
        f.w().count("select count(*) from ledger_account").await,
        12,
        "one chart, opened once"
    );
    assert_eq!(f.journals().await, 6);

    // Entries made together are numbered one after the other: no gap, no repeat, none lost.
    f.slow_inserts("ledger_journal", 80).await;
    let more = six_bills_at_once(f, &students, "Transport").await;
    f.quick_inserts("ledger_journal").await;
    for reply in &more {
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    let seqs: Vec<i64> = sqlx::query_scalar("select seq from ledger_journal order by seq")
        .fetch_all(&f.w().owner)
        .await
        .unwrap();
    assert_eq!(seqs, (1..=12).collect::<Vec<i64>>());
    f.the_books_agree("after the race").await;
    let again = f.w().get("/v1/ledger/accounts", &f.owner).await;
    assert_eq!(again.body["accounts"].as_array().unwrap().len(), 12);
    assert!(
        again.body["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["system"] == json!(true))
    );
}

pub(crate) async fn a_change_of_currency_opens_a_second_set_of_accounts(f: &Ledgerfx) {
    let student = f.student(1).await;
    f.w()
        .charge(A, &student, 1, "Tuition", 50_000, "2026-06-01")
        .await;
    let student = &student;
    let pay = |key: &'static str| async move {
        f.keyed(
            "/v1/fees/payments",
            &f.accountant,
            key,
            &json!({"studentId": student, "amount": 10_000, "method": "cash"}),
        )
        .await
    };
    assert_eq!(pay("usd-payment-1").await.status, StatusCode::CREATED);
    sqlx::query("update workspace set currency = 'EUR' where id = $1")
        .bind(A)
        .execute(&f.w().owner)
        .await
        .unwrap();
    assert_eq!(pay("eur-payment-1").await.status, StatusCode::CREATED);
    assert_eq!(f.w().count("select count(*) from ledger_account").await, 24);
    let nets = f.nets().await;
    assert_eq!((nets["1000"], nets["1000.EUR"]), (10_000, 10_000));
    let trial = f.w().get("/v1/ledger/trial-balance", &f.owner).await;
    assert_eq!(trial.body["balanced"], json!(true), "{}", trial.body);
    let totals = trial.body["totals"].as_array().unwrap();
    let currencies: Vec<&str> = totals
        .iter()
        .map(|t| t["currency"].as_str().unwrap())
        .collect();
    assert_eq!(currencies, ["EUR", "USD"]);
    assert!(totals.iter().all(|t| t["debit"] == t["credit"]));
    // The settings hold whatever the setup wizard sent: small letters and stray spaces are still the
    // same currency; something that is not a currency stops the money before it moves.
    sqlx::query("update workspace set currency = ' usd ' where id = $1")
        .bind(A)
        .execute(&f.w().owner)
        .await
        .unwrap();
    assert_eq!(pay("usd-payment-2").await.status, StatusCode::CREATED);
    assert_eq!(
        f.w().count("select count(*) from ledger_account").await,
        24,
        "the dollar accounts are found again"
    );
    sqlx::query("update workspace set currency = 'Rs' where id = $1")
        .bind(A)
        .execute(&f.w().owner)
        .await
        .unwrap();
    let before = f.footprint().await;
    let stopped = pay("rupee-payment-1").await;
    assert_eq!(
        (stopped.status, stopped.code()),
        (StatusCode::CONFLICT, "ledger-currency"),
        "{}",
        stopped.body
    );
    assert_eq!(
        f.footprint().await,
        before,
        "the payment was not kept either"
    );
    sqlx::query("update workspace set currency = 'EUR' where id = $1")
        .bind(A)
        .execute(&f.w().owner)
        .await
        .unwrap();
    let lines_in_the_wrong_currency = f
        .w()
        .count("select count(*) from ledger_line l join ledger_account a on a.id = l.account_id where a.currency <> l.currency")
        .await;
    assert_eq!(lines_in_the_wrong_currency, 0);
}

async fn patch(f: &Ledgerfx, id: &str, body: serde_json::Value) {
    let reply = f
        .w()
        .patch(&format!("/v1/fees/charges/{id}"), &f.accountant, &body)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

pub(crate) async fn edited_and_removed_charges_follow_in_the_books(f: &Ledgerfx) {
    let student = f.student(1).await;
    let made = f
        .keyed(
            "/v1/fees/charges",
            &f.accountant,
            "charge-edit-1",
            &json!({"studentIds": [student], "name": "Tuition", "amount": 100_000, "dueDate": "2026-06-01"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    let charge: String = sqlx::query_scalar("select id from fee_charge")
        .fetch_one(&f.w().owner)
        .await
        .unwrap();
    assert_eq!(f.journals().await, 1);

    patch(f, &charge, json!({"name": "Tuition, term 1"})).await;
    assert_eq!(f.journals().await, 1, "a new name is not new money");
    patch(
        f,
        &charge,
        json!({"discount": 10_000, "discountNote": "Staff child"}),
    )
    .await;
    patch(f, &charge, json!({"discount": 10_000})).await;
    assert_eq!(f.journals().await, 2, "the same figures twice post once");
    let nets = f.nets().await;
    assert_eq!(
        (nets["1200"], nets["5100"], nets["4000"]),
        (90_000, 10_000, -100_000)
    );
    f.the_books_agree("after the concession").await;

    patch(f, &charge, json!({"amount": 120_000, "discount": 0})).await;
    let nets = f.nets().await;
    assert_eq!(
        (nets["1200"], nets["5100"], nets["4000"]),
        (120_000, 0, -120_000)
    );
    let keys: Vec<String> =
        sqlx::query_scalar("select idempotency_key from ledger_journal order by seq")
            .fetch_all(&f.w().owner)
            .await
            .unwrap();
    assert_eq!(
        keys,
        [
            format!("fee.charge:{charge}"),
            format!("fee.charge:{charge}:2"),
            format!("fee.charge:{charge}:3")
        ]
    );
    f.the_books_agree("after the new amount").await;

    let gone = f
        .w()
        .delete(&format!("/v1/fees/charges/{charge}"), &f.accountant)
        .await;
    assert_eq!(gone.status, StatusCode::OK, "{}", gone.body);
    let nets = f.nets().await;
    assert!(nets.values().all(|net| *net == 0), "{nets:?}");
    f.the_books_agree("after the charge was removed").await;
}

pub(crate) async fn a_funded_charge_that_is_removed_takes_its_scholarship_with_it(f: &Ledgerfx) {
    let student = f.student(1).await;
    let scheme = f
        .w()
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &json!({"name": "Merit", "description": "", "funder": "", "eligibility": "", "kind": "percent", "value": 5000,
                    "chargeNames": [], "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null}),
        )
        .await;
    let award = f
        .w()
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme.body["scheme"]["id"], "studentId": student, "statement": "Top of the class, report seen"}),
        )
        .await;
    let award = award.body["award"]["id"].as_str().unwrap().to_owned();
    let decided = f
        .w()
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            &f.owner,
            &json!({"decision": "approve", "note": ""}),
        )
        .await;
    assert_eq!(decided.status, StatusCode::OK);
    // Raised after the award: the award takes its share the moment the bill exists.
    let made = f
        .keyed(
            "/v1/fees/charges",
            &f.accountant,
            "charge-funded-1",
            &json!({"studentIds": [student], "name": "Tuition", "amount": 80_000, "dueDate": "2026-06-01"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    let nets = f.nets().await;
    assert_eq!((nets["1200"], nets["5100"]), (40_000, 40_000));
    f.the_books_agree("after the funded charge").await;
    let charge: String = sqlx::query_scalar("select id from fee_charge")
        .fetch_one(&f.w().owner)
        .await
        .unwrap();
    let gone = f
        .w()
        .delete(&format!("/v1/fees/charges/{charge}"), &f.accountant)
        .await;
    assert_eq!(gone.status, StatusCode::OK, "{}", gone.body);
    let nets = f.nets().await;
    assert!(nets.values().all(|net| *net == 0), "{nets:?}");
    f.the_books_agree("after it was removed").await;
    let revoked = f
        .w()
        .post(
            &format!("/v1/scholarships/awards/{award}/revoke"),
            &f.owner,
            &json!({"reason": "Left the school"}),
        )
        .await;
    assert_eq!(revoked.status, StatusCode::OK, "{}", revoked.body);
    assert!(f.nets().await.values().all(|net| *net == 0));
}

pub(crate) async fn a_student_who_leaves_takes_their_bills_and_scholarship_with_them(f: &Ledgerfx) {
    let (leaver, stayer) = (f.student(1).await, f.student(2).await);
    let scheme = f
        .w()
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &json!({"name": "Merit", "description": "", "funder": "", "eligibility": "", "kind": "percent", "value": 5000,
                    "chargeNames": [], "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null}),
        )
        .await;
    let award = f
        .w()
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme.body["scheme"]["id"], "studentId": leaver, "statement": "Top of the class, report seen"}),
        )
        .await;
    let award = award.body["award"]["id"].as_str().unwrap().to_owned();
    f.w()
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            &f.owner,
            &json!({"decision": "approve", "note": ""}),
        )
        .await;
    for (student, amount, key) in [
        (&leaver, 100_000, "bill-leaver-1"),
        (&stayer, 30_000, "bill-stayer-1"),
    ] {
        let made = f
            .keyed(
                "/v1/fees/charges",
                &f.accountant,
                key,
                &json!({"studentIds": [student], "name": "Tuition", "amount": amount, "dueDate": "2026-06-01"}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    }
    let nets = f.nets().await;
    assert_eq!(
        (nets["1200"], nets["5100"], nets["4000"]),
        (80_000, 50_000, -130_000)
    );
    let gone = f
        .w()
        .post("/v1/students/delete", &f.owner, &json!({"ids": [leaver]}))
        .await;
    assert_eq!(gone.status, StatusCode::OK, "{}", gone.body);
    let nets = f.nets().await;
    assert_eq!(
        (nets["1200"], nets["5100"], nets["4000"]),
        (30_000, 0, -30_000),
        "only the student who stayed is billed"
    );
    f.the_books_agree("after the student left").await;
}

pub(crate) async fn the_books_are_read_only_after_the_ledger_lock_is_held(f: &Ledgerfx) {
    let student = f.student(1).await;
    let made = f
        .keyed(
            "/v1/fees/charges",
            &f.accountant,
            "charge-lock-1",
            &json!({"studentIds": [student], "name": "Tuition", "amount": 10_000, "dueDate": "2026-06-01"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let charge: String = sqlx::query_scalar("select id from fee_charge")
        .fetch_one(&f.w().owner)
        .await
        .unwrap();

    // Somebody else is posting: the ledger lock is theirs. A change that moves no money still has to
    // look at the books to know that, so it waits its turn instead of reading what may be about to
    // change under it.
    let mut other = TenantTx::begin(&f.w().app_pool, A).await.unwrap();
    ledger::lock_for_posting(other.conn(), A).await.unwrap();
    let path = format!("/v1/fees/charges/{charge}");
    let new_name = json!({"name": "Tuition, term 1"});
    let mut rename = std::pin::pin!(f.w().patch(&path, &f.accountant, &new_name));
    tokio::select! {
        done = &mut rename => panic!("the books were read without the ledger lock: {}", done.status),
        () = tokio::time::sleep(std::time::Duration::from_millis(500)) => {}
    }
    drop(other);
    let done = rename.await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(f.journals().await, 1, "a new name is not new money");
}
