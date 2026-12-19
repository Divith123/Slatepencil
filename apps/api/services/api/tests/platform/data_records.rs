//! Downloading an institution's records, end to end: the real router and SQL on a private
//! PostgreSQL, as the unprivileged role, with row-level security applied. Each case repeats
//! something the legacy `data-records` e2e specs (`data-records`, `data-imports`) promise: what each
//! list holds, that nothing from another institution is in it, that the fee figures come from the
//! ledger, that every download is logged, that a restore check names what a restore would double
//! or lose, and who may ask.

#![allow(
    clippy::panic,
    clippy::case_sensitive_file_extension_comparisons,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::assert_is_empty,
    clippy::similar_names,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../kits/io/mod.rs"]
mod io_kit;
#[path = "../support/mod.rs"]
mod support;

use http::StatusCode;
use io_kit::Rig;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};

const A: &str = "w-data-alpha";
const B: &str = "w-data-bravo";
const MARK_A: &str = "ZqAlpha";
const MARK_B: &str = "ZqBravo";
const LISTS: [&str; 8] = [
    "students",
    "guardians",
    "staff",
    "classes",
    "fee-structure",
    "fee-dues",
    "accounting-journal",
    "books",
];

struct Fx {
    rig: Rig,
    owner: String,
    admin: String,
    admin_member: String,
    owner_b: String,
    refused: Vec<(&'static str, String)>,
}

/// An institution with something in every list, written the way the importers read it back.
async fn seed(w: &support::World, ws: &str, mark: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into school_class (id, workspace_id, name, position, stage) values
           ('c1-{ws}', '{ws}', 'Class {mark} A', 0, 'primary'), ('c2-{ws}', '{ws}', 'Class {mark} B', 1, null);
         insert into class_section (id, class_id, name, capacity) values
           ('sec1-{ws}', 'c1-{ws}', 'North', 30), ('sec2-{ws}', 'c1-{ws}', 'South', null);
         insert into student (id, workspace_id, first_name, last_name, admission_number, gender, date_of_birth, admission_date, class_id, section_id, address) values
           ('s1-{ws}', '{ws}', '{mark}One', 'Rao', '{mark}-1', 'female', '2016-02-29', '2022-06-01', 'c1-{ws}', 'sec1-{ws}', '=HYPERLINK(1)'),
           ('s2-{ws}', '{ws}', '{mark}Two', 'Das', '{mark}-2', null, null, null, 'c2-{ws}', null, '');
         insert into guardian (id, student_id, name, relation, phone, email, is_primary) values
           ('g1-{ws}', 's1-{ws}', '{mark} Parent', 'mother', '9999900001', 'parent@example.test', true),
           ('g2-{ws}', 's2-{ws}', '{mark} Aunt', 'aunt', '', '', false);
         insert into staff_member (id, workspace_id, employee_id, first_name, last_name, category, designation, department, status) values
           ('st1-{ws}', '{ws}', '{mark}-E1', '{mark}Teacher', 'Iyer', 'teaching', 'Maths', 'Science', 'active');
         insert into fee_item (id, workspace_id, class_id, name, amount, due_date) values
           ('fi1-{ws}', '{ws}', 'c1-{ws}', '{mark} Tuition', 150000, '2026-04-01');
         insert into library_book (id, workspace_id, title, author, isbn, category, copies_total, copies_available) values
           ('b1-{ws}', '{ws}', '{mark} Atlas', 'Someone', '', 'reference', 4, 3);
         insert into fee_charge (id, workspace_id, student_id, name, amount, discount, due_date) values
           ('fc1-{ws}', '{ws}', 's1-{ws}', '{mark} Term fee', 150000, 10000, '2026-06-30');
         insert into fee_payment (id, workspace_id, receipt_number, student_id, student_name, amount, method, paid_on, voided_at) values
           ('fp1-{ws}', '{ws}', 1, 's1-{ws}', 'Synthetic', 50000, 'cash', '2026-05-01', null),
           ('fp2-{ws}', '{ws}', 2, 's1-{ws}', 'Synthetic', 30000, 'cash', '2026-05-01', now());
         insert into fee_payment_line (id, payment_id, charge_id, description, amount) values
           ('fl1-{ws}', 'fp1-{ws}', 'fc1-{ws}', 'Term fee', 50000), ('fl2-{ws}', 'fp2-{ws}', 'fc1-{ws}', 'Term fee', 30000);
         insert into fee_refund (id, workspace_id, payment_id, amount, reason, status, decided_at) values
           ('fr1-{ws}', '{ws}', 'fp1-{ws}', 5000, 'overpaid', 'approved', now());
         insert into pay_run (id, workspace_id, year, month, status, posted_at) values
           ('pr1-{ws}', '{ws}', 2026, 4, 'posted', now()), ('pr2-{ws}', '{ws}', 2026, 5, 'posted', now());
         insert into payslip (id, workspace_id, run_id, staff_id, gross, deductions, net) values
           ('ps1-{ws}', '{ws}', 'pr1-{ws}', 'st1-{ws}', 100000, 10000, 90000),
           ('ps2-{ws}', '{ws}', 'pr2-{ws}', 'st1-{ws}', 100000, 0, 100000);"
    )))
    .execute(&w.owner)
    .await
    .unwrap();
}

async fn fixture(server: &TempPostgres) -> Fx {
    let rig = Rig::new(server).await;
    let w = &rig.world;
    let (founder, owner) = w.person("owner-a").await;
    w.workspace(A, &founder).await;
    w.member(A, &founder, "owner").await;
    let (founder_b, owner_b) = w.person("owner-b").await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    sqlx::query("update workspace set currency = 'INR', timezone = 'Asia/Kolkata' where id = $1")
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let (admin_member, admin) = w.staff_member(A, "admin", "admin").await;
    let mut refused = Vec::new();
    for role in [
        "teacher",
        "accountant",
        "front-desk",
        "staff",
        "gate",
        "canteen",
        "guardian",
    ] {
        let (_, cookie) = w.staff_member(A, role, role).await;
        refused.push((role, cookie));
    }
    seed(w, A, MARK_A).await;
    seed(w, B, MARK_B).await;
    Fx {
        rig,
        owner,
        admin,
        admin_member,
        owner_b,
        refused,
    }
}

fn exports(list: &str) -> String {
    format!("/v1/data-records/exports/{list}")
}

fn checks(list: &str) -> String {
    format!("/v1/data-records/restore-checks/{list}")
}

async fn download(f: &Fx, cookie: &str, list: &str) -> Value {
    let reply = f.rig.post(&exports(list), cookie, &json!({})).await;
    assert_eq!(
        reply.status,
        StatusCode::OK,
        "download of {list}: {}",
        reply.text()
    );
    reply.json()
}

async fn who_may_ask(f: &Fx) {
    let k = &f.rig;
    let routes = [
        ("GET", "/v1/data-records/exports/datasets".to_owned()),
        ("GET", "/v1/data-records/exports".to_owned()),
        ("POST", exports("books")),
        ("GET", "/v1/data-records/imports".to_owned()),
        ("GET", "/v1/data-records/restore-checks".to_owned()),
        ("POST", checks("books")),
    ];
    for (method, path) in &routes {
        let signed_out = k.call_as(None, method, path, None).await;
        assert_eq!(
            signed_out.status,
            StatusCode::UNAUTHORIZED,
            "{method} {path}"
        );
        for (role, cookie) in &f.refused {
            let reply = k.call(method, path, cookie, None).await;
            assert_eq!(
                (reply.status, reply.code()),
                (StatusCode::FORBIDDEN, "forbidden".into()),
                "{role} on {method} {path}"
            );
        }
        for cookie in [&f.owner, &f.admin] {
            let reply = k.call(method, path, cookie, None).await;
            assert_eq!(
                reply.status,
                StatusCode::OK,
                "{method} {path}: {}",
                reply.text()
            );
        }
        let stale = k.in_tab(method, path, &f.admin, B).await;
        assert_eq!(
            (stale.status, stale.code()),
            (StatusCode::CONFLICT, "workspace-changed".into()),
            "{method} {path}"
        );
    }
    // Nothing was read for the people who were refused: the log holds only the allowed calls.
    let logged = k
        .world
        .count(&format!(
            "select count(*) from data_export where workspace_id = '{A}'"
        ))
        .await;
    assert_eq!(
        logged, 2,
        "one download each for the owner and the administrator"
    );
}

async fn every_list(f: &Fx) {
    let k = &f.rig;
    let catalogue = k
        .get("/v1/data-records/exports/datasets", &f.admin)
        .await
        .json();
    let names: Vec<&str> = catalogue["datasets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["dataset"].as_str().unwrap())
        .collect();
    assert_eq!(names, LISTS, "in the order they are shown");
    for list in LISTS {
        let result = download(f, &f.admin, list).await;
        let rows = result["rows"].as_array().unwrap();
        let columns = result["columns"].as_array().unwrap();
        assert!(!rows.is_empty(), "{list} holds rows");
        assert_eq!(result["rowCount"], rows.len(), "{list}");
        assert_eq!(result["dataset"], list);
        for row in rows {
            assert_eq!(
                row.as_array().unwrap().len(),
                columns.len(),
                "{list}: as wide as the headings"
            );
        }
        let counted = catalogue["datasets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["dataset"] == list)
            .unwrap();
        assert_eq!(
            counted["rows"],
            rows.len(),
            "{list}: the count and the rows agree"
        );
        // The fingerprint is of the text the browser would rebuild from what it received.
        let canonical = serde_json::to_string(&json!({"columns": columns, "rows": rows})).unwrap();
        let expected: String =
            sqlx::query_scalar("select encode(sha256(convert_to($1, 'UTF8')), 'hex')")
                .bind(&canonical)
                .fetch_one(&k.world.owner)
                .await
                .unwrap();
        assert_eq!(
            result["checksum"], expected,
            "{list}: the checksum is of what was sent"
        );
        let day = result["exportedOn"].as_str().unwrap();
        assert!(day.len() == 10 && day.as_bytes()[4] == b'-', "{day}");
        // Nothing of the other institution.
        let text = serde_json::to_string(rows).unwrap();
        assert!(
            text.contains(MARK_A) || list == "accounting-journal",
            "{list} holds this institution's records"
        );
        assert!(!text.contains(MARK_B), "{list} holds none of another's");
    }
}

async fn what_the_lists_contain(f: &Fx) {
    let at = |result: &Value, name: &str| {
        result["columns"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c == name)
            .unwrap_or_else(|| panic!("no column {name} in {}", result["columns"]))
    };
    let students = download(f, &f.admin, "students").await;
    let first = students["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[0] == format!("{MARK_A}One"))
        .unwrap();
    assert_eq!(first[at(&students, "Admission no.")], format!("{MARK_A}-1"));
    assert_eq!(first[at(&students, "Class")], format!("Class {MARK_A} A"));
    assert_eq!(first[at(&students, "Section")], "North");
    assert_eq!(first[at(&students, "Date of birth")], "2016-02-29");
    assert_eq!(
        first[at(&students, "Address")],
        "=HYPERLINK(1)",
        "text that looks like a formula is kept as stored"
    );
    let second = students["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[0] == format!("{MARK_A}Two"))
        .unwrap();
    assert_eq!(second[at(&students, "Section")], Value::Null);

    let classes = download(f, &f.admin, "classes").await;
    assert_eq!(
        classes["rows"],
        json!([
            [format!("Class {MARK_A} A"), "primary", "North", 30],
            [format!("Class {MARK_A} A"), "primary", "South", null],
            [format!("Class {MARK_A} B"), null, null, null],
        ]),
        "a row for each section, and one for a class that has none"
    );

    let guardians = download(f, &f.admin, "guardians").await;
    let name_at = at(&guardians, "Guardian name");
    let primary = at(&guardians, "Primary contact");
    let find = |who: &str| {
        guardians["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r[name_at] == who)
            .unwrap()
            .clone()
    };
    let parent = find(&format!("{MARK_A} Parent"));
    assert_eq!(
        (&parent[at(&guardians, "Admission no.")], &parent[primary]),
        (&json!(format!("{MARK_A}-1")), &json!("Yes"))
    );
    assert_eq!(find(&format!("{MARK_A} Aunt"))[primary], "No");

    let fees = download(f, &f.admin, "fee-structure").await;
    assert!(
        fees["columns"]
            .as_array()
            .unwrap()
            .contains(&json!("Amount (INR)"))
    );
    assert_eq!(
        fees["rows"][0][at(&fees, "Amount (INR)")],
        1500,
        "money in whole currency units"
    );
    // The same list in another currency is headed with it.
    let usd = download(f, &f.owner_b, "fee-structure").await;
    assert!(
        usd["columns"]
            .as_array()
            .unwrap()
            .contains(&json!("Amount (USD)"))
    );

    let dues = download(f, &f.admin, "fee-dues").await;
    let row = dues["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[at(&dues, "Charge")] == format!("{MARK_A} Term fee"))
        .unwrap();
    assert_eq!(
        (
            &row[at(&dues, "Amount (INR)")],
            &row[at(&dues, "Discount (INR)")],
            &row[at(&dues, "Paid (INR)")],
            &row[at(&dues, "Balance (INR)")],
            &row[at(&dues, "Due date")],
        ),
        (
            &json!(1500),
            &json!(100),
            &json!(500),
            &json!(900),
            &json!("2026-06-30")
        ),
        "paid and balance come from the ledger, leaving a voided payment out"
    );

    let journal = download(f, &f.admin, "accounting-journal").await;
    // A discounted charge posts three lines, a receipt two, an approved refund two, a pay run
    // that withheld something three and one that did not two.
    assert_eq!(journal["rowCount"], 12);
    let books = download(f, &f.admin, "books").await;
    assert_eq!(
        books["rows"],
        json!([[format!("{MARK_A} Atlas"), "Someone", "", "reference", 4, 3]])
    );
}

async fn the_same_data_has_the_same_checksum(f: &Fx) {
    let first = download(f, &f.admin, "books").await;
    let second = download(f, &f.admin, "books").await;
    assert_eq!(first["checksum"], second["checksum"]);
    assert_ne!(first["exportId"], second["exportId"]);
    sqlx::query("insert into library_book (id, workspace_id, title) values ('b2-w-data-alpha', $1, 'ZqAlpha Dictionary')")
        .bind(A)
        .execute(&f.rig.world.owner)
        .await
        .unwrap();
    let third = download(f, &f.admin, "books").await;
    assert_eq!(third["rowCount"], first["rowCount"].as_i64().unwrap() + 1);
    assert_ne!(third["checksum"], first["checksum"]);
}

async fn the_log_of_downloads(f: &Fx) {
    let k = &f.rig;
    let made = download(f, &f.admin, "staff").await;
    let id = made["exportId"].as_str().unwrap();
    let (workspace, dataset, rows, checksum, actor_id, actor): (String, String, i32, String, Option<String>, String) =
        sqlx::query_as("select workspace_id, dataset, row_count, checksum, actor_id, actor_name from data_export where id = $1")
            .bind(id)
            .fetch_one(&k.world.owner)
            .await
            .unwrap();
    assert_eq!(
        (
            workspace.as_str(),
            dataset.as_str(),
            i64::from(rows),
            checksum.as_str(),
            actor_id.as_deref(),
            actor.as_str()
        ),
        (
            A,
            "staff",
            made["rowCount"].as_i64().unwrap(),
            made["checksum"].as_str().unwrap(),
            Some(f.admin_member.as_str()),
            "Person admin"
        )
    );
    // Thirty older downloads at known moments: 20:30 UTC on 1 January is 02:00 on 2 January in Kolkata.
    sqlx::query(
        "insert into data_export (id, workspace_id, dataset, row_count, checksum, actor_name, created_at)
         select 'old-' || n, $1, 'books', 1, 'abc', 'Earlier', timestamp '2026-01-01 20:30:00' + n * interval '1 minute'
           from generate_series(0, 29) n",
    )
    .bind(A)
    .execute(&k.world.owner)
    .await
    .unwrap();
    let history = k.get("/v1/data-records/exports", &f.admin).await.json();
    let list = history["exports"].as_array().unwrap();
    assert_eq!(list.len(), 25, "no more than a page");
    assert_eq!(list[0]["id"], id, "newest first");
    let older: Vec<&Value> = list.iter().filter(|e| e["byName"] == "Earlier").collect();
    assert_eq!(older[0]["id"], "old-29");
    assert_eq!(
        (older[0]["on"].as_str(), older[0]["time"].as_str()),
        (Some("2026-01-02"), Some("02:29"))
    );
    assert_eq!(
        (
            older.last().unwrap()["on"].as_str(),
            older.last().unwrap()["time"].as_str()
        ),
        (Some("2026-01-02"), Some("02:06"))
    );
    for key in [
        "id", "dataset", "rowCount", "checksum", "byName", "on", "time",
    ] {
        assert!(list[0].get(key).is_some(), "{key}");
    }
    // An institution sees only its own downloads.
    let theirs = k.get("/v1/data-records/exports", &f.owner_b).await.json();
    assert_eq!(theirs["exports"], json!([]));
    // And they go with the institution.
    sqlx::query("delete from workspace where id = $1")
        .bind(B)
        .execute(&k.world.owner)
        .await
        .unwrap();
    assert_eq!(
        k.world
            .count(&format!(
                "select count(*) from data_export where workspace_id = '{B}'"
            ))
            .await,
        0
    );
}

async fn only_the_lists_that_exist(f: &Fx) {
    let k = &f.rig;
    for (method, path) in [
        ("POST", exports("nope")),
        ("POST", exports("Students")),
        ("POST", checks("exams")),
        ("POST", checks("staff;drop%20table")),
    ] {
        let reply = k.call(method, &path, &f.admin, None).await;
        assert_eq!(
            (reply.status, reply.detail()),
            (StatusCode::BAD_REQUEST, "Choose a list to download.".into()),
            "{path}"
        );
    }
    assert_eq!(k.world.count("select count(*) from data_export").await, 0);
    assert_eq!(
        k.world
            .count("select count(*) from data_restore_check")
            .await,
        0
    );
}

async fn a_list_longer_than_a_download_is_refused(f: &Fx) {
    let k = &f.rig;
    sqlx::query(
        "insert into library_book (id, workspace_id, title)
         select 'many-' || n, $1, 'Book ' || n from generate_series(1, 50000) n",
    )
    .bind(A)
    .execute(&k.world.owner)
    .await
    .unwrap();
    // 50,000 and the one from the seed make 50,001.
    let refused = k.post(&exports("books"), &f.admin, &json!({})).await;
    assert_eq!(
        (refused.status, refused.code(), refused.detail()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "unprocessable".into(),
            "This list has 50,001 rows. A download holds at most 50,000.".into()
        )
    );
    assert!(
        !refused.text().contains("Book 1"),
        "nothing was cut short and sent"
    );
    let check = k.post(&checks("books"), &f.admin, &json!({})).await;
    assert_eq!(check.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        k.world.count("select count(*) from data_export").await
            + k.world
                .count("select count(*) from data_restore_check")
                .await,
        0,
        "a refusal leaves nothing in the logs"
    );
    // The catalogue still says how long it is.
    let catalogue = k
        .get("/v1/data-records/exports/datasets", &f.admin)
        .await
        .json();
    let books = catalogue["datasets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["dataset"] == "books")
        .unwrap();
    assert_eq!(books["rows"], 50_001);
    // Exactly at the limit is fine.
    sqlx::query("delete from library_book where id = 'many-1'")
        .execute(&k.world.owner)
        .await
        .unwrap();
    let ok = k.post(&exports("books"), &f.admin, &json!({})).await;
    assert_eq!(ok.status, StatusCode::OK);
    assert_eq!(ok.json()["rowCount"], 50_000);
}

async fn a_download_is_never_handed_over_without_its_log_entry(f: &Fx) {
    let k = &f.rig;
    sqlx::raw_sql(
        "create function refuse_log() returns trigger language plpgsql as $$ begin raise exception 'no log today'; end $$;
         create trigger refuse_export before insert on data_export for each row execute function refuse_log();
         create trigger refuse_check before insert on data_restore_check for each row execute function refuse_log();",
    )
    .execute(&k.world.owner)
    .await
    .unwrap();
    for path in [exports("students"), checks("students")] {
        let reply = k.post(&path, &f.admin, &json!({})).await;
        assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
        assert_eq!(reply.code(), "internal");
        let text = reply.text();
        assert!(
            !text.contains(MARK_A) && !text.contains("no log today"),
            "{path}: {text}"
        );
    }
    assert_eq!(k.world.count("select count(*) from data_export").await, 0);
    assert_eq!(
        k.world
            .count("select count(*) from data_restore_check")
            .await,
        0
    );
}

async fn a_download_reads_one_moment_of_the_database(f: &Fx) {
    let k = &f.rig;
    sqlx::query(
        "insert into library_book (id, workspace_id, title)
         select 'base-' || n, $1, 'Base ' || n from generate_series(1, 20000) n",
    )
    .bind(A)
    .execute(&k.world.owner)
    .await
    .unwrap();
    // Books keep arriving while downloads of the list are read; the count and the rows of each
    // download must still agree, or the download is refused and this would see a 500.
    let owner = k.world.owner.clone();
    let writer = tokio::spawn(async move {
        for round in 0..60 {
            sqlx::query(
                "insert into library_book (id, workspace_id, title)
                 select 'live-' || $2::int || '-' || n, $1, 'Live ' || $2::int || '-' || n from generate_series(1, 200) n",
            )
            .bind(A)
            .bind(round)
            .execute(&owner)
            .await
            .unwrap();
        }
    });
    let (path, none) = (exports("books"), json!({}));
    let replies = support::join_all(10, |_| async { k.post(&path, &f.admin, &none).await }).await;
    writer.await.unwrap();
    for reply in replies {
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
        let body = reply.json();
        assert_eq!(body["rowCount"], body["rows"].as_array().unwrap().len());
    }
}

async fn a_restore_check_reads_one_moment_of_the_database(f: &Fx) {
    let k = &f.rig;
    sqlx::query(
        "insert into library_book (id, workspace_id, title)
         select 'base-' || n, $1, 'Base ' || n from generate_series(1, 2000) n",
    )
    .bind(A)
    .execute(&k.world.owner)
    .await
    .unwrap();
    let owner = k.world.owner.clone();
    let writer = tokio::spawn(async move {
        for round in 0..40 {
            sqlx::query(
                "insert into library_book (id, workspace_id, title)
                 select 'live-' || $2::int || '-' || n, $1, 'Live ' || $2::int || '-' || n from generate_series(1, 50) n",
            )
            .bind(A)
            .bind(round)
            .execute(&owner)
            .await
            .unwrap();
        }
    });
    let (path, none) = (checks("books"), json!({}));
    let replies = support::join_all(8, |_| async { k.post(&path, &f.admin, &none).await }).await;
    writer.await.unwrap();
    for reply in replies {
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    }
}

async fn the_log_of_imports(f: &Fx) {
    let k = &f.rig;
    sqlx::query(
        "insert into data_import (id, workspace_id, kind, checksum, row_count, created, already_there, left_out, actor_name, created_at)
         select 'imp-' || n, $1, 'books', 'abc', 10, 7, 2, 1, 'Importer', timestamp '2026-01-01 20:30:00' + n * interval '1 minute'
           from generate_series(0, 29) n",
    )
    .bind(A)
    .execute(&k.world.owner)
    .await
    .unwrap();
    sqlx::query("insert into data_import (id, workspace_id, kind, checksum, row_count, created, already_there, left_out) values ('imp-b', $1, 'staff', 'x', 1, 1, 0, 0)")
        .bind(B)
        .execute(&k.world.owner)
        .await
        .unwrap();
    let log = k.get("/v1/data-records/imports", &f.admin).await.json();
    let list = log["imports"].as_array().unwrap();
    assert_eq!(list.len(), 25);
    assert_eq!(list[0]["id"], "imp-29", "newest first");
    assert_eq!(
        list[0],
        json!({
            "id": "imp-29", "kind": "books", "rowCount": 10, "created": 7, "alreadyThere": 2,
            "leftOut": 1, "checksum": "abc", "byName": "Importer", "on": "2026-01-02", "time": "02:29"
        })
    );
    assert!(
        list.iter().all(|e| e["id"] != "imp-b"),
        "only this institution's imports"
    );
    let theirs = k.get("/v1/data-records/imports", &f.owner_b).await.json();
    assert_eq!(theirs["imports"][0]["id"], "imp-b");
}

async fn restore_checks(f: &Fx) {
    let k = &f.rig;
    for list in LISTS {
        let reply = k.post(&checks(list), &f.admin, &json!({})).await;
        assert_eq!(reply.status, StatusCode::OK, "{list}: {}", reply.text());
        let check = reply.json();
        assert_eq!(
            (
                check["dataset"].as_str(),
                check["passed"].as_bool(),
                check["wouldAdd"].as_i64(),
                check["wouldRefuse"].as_i64()
            ),
            (Some(list), Some(true), Some(0), Some(0)),
            "{list} passes when every row would come back as it is: {}",
            check["findings"]
        );
        assert!(check["rowCount"].as_i64().unwrap() > 0, "{list}");
        let fresh = download(f, &f.admin, list).await;
        assert_eq!(
            check["checksum"], fresh["checksum"],
            "{list}: the fingerprint of a download of it"
        );
        assert_eq!(check["byName"], "Person admin");
    }
    // The check writes nothing but its own entry.
    assert_eq!(
        k.world
            .count(&format!(
                "select count(*) from student where workspace_id = '{A}'"
            ))
            .await,
        2
    );
    assert_eq!(
        k.world
            .count(&format!(
                "select count(*) from data_import where workspace_id = '{A}'"
            ))
            .await,
        0
    );
}

async fn restore_checks_name_what_a_restore_would_double_or_lose(f: &Fx) {
    let k = &f.rig;
    // A student with no number, and a parent of theirs: a restore would add the one and refuse the other.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into student (id, workspace_id, first_name, last_name) values ('nameless', '{A}', 'Nobody', 'Numbered');
         insert into guardian (id, student_id, name) values ('lost', 'nameless', 'Lost Parent');"
    )))
    .execute(&k.world.owner)
    .await
    .unwrap();
    let students = k
        .post(&checks("students"), &f.admin, &json!({}))
        .await
        .json();
    assert_eq!(
        (
            students["passed"].as_bool(),
            students["wouldAdd"].as_i64(),
            students["wouldRefuse"].as_i64()
        ),
        (Some(false), Some(1), Some(0)),
        "{students}"
    );
    let guardians = k
        .post(&checks("guardians"), &f.admin, &json!({}))
        .await
        .json();
    assert_eq!(
        (
            guardians["passed"].as_bool(),
            guardians["wouldAdd"].as_i64(),
            guardians["wouldRefuse"].as_i64()
        ),
        (Some(false), Some(0), Some(1))
    );
    assert_eq!(
        guardians["findings"],
        json!([{"line": 2, "message": "The student's admission no. is missing."}])
    );
    // The latest check of each list, and only those, in the institution's words.
    let latest = k
        .get("/v1/data-records/restore-checks", &f.admin)
        .await
        .json();
    let mut seen: Vec<String> = latest["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| format!("{}:{}", c["dataset"].as_str().unwrap(), c["passed"]))
        .collect();
    seen.sort();
    assert_eq!(seen, ["guardians:false", "students:false"]);
    assert_eq!(
        latest["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["dataset"] == "guardians")
            .unwrap()["findings"],
        guardians["findings"]
    );
    // A second check of the same list replaces the first as the latest one.
    sqlx::query("delete from student where id = 'nameless'")
        .execute(&k.world.owner)
        .await
        .unwrap();
    let again = k
        .post(&checks("students"), &f.admin, &json!({}))
        .await
        .json();
    assert_eq!(again["passed"], true);
    let latest = k
        .get("/v1/data-records/restore-checks", &f.admin)
        .await
        .json();
    let student = latest["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["dataset"] == "students")
        .unwrap();
    assert_eq!(student["id"], again["id"]);
    // Another institution sees none of them.
    assert_eq!(
        k.get("/v1/data-records/restore-checks", &f.owner_b)
            .await
            .json()["checks"],
        json!([])
    );
}

async fn a_check_keeps_the_first_twenty_problems_and_counts_all(f: &Fx) {
    let k = &f.rig;
    sqlx::query(
        "insert into guardian (id, student_id, name)
         select 'g-' || n, 's2-w-data-alpha', 'Parent ' || n from generate_series(1, 25) n",
    )
    .execute(&k.world.owner)
    .await
    .unwrap();
    sqlx::query("update student set admission_number = null where id = 's2-w-data-alpha'")
        .execute(&k.world.owner)
        .await
        .unwrap();
    let check = k
        .post(&checks("guardians"), &f.admin, &json!({}))
        .await
        .json();
    assert_eq!(check["findings"].as_array().unwrap().len(), 20);
    assert!(
        check["wouldRefuse"].as_i64().unwrap() >= 26,
        "every row is still checked: {check}"
    );
}

async fn the_application_isolates_on_its_own(f: &Fx) {
    let k = &f.rig;
    // This institution has downloaded, imported and checked.
    let mine = download(f, &f.admin, "students").await;
    let check = k
        .post(&checks("students"), &f.admin, &json!({}))
        .await
        .json();
    sqlx::query("insert into data_import (id, workspace_id, kind, checksum, row_count, created, already_there, left_out) values ('imp-mine', $1, 'books', 'x', 1, 1, 0, 0)")
        .bind(A)
        .execute(&k.world.owner)
        .await
        .unwrap();
    // The other one asks without row-level security behind it: it still sees none of that.
    let router = k.without_rls();
    for (path, id) in [
        (
            "/v1/data-records/exports",
            mine["exportId"].as_str().unwrap(),
        ),
        ("/v1/data-records/imports", "imp-mine"),
        (
            "/v1/data-records/restore-checks",
            check["id"].as_str().unwrap(),
        ),
    ] {
        let theirs = k
            .raw(&router, "GET", path, Some(&f.owner_b), &[], Vec::new())
            .await;
        assert_eq!(theirs.status, StatusCode::OK);
        assert!(!theirs.text().contains(id), "{path}: {}", theirs.text());
        assert!(!theirs.text().contains(MARK_A), "{path}");
        let own = k
            .raw(&router, "GET", path, Some(&f.owner), &[], Vec::new())
            .await;
        assert!(
            own.text().contains(id),
            "{path}: this institution does see its own"
        );
    }
    let catalogue = k
        .raw(
            &router,
            "GET",
            "/v1/data-records/exports/datasets",
            Some(&f.owner_b),
            &[],
            Vec::new(),
        )
        .await
        .json();
    let students = catalogue["datasets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["dataset"] == "students")
        .unwrap();
    assert_eq!(students["rows"], 2, "counted over its own students only");
    for list in LISTS {
        for (method, path) in [("POST", exports(list)), ("POST", checks(list))] {
            let reply = k
                .raw(&router, method, &path, Some(&f.owner_b), &[], Vec::new())
                .await;
            assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.text());
            assert!(!reply.text().contains(MARK_A), "{path}");
        }
    }
    let b = k
        .raw(
            &router,
            "POST",
            &exports("students"),
            Some(&f.owner_b),
            &[],
            Vec::new(),
        )
        .await
        .text();
    assert!(
        b.contains(MARK_B),
        "a list holds one institution's records even with no row-level security"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn data_records_end_to_end() {
    let server = TempPostgres::start()
        .await
        .expect("start the throwaway PostgreSQL");
    let local = tokio::task::LocalSet::new();
    let failed = local
        .run_until(async {
            let mut failed: Vec<&str> = Vec::new();
            // Each case runs on its own fixture; one that fails does not hide the others.
            macro_rules! case {
                ($name:ident) => {{
                    let f = std::sync::Arc::new(fixture(&server).await);
                    let seen = f.clone();
                    if tokio::task::spawn_local(async move { $name(&seen).await })
                        .await
                        .is_err()
                    {
                        failed.push(stringify!($name));
                    }
                }};
            }
            case!(who_may_ask);
            case!(every_list);
            case!(what_the_lists_contain);
            case!(the_same_data_has_the_same_checksum);
            case!(the_log_of_downloads);
            case!(only_the_lists_that_exist);
            case!(a_list_longer_than_a_download_is_refused);
            case!(a_download_is_never_handed_over_without_its_log_entry);
            case!(a_download_reads_one_moment_of_the_database);
            case!(a_restore_check_reads_one_moment_of_the_database);
            case!(the_log_of_imports);
            case!(restore_checks);
            case!(restore_checks_name_what_a_restore_would_double_or_lose);
            case!(a_check_keeps_the_first_twenty_problems_and_counts_all);
            case!(the_application_isolates_on_its_own);
            failed
        })
        .await;
    assert!(failed.is_empty(), "cases that failed: {failed:?}");
}
