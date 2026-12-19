//! The places money is written that the school-year scenario does not reach: a fee line charged to
//! everyone, dues read from a file, a library fine, meal plans and a scholarship synced to a bill.

use http::StatusCode;
use serde_json::json;

use crate::fixture::Ledgerfx;

async fn today(f: &Ledgerfx, days: i32) -> String {
    sqlx::query_scalar("select ((now() at time zone 'UTC')::date + $1)::text")
        .bind(days)
        .fetch_one(&f.w().owner)
        .await
        .unwrap()
}

async fn entries(f: &Ledgerfx, source: &str) -> i64 {
    f.w()
        .count(&format!(
            "select count(*) from ledger_journal where source_type = '{source}'"
        ))
        .await
}

pub(crate) async fn a_fee_line_charged_to_everyone_is_booked_once(f: &Ledgerfx) {
    for n in 1..=4_u32 {
        f.student(n).await;
    }
    let line = f
        .w()
        .post(
            "/v1/fees/items",
            &f.accountant,
            &json!({"name": "Admission", "amount": 25_000, "dueDate": "2026-07-01"}),
        )
        .await;
    assert_eq!(line.status, StatusCode::CREATED, "{}", line.body);
    let line = line.body["items"][0]["id"].as_str().unwrap().to_owned();
    let path = format!("/v1/fees/items/{line}/charge");

    let dry = f
        .w()
        .post(&path, &f.accountant, &json!({"dryRun": true}))
        .await;
    assert_eq!(dry.body["charged"], 4, "{}", dry.body);
    assert_eq!(f.journals().await, 0, "counting posts nothing");

    let run = f.w().post(&path, &f.accountant, &json!({})).await;
    assert_eq!(run.status, StatusCode::OK, "{}", run.body);
    assert_eq!(run.body["charged"], 4);
    assert_eq!(entries(f, "fee.charge").await, 4, "one entry per bill");
    let nets = f.nets().await;
    assert_eq!((nets["1200"], nets["4000"]), (100_000, -100_000));
    f.the_books_agree("after the fee line was charged").await;

    let before = f.footprint().await;
    let again = f.w().post(&path, &f.accountant, &json!({})).await;
    assert_eq!(again.body["charged"], 0, "{}", again.body);
    assert_eq!(f.footprint().await, before, "charging again writes nothing");

    f.student(5).await;
    let late = f.w().post(&path, &f.accountant, &json!({})).await;
    assert_eq!(late.body["charged"], 1, "{}", late.body);
    assert_eq!(
        entries(f, "fee.charge").await,
        5,
        "only the new bill is posted"
    );
    f.the_books_agree("after a student joined").await;
}

pub(crate) async fn dues_read_from_a_file_are_booked_after_the_import_is_recorded(f: &Ledgerfx) {
    f.student(1).await;
    f.student(2).await;
    let rows = json!({"rows": [
        {"admissionNumber": "AD-1", "amount": "50"},
        {"admissionNumber": "AD-2", "amount": "12.50"},
        {"admissionNumber": "AD-9", "amount": "5"},
    ]});
    let made = f.w().post("/v1/import/dues", &f.admin, &rows).await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    assert_eq!(made.body["created"], 2, "{}", made.body);
    assert_eq!(entries(f, "fee.charge").await, 2);
    let nets = f.nets().await;
    assert_eq!((nets["1200"], nets["4000"]), (6_250, -6_250));
    f.the_books_agree("after the dues were imported").await;

    let sent_again = f.w().post("/v1/import/dues", &f.admin, &rows).await;
    assert_eq!(sent_again.status, StatusCode::OK, "{}", sent_again.body);
    assert_eq!(sent_again.body["created"], 0, "{}", sent_again.body);
    assert_eq!(
        entries(f, "fee.charge").await,
        2,
        "a file sent twice posts once"
    );

    assert_eq!(
        f.w().count("select count(*) from data_import").await,
        1,
        "the import is on record once"
    );
}

pub(crate) async fn a_library_fine_is_billed_and_booked(f: &Ledgerfx) {
    let w = f.w();
    let student = f.student(1).await;
    let rules = w
        .patch(
            "/v1/library/rules",
            &f.admin,
            &json!({"loanDays": 14, "finePerDay": 25, "maxLoans": 3, "maxRenewals": 1}),
        )
        .await;
    assert_eq!(rules.status, StatusCode::OK, "{}", rules.body);
    let book = w
        .post(
            "/v1/library/books",
            &f.admin,
            &json!({"title": "Gitanjali", "author": "Tagore", "isbn": "", "category": "fiction", "copiesTotal": 2}),
        )
        .await;
    assert_eq!(book.status, StatusCode::CREATED, "{}", book.body);
    let book = book.body["id"].as_str().unwrap().to_owned();
    let loan = w
        .post(
            "/v1/library/loans",
            &f.admin,
            &json!({"bookId": book, "studentId": student}),
        )
        .await;
    assert_eq!(loan.status, StatusCode::CREATED, "{}", loan.body);
    let loan = loan.body["id"].as_str().unwrap().to_owned();
    let overdue = today(f, -10).await;
    sqlx::query("update library_loan set due_on = $2::date where id = $1")
        .bind(&loan)
        .bind(&overdue)
        .execute(&w.owner)
        .await
        .unwrap();

    let back = w
        .post(
            &format!("/v1/library/loans/{loan}/return"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(back.status, StatusCode::OK, "{}", back.body);
    let (charge, amount): (String, i64) =
        sqlx::query_as("select id, amount from fee_charge where student_id = $1")
            .bind(&student)
            .fetch_one(&w.owner)
            .await
            .unwrap();
    assert_eq!(amount, 250, "ten days at 25");
    let keys: Vec<String> = sqlx::query_scalar("select idempotency_key from ledger_journal")
        .fetch_all(&w.owner)
        .await
        .unwrap();
    assert_eq!(keys, [format!("fee.charge:{charge}")]);
    let nets = f.nets().await;
    assert_eq!((nets["1200"], nets["4000"]), (250, -250));
    f.the_books_agree("after the fine").await;

    let twice = w
        .post(
            &format!("/v1/library/loans/{loan}/return"),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(twice.status, StatusCode::CONFLICT, "{}", twice.body);
    assert_eq!(f.journals().await, 1, "a book cannot come back twice");
}

pub(crate) async fn meal_plans_and_their_refunds_are_booked(f: &Ledgerfx) {
    let w = f.w();
    let (asha, ben) = (f.student(1).await, f.student(2).await);
    for (student, key) in [(&asha, "fund-asha"), (&ben, "fund-ben")] {
        let funded = f
            .keyed(
                "/v1/canteen/topups",
                &f.till,
                key,
                &json!({"studentId": student, "amount": 10_000, "method": "online"}),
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
    assert_eq!(plan.status, StatusCode::CREATED, "{}", plan.body);
    let plan = plan.body["id"].as_str().unwrap().to_owned();
    let (now, week, tomorrow, later) = (
        today(f, 0).await,
        today(f, 6).await,
        today(f, 1).await,
        today(f, 7).await,
    );
    let mut enrolments = Vec::new();
    for (student, from, to) in [(&asha, &now, &week), (&ben, &tomorrow, &later)] {
        let made = w
            .post(
                "/v1/canteen/enrolments",
                &f.till,
                &json!({"studentId": student, "planId": plan, "fromDay": from, "toDay": to}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        enrolments.push(made.body["id"].as_str().unwrap().to_owned());
    }
    assert_eq!(entries(f, "canteen.plan").await, 2);
    let nets = f.nets().await;
    assert_eq!((nets["2100"], nets["4100"]), (-10_000, -10_000));
    f.the_books_agree("after the plans were taken").await;

    for id in &enrolments {
        let ended = w
            .post(
                &format!("/v1/wallets/enrolments/{id}/cancel"),
                &f.admin,
                &json!({}),
            )
            .await;
        assert_eq!(ended.status, StatusCode::OK, "{}", ended.body);
    }
    assert_eq!(
        entries(f, "canteen.refund").await,
        1,
        "only the plan that had not begun is paid back"
    );
    let nets = f.nets().await;
    assert_eq!((nets["2100"], nets["4100"]), (-15_000, -5_000));
    f.the_books_agree("after the plans were cancelled").await;

    let before = f.footprint().await;
    let again = w
        .post(
            &format!("/v1/wallets/enrolments/{}/cancel", enrolments[1]),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT, "{}", again.body);
    assert_eq!(f.footprint().await, before);
}

pub(crate) async fn an_award_synced_to_a_bill_is_booked(f: &Ledgerfx) {
    let w = f.w();
    let student = f.student(1).await;
    let made = f
        .keyed(
            "/v1/fees/charges",
            &f.accountant,
            "charge-before-award",
            &json!({"studentIds": [student], "name": "Tuition", "amount": 100_000, "dueDate": "2026-06-01",
                    "discount": 10_000, "discountNote": "Staff child"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let scheme = w
        .post(
            "/v1/scholarships/schemes",
            &f.accountant,
            &json!({"name": "Merit", "description": "", "funder": "", "eligibility": "", "kind": "percent", "value": 5000,
                    "chargeNames": [], "validFrom": "2026-04-01", "validTo": "2027-03-31", "budget": null, "seats": null}),
        )
        .await;
    let award = w
        .post(
            "/v1/scholarships/awards",
            &f.accountant,
            &json!({"schemeId": scheme.body["scheme"]["id"], "studentId": student, "statement": "Top of the class, report seen"}),
        )
        .await;
    let award = award.body["award"]["id"].as_str().unwrap().to_owned();
    let decided = w
        .post(
            &format!("/v1/scholarships/awards/{award}/decision"),
            &f.owner,
            &json!({"decision": "approve", "note": ""}),
        )
        .await;
    assert_eq!(decided.status, StatusCode::OK, "{}", decided.body);
    assert_eq!(
        entries(f, "scholarship.award").await,
        0,
        "the bill already had a concession of the office's own, so the award took nothing yet"
    );

    let charge: String = sqlx::query_scalar("select id from fee_charge")
        .fetch_one(&w.owner)
        .await
        .unwrap();
    let lifted = w
        .patch(
            &format!("/v1/fees/charges/{charge}"),
            &f.accountant,
            &json!({"discount": 0}),
        )
        .await;
    assert_eq!(lifted.status, StatusCode::OK, "{}", lifted.body);
    let synced = w
        .post(
            &format!("/v1/scholarships/awards/{award}/sync"),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(synced.status, StatusCode::OK, "{}", synced.body);
    assert_eq!(entries(f, "scholarship.award").await, 1);
    let nets = f.nets().await;
    assert_eq!(
        (nets["1200"], nets["5100"], nets["4000"]),
        (50_000, 50_000, -100_000)
    );
    f.the_books_agree("after the award was synced").await;

    let before = f.footprint().await;
    let nothing_new = w
        .post(
            &format!("/v1/scholarships/awards/{award}/sync"),
            &f.accountant,
            &json!({}),
        )
        .await;
    assert_eq!(nothing_new.status, StatusCode::OK, "{}", nothing_new.body);
    assert_eq!(
        f.footprint().await,
        before,
        "a sync that changes nothing posts nothing"
    );
}

/// How long the books take for a big import and a big charge run, printed with `--nocapture`; the
/// proof is that every bill got its entry and the books agree, however many.
pub(crate) async fn a_big_import_and_a_big_charge_run_are_booked_in_one_request(f: &Ledgerfx) {
    const ROWS: u32 = 1_000;
    for n in 1..=ROWS {
        sqlx::query(
            "insert into student (id, workspace_id, first_name, last_name, admission_number, status)
             values ($1, $2, 'Asha', 'Rao', $3, 'active')",
        )
        .bind(format!("00000000-0000-4000-8000-{n:012}"))
        .bind(crate::finance_kit::A)
        .bind(format!("AD-{n}"))
        .execute(&f.w().owner)
        .await
        .unwrap();
    }
    let rows: Vec<_> = (1..=ROWS)
        .map(|n| json!({"admissionNumber": format!("AD-{n}"), "amount": "10"}))
        .collect();
    let started = std::time::Instant::now();
    let made = f
        .w()
        .post("/v1/import/dues", &f.admin, &json!({ "rows": rows }))
        .await;
    eprintln!(
        "PERF {ROWS} dues imported and booked in {:?}",
        started.elapsed()
    );
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    assert_eq!(made.body["created"], ROWS);
    assert_eq!(entries(f, "fee.charge").await, i64::from(ROWS));
    f.the_books_agree("after the big import").await;

    let line = f
        .w()
        .post(
            "/v1/fees/items",
            &f.accountant,
            &json!({"name": "Admission", "amount": 25_000, "dueDate": "2026-07-01"}),
        )
        .await;
    let line = line.body["items"][0]["id"].as_str().unwrap().to_owned();
    let started = std::time::Instant::now();
    let run = f
        .w()
        .post(
            &format!("/v1/fees/items/{line}/charge"),
            &f.accountant,
            &json!({}),
        )
        .await;
    eprintln!(
        "PERF {ROWS} students charged and booked in {:?}",
        started.elapsed()
    );
    assert_eq!(run.status, StatusCode::OK, "{}", run.body);
    assert_eq!(run.body["charged"], ROWS);
    assert_eq!(entries(f, "fee.charge").await, i64::from(2 * ROWS));
    f.the_books_agree("after the big charge run").await;
}
