//! A failure after the business write keeps neither the business rows nor the entries.

use http::StatusCode;
use serde_json::json;

use crate::{
    finance_kit::{A, fail_on},
    fixture::Ledgerfx,
    scenario::the_year,
};

/// Every table a request could have written, as counts and sums.
async fn everything(f: &Ledgerfx) -> Vec<i64> {
    let mut seen = f.footprint().await;
    for sql in [
        "select count(*) from fee_payment where voided_at is not null",
        "select count(*) from fee_refund where status = 'approved'",
        "select count(*) from pay_run where status = 'posted'",
        "select count(*) from scholarship_award where status = 'approved'",
        "select coalesce(sum(discount), 0) from fee_charge",
        "select count(*) from ledger_sequence where last_seq > 0",
        "select coalesce(max(last_seq), 0) from ledger_sequence",
        "select coalesce(sum(amount), 0) from fee_charge",
        "select count(*) from student",
        "select count(*) from data_import",
        "select count(*) from canteen_enrolment",
        "select count(*) from library_loan where returned_on is not null",
        "select count(*) from scholarship_adjustment where reversed_at is not null",
        "select count(*) from scholarship_award where status = 'revoked'",
        "select coalesce(sum(amount), 0) from scholarship_adjustment",
    ] {
        seen.push(f.w().count(sql).await);
    }
    seen
}

pub(crate) async fn a_failure_after_the_business_write_keeps_nothing(f: &Ledgerfx) {
    let year = the_year(f).await;
    let student = f.student(9).await;
    let owing = f.student(10).await;
    let charged = f
        .keyed(
            "/v1/fees/charges",
            &f.accountant,
            "charge-s10-tuition",
            &json!({"studentIds": [owing], "name": "Tuition", "amount": 40_000, "dueDate": "2026-06-01"}),
        )
        .await;
    assert_eq!(charged.status, StatusCode::CREATED);
    let payment: String =
        sqlx::query_scalar("select id from fee_payment where student_id = $1 limit 1")
            .bind(&year.s2)
            .fetch_one(&f.w().owner)
            .await
            .unwrap();
    let spare = f
        .keyed(
            "/v1/fees/payments",
            &f.accountant,
            "pay-s10-spare",
            &json!({"studentId": owing, "amount": 5_000, "method": "cash"}),
        )
        .await;
    let spare = spare.body["receipt"]["id"].as_str().unwrap().to_owned();
    let asked = f
        .w()
        .post(
            &format!("/v1/fees/payments/{payment}/refunds"),
            &f.accountant,
            &json!({"amount": 5_000, "reason": "A second refund"}),
        )
        .await;
    assert_eq!(asked.status, StatusCode::OK);
    let refund: String = sqlx::query_scalar("select id from fee_refund where status = 'pending'")
        .fetch_one(&f.w().owner)
        .await
        .unwrap();
    let scheme = f
        .w()
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &json!({"name": "Bursary", "description": "", "funder": "", "eligibility": "", "kind": "fixed", "value": 1_000,
                    "chargeNames": [], "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null}),
        )
        .await;
    let award = f
        .w()
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme.body["scheme"]["id"], "studentId": owing, "statement": "Needs support, letter seen"}),
        )
        .await;
    let award = award.body["award"]["id"].as_str().unwrap().to_owned();
    let run = f
        .w()
        .post(
            "/v1/payroll/runs",
            &f.owner,
            &json!({"year": 2026, "month": 2}),
        )
        .await;
    let run = run.body["run"]["id"].as_str().unwrap().to_owned();
    for (step, who) in [("review", &f.b), ("approve", &f.c)] {
        let moved = f
            .w()
            .post(&format!("/v1/payroll/runs/{run}/{step}"), who, &json!({}))
            .await;
        assert_eq!(moved.status, StatusCode::OK, "{}", moved.body);
    }
    let dish: String = sqlx::query_scalar("select id from canteen_item limit 1")
        .fetch_one(&f.w().owner)
        .await
        .unwrap();

    let before = everything(f).await;
    // The failure comes at the last line the request writes, and again at its last outbox row.
    for (table, column, value) in [
        ("ledger_line", "workspace_id", A),
        ("outbox_event", "topic", "ledger.posted"),
    ] {
        fail_on(f.w(), table, column, value).await;
        let attempts: Vec<(&str, crate::finance_kit::support::Reply)> = vec![
            (
                "a payment",
                f.keyed("/v1/fees/payments", &f.accountant, "pay-s9-never", &json!({"studentId": owing, "amount": 1_000, "method": "cash"})).await,
            ),
            (
                "a charge",
                f.keyed("/v1/fees/charges", &f.accountant, "charge-s9-never", &json!({"studentIds": [student], "name": "Trip", "amount": 900, "dueDate": "2026-06-01"})).await,
            ),
            (
                "a void",
                f.w().post(&format!("/v1/fees/payments/{spare}/void"), &f.owner, &json!({"reason": "Entered by mistake"})).await,
            ),
            (
                "a refund approved",
                f.w().post(&format!("/v1/fees/refunds/{refund}/decision"), &f.owner, &json!({"decision": "approve"})).await,
            ),
            (
                "a scholarship approved",
                f.w().post(&format!("/v1/scholarships/awards/{award}/decision"), &f.owner, &json!({"decision": "approve", "note": ""})).await,
            ),
            (
                "a pay run posted",
                f.w().post(&format!("/v1/payroll/runs/{run}/post"), &f.d, &json!({})).await,
            ),
            (
                "a top-up",
                f.keyed("/v1/canteen/topups", &f.till, "topup-never-1", &json!({"studentId": year.s2, "amount": 900, "method": "cash"})).await,
            ),
            (
                "an order",
                f.keyed("/v1/canteen/orders", &f.till, "order-never-1", &json!({"studentId": year.s1, "lines": [{"itemId": dish, "qty": 1}]})).await,
            ),
            (
                "a wallet correction",
                f.w().post("/v1/wallets/adjustments", &f.admin, &json!({"studentId": year.s1, "delta": 50, "reason": "Counted again"})).await,
            ),
        ];
        for (what, reply) in &attempts {
            assert_eq!(
                reply.status,
                StatusCode::INTERNAL_SERVER_ERROR,
                "{what}: {}",
                reply.body
            );
        }
        assert_eq!(
            everything(f).await,
            before,
            "no business row, entry, number, activity entry, key or outbox row survived the failures ({table})"
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("drop trigger boom on {table}")))
            .execute(&f.w().owner)
            .await
            .unwrap();
    }
    let retried = f
        .keyed(
            "/v1/fees/payments",
            &f.accountant,
            "pay-s9-never",
            &json!({"studentId": owing, "amount": 1_000, "method": "cash"}),
        )
        .await;
    assert_eq!(
        retried.status,
        StatusCode::CREATED,
        "the same request succeeds once the cause is gone: {}",
        retried.body
    );
    f.the_books_agree("after the retried payment").await;
}

async fn charge_of(f: &Ledgerfx, student: &str, key: &str, discount: i64) -> String {
    let mut body = json!({"studentIds": [student], "name": "Tuition", "amount": 100_000, "dueDate": "2026-06-01"});
    if discount > 0 {
        body["discount"] = json!(discount);
        body["discountNote"] = json!("Staff child");
    }
    let made = f.keyed("/v1/fees/charges", &f.accountant, key, &body).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    sqlx::query_scalar(
        "select id from fee_charge where student_id = $1 order by created_at limit 1",
    )
    .bind(student)
    .fetch_one(&f.w().owner)
    .await
    .unwrap()
}

async fn approved_award(f: &Ledgerfx, scheme: &serde_json::Value, student: &str) -> String {
    let w = f.w();
    let raised = w
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme, "studentId": student, "statement": "Top of the class, report seen"}),
        )
        .await;
    let award = raised.body["award"]["id"].as_str().unwrap().to_owned();
    let decided = w
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            &f.owner,
            &json!({"decision": "approve", "note": ""}),
        )
        .await;
    assert_eq!(decided.status, StatusCode::OK, "{}", decided.body);
    award
}

/// The writers `a_failure_after_the_business_write_keeps_nothing` does not reach: bills changed and
/// removed, a fee line charged to everyone, dues from a file, a library fine, meal plans, a student
/// who leaves, a scholarship taken back and synced.
pub(crate) async fn every_other_writer_rolls_back_too(f: &Ledgerfx) {
    let w = f.w();
    let mut s = Vec::new();
    for n in 1..=8_u32 {
        s.push(f.student(n).await);
    }
    let edited = charge_of(f, &s[0], "bill-edited", 0).await;
    let removed = charge_of(f, &s[1], "bill-removed", 0).await;
    charge_of(f, &s[2], "bill-leaving", 0).await;
    let lifted = charge_of(f, &s[3], "bill-lifted", 10_000).await;
    charge_of(f, &s[7], "bill-funded", 0).await;

    let line = w
        .post(
            "/v1/fees/items",
            &f.accountant,
            &json!({"name": "Admission", "amount": 25_000, "dueDate": "2026-07-01"}),
        )
        .await;
    let line = line.body["items"][0]["id"].as_str().unwrap().to_owned();

    w.patch(
        "/v1/library/rules",
        &f.admin,
        &json!({"loanDays": 14, "finePerDay": 25, "maxLoans": 3, "maxRenewals": 1}),
    )
    .await;
    let book = w
        .post(
            "/v1/library/books",
            &f.admin,
            &json!({"title": "Gitanjali", "author": "Tagore", "isbn": "", "category": "fiction", "copiesTotal": 2}),
        )
        .await;
    let loan = w
        .post(
            "/v1/library/loans",
            &f.admin,
            &json!({"bookId": book.body["id"], "studentId": s[4]}),
        )
        .await;
    let loan = loan.body["id"].as_str().unwrap().to_owned();
    sqlx::query(
        "update library_loan set due_on = ((now() at time zone 'UTC')::date - 10) where id = $1",
    )
    .bind(&loan)
    .execute(&w.owner)
    .await
    .unwrap();

    for (student, key) in [(&s[5], "fund-wallet-6"), (&s[6], "fund-wallet-7")] {
        let funded = f
            .keyed(
                "/v1/canteen/topups",
                &f.till,
                key,
                &json!({"studentId": student, "amount": 10_000, "method": "cash"}),
            )
            .await;
        assert_eq!(funded.status, StatusCode::CREATED, "{}", funded.body);
    }
    let plan = w
        .post(
            "/v1/menus/plans",
            &f.admin,
            &json!({"name": "Lunch plan", "slot": "lunch", "price": 5_000}),
        )
        .await;
    let plan = plan.body["id"].as_str().unwrap().to_owned();
    let day = |n: i32| async move {
        sqlx::query_scalar::<_, String>("select ((now() at time zone 'UTC')::date + $1)::text")
            .bind(n)
            .fetch_one(&f.w().owner)
            .await
            .unwrap()
    };
    let (from, to) = (day(1).await, day(7).await);
    let upcoming = w
        .post(
            "/v1/canteen/enrolments",
            &f.till,
            &json!({"studentId": s[6], "planId": plan, "fromDay": from, "toDay": to}),
        )
        .await;
    assert_eq!(upcoming.status, StatusCode::CREATED, "{}", upcoming.body);
    let upcoming = upcoming.body["id"].as_str().unwrap().to_owned();

    let scheme = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &json!({"name": "Merit", "description": "", "funder": "", "eligibility": "", "kind": "percent", "value": 5000,
                    "chargeNames": [], "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null}),
        )
        .await;
    let scheme = &scheme.body["scheme"]["id"];
    let funded = approved_award(f, scheme, &s[7]).await;
    let waiting = approved_award(f, scheme, &s[3]).await;
    let freed = w
        .patch(
            &format!("/v1/fees/charges/{lifted}"),
            &f.accountant,
            &json!({"discount": 0}),
        )
        .await;
    assert_eq!(freed.status, StatusCode::OK, "{}", freed.body);
    f.the_books_agree("before the failures").await;

    let before = everything(f).await;
    fail_on(w, "ledger_line", "workspace_id", A).await;
    let from_a_file = json!({"rows": [{"admissionNumber": "AD-1", "amount": "7"}]});
    let attempts = vec![
        (
            "a bill changed",
            w.patch(
                &format!("/v1/fees/charges/{edited}"),
                &f.accountant,
                &json!({"amount": 120_000}),
            )
            .await,
        ),
        (
            "a bill removed",
            w.delete(&format!("/v1/fees/charges/{removed}"), &f.accountant)
                .await,
        ),
        (
            "a fee line charged",
            w.post(
                &format!("/v1/fees/items/{line}/charge"),
                &f.accountant,
                &json!({}),
            )
            .await,
        ),
        (
            "dues from a file",
            w.post("/v1/import/dues", &f.admin, &from_a_file).await,
        ),
        (
            "a library fine",
            w.post(
                &format!("/v1/library/loans/{loan}/return"),
                &f.admin,
                &json!({}),
            )
            .await,
        ),
        (
            "a meal plan taken",
            w.post(
                "/v1/canteen/enrolments",
                &f.till,
                &json!({"studentId": s[5], "planId": plan, "fromDay": from, "toDay": to}),
            )
            .await,
        ),
        (
            "a meal plan cancelled",
            w.post(
                &format!("/v1/wallets/enrolments/{upcoming}/cancel"),
                &f.admin,
                &json!({}),
            )
            .await,
        ),
        (
            "a student who leaves",
            w.post("/v1/students/delete", &f.owner, &json!({"ids": [s[2]]}))
                .await,
        ),
        (
            "a scholarship taken back",
            w.post(
                &format!("/v1/scholarships/awards/{funded}/revoke"),
                &f.owner,
                &json!({"reason": "Left the school"}),
            )
            .await,
        ),
        (
            "a scholarship synced",
            w.post(
                &format!("/v1/scholarships/awards/{waiting}/sync"),
                &f.accountant,
                &json!({}),
            )
            .await,
        ),
    ];
    for (what, reply) in &attempts {
        assert_eq!(
            reply.status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "{what}: {}",
            reply.body
        );
    }
    assert_eq!(
        everything(f).await,
        before,
        "no business row, entry, activity entry, key or outbox row survived the failures"
    );
    sqlx::raw_sql("drop trigger boom on ledger_line")
        .execute(&w.owner)
        .await
        .unwrap();
    let edit = w
        .patch(
            &format!("/v1/fees/charges/{edited}"),
            &f.accountant,
            &json!({"amount": 120_000}),
        )
        .await;
    assert_eq!(edit.status, StatusCode::OK, "{}", edit.body);
    f.the_books_agree("after the same change went through")
        .await;
}
