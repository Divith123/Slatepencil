//! The doors, as in `card-scans.e2e-spec.ts`: a card that opens one, one that does not, one that
//! has been withdrawn, a withdrawal and a scan at the same moment, and reading the scans.

use domain_campus::cards::code_of;
use http::StatusCode;
use serde_json::json;

use super::{A, B, Fx, Put, support::SECRET};

pub(crate) async fn a_card_that_opens_a_door(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let staff = f.template("Staff card", "staff", 12).await;
    let gate = f.zone("Main gate", "everyone", true).await;
    let card = f.card(&f.asha, &student).await;
    let granted = f.scan(&f.code(&card), &gate).await;
    assert_eq!(granted.status, StatusCode::OK, "{}", granted.body);
    assert_eq!(
        granted.body,
        json!({"granted": true, "reason": null, "message": "Welcome.", "zoneName": "Main gate",
               "holder": {"kind": "student", "name": "Asha Student1", "number": "A-1", "group": "Class 5"},
               "cardLabel": "ID-000001"})
    );
    // The scan is recorded, with what was decided and not the code.
    let scans = w.get("/v1/scans", &f.gate).await;
    assert_eq!(scans.body["total"], 1);
    let scan = &scans.body["scans"][0];
    assert_eq!(
        (
            scan["granted"].clone(),
            scan["zoneName"].clone(),
            scan["cardLabel"].clone(),
            scan["holderName"].clone(),
            scan["actorName"].clone(),
            scan["message"].clone()
        ),
        (
            json!(true),
            json!("Main gate"),
            json!("ID-000001"),
            json!("Asha Student1"),
            json!("Person gate"),
            json!("Welcome.")
        )
    );
    assert!(!scans.body.to_string().contains(&f.code(&card)));
    let stored: String = sqlx::query_scalar("select card_scan::text from card_scan")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert!(
        !stored.contains("SP1."),
        "the code that was scanned is never kept"
    );
    // Staff on leave are let in; one who has left is turned away.
    let rao = f.issue("staff", &f.mr_rao, &staff, json!({})).await.body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("update staff_member set status = 'on_leave' where id = $1")
        .bind(&f.mr_rao)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(f.scan(&f.code(&rao), &gate).await.body["granted"], true);
    sqlx::query("update staff_member set status = 'left' where id = $1")
        .bind(&f.mr_rao)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let left = f.scan(&f.code(&rao), &gate).await;
    assert_eq!(
        (
            left.body["granted"].clone(),
            left.body["reason"].clone(),
            left.body["message"].clone()
        ),
        (
            json!(false),
            json!("holder_gone"),
            json!("They are no longer here, so the card opens nothing.")
        )
    );
}

pub(crate) async fn a_card_that_does_not(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "students", true).await;
    let lab = f.zone("Lab", "none", true).await;
    let card = f.card(&f.asha, &student).await;
    let reason =
        |reply: &super::Reply| (reply.body["granted"].clone(), reply.body["reason"].clone());
    // A door it was not given.
    let no_access = f.scan(&f.code(&card), &lab).await;
    assert_eq!(reason(&no_access), (json!(false), json!("no_access")));
    assert_eq!(
        no_access.body["message"],
        "This card does not open this door."
    );
    assert_eq!(
        no_access.body["holder"]["name"], "Asha Student1",
        "the person at the door sees whose card it is"
    );
    // The days and hours it was given for.
    let path = format!("/v1/cards/{card}/access");
    let dow: i64 = f
        .world
        .count("select extract(dow from (now() at time zone 'UTC'))::int")
        .await;
    let all: i64 = 127;
    w.put(
        &path,
        &f.admin,
        &json!({"zones": [{"zoneId": gate, "weekdays": all & !(1 << dow)}]}),
    )
    .await;
    let off_day = f.scan(&f.code(&card), &gate).await;
    assert_eq!(
        (reason(&off_day), off_day.body["message"].clone()),
        (
            (json!(false), json!("outside_hours")),
            json!("This card does not open this door at this time.")
        )
    );
    w.put(
        &path,
        &f.admin,
        &json!({"zones": [{"zoneId": gate, "weekdays": 1 << dow}]}),
    )
    .await;
    assert_eq!(f.scan(&f.code(&card), &gate).await.body["granted"], true);
    w.put(
        &path,
        &f.admin,
        &json!({"zones": [{"zoneId": gate, "validUntil": "2000-01-01"}]}),
    )
    .await;
    assert_eq!(
        reason(&f.scan(&f.code(&card), &gate).await),
        (json!(false), json!("outside_hours"))
    );
    w.put(&path, &f.admin, &json!({"zones": [{"zoneId": gate}]}))
        .await;
    // A door closed to cards, and let in again when it opens.
    w.put(
        &format!("/v1/cards/zones/{gate}"),
        &f.admin,
        &json!({"name": "Main gate", "defaultFor": "students", "open": false}),
    )
    .await;
    let closed = f.scan(&f.code(&card), &gate).await;
    assert_eq!(
        (reason(&closed), closed.body["message"].clone()),
        (
            (json!(false), json!("zone_closed")),
            json!("This door is closed to cards.")
        )
    );
    w.put(
        &format!("/v1/cards/zones/{gate}"),
        &f.admin,
        &json!({"name": "Main gate", "defaultFor": "students", "open": true}),
    )
    .await;
    assert_eq!(f.scan(&f.code(&card), &gate).await.body["granted"], true);
    // Before its first day and after its last.
    sqlx::query("update card_credential set valid_from = (now() at time zone 'UTC')::date + 3, valid_until = (now() at time zone 'UTC')::date + 30").execute(&f.world.owner).await.unwrap();
    let early = f.scan(&f.code(&card), &gate).await;
    assert_eq!(
        (reason(&early), early.body["message"].clone()),
        (
            (json!(false), json!("not_yet_valid")),
            json!("This card is not valid yet.")
        )
    );
    sqlx::query("update card_credential set valid_from = '2020-01-01', valid_until = '2020-12-31'")
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        f.scan(&f.code(&card), &gate).await.body["reason"],
        "expired"
    );
    sqlx::query("update card_credential set valid_from = '2020-01-01', valid_until = '2099-12-31'")
        .execute(&f.world.owner)
        .await
        .unwrap();
    // Opens nothing once its holder is no longer here, however the holder went.
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&f.asha)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        f.scan(&f.code(&card), &gate).await.body["reason"],
        "holder_gone"
    );
    sqlx::query("update student set status = 'active' where id = $1")
        .bind(&f.asha)
        .execute(&f.world.owner)
        .await
        .unwrap();
    sqlx::query("update card_credential set student_id = null")
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        f.scan(&f.code(&card), &gate).await.body["reason"],
        "holder_gone",
        "a holder who was deleted"
    );
    sqlx::query("update card_credential set student_id = $1")
        .bind(&f.asha)
        .execute(&f.world.owner)
        .await
        .unwrap();

    // A code that is not one of ours, however it is made up, names no card.
    let good = f.code(&card);
    let tampered = format!(
        "{}{}",
        &good[..good.len() - 1],
        if good.ends_with('A') { 'B' } else { 'A' }
    );
    let strange = [
        "garbage".to_owned(),
        tampered,
        format!("  {good}  ").replace("SP1", "sp1"),
        good.replace("SP1", "SP2"),
        code_of(SECRET, B, &card),
        code_of("another secret", A, &card),
        code_of(SECRET, A, "3f2c1a9e-0000-4000-8000-0000000000ee"),
        format!("{good}x"),
        good.to_uppercase(),
    ];
    for code in &strange {
        let reply = f.scan(code, &gate).await;
        assert_eq!(reply.status, StatusCode::OK, "{code}");
        assert_eq!(
            (
                reason(&reply),
                reply.body["message"].clone(),
                reply.body["holder"].clone(),
                reply.body["cardLabel"].clone()
            ),
            (
                (json!(false), json!("unknown")),
                json!("This is not one of our cards."),
                json!(null),
                json!(null)
            ),
            "{code}"
        );
    }
    assert_eq!(
        f.scan(&format!("  {good}\n"), &gate).await.body["granted"],
        true,
        "surrounding spaces are trimmed"
    );
    for (code, message) in [
        ("", "Scan a card."),
        (&"x".repeat(481), "That is not a card code."),
    ] {
        let reply = w
            .post(
                "/v1/scans/verify",
                &f.gate,
                &json!({"code": code, "zoneId": gate}),
            )
            .await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message))
        );
    }
    assert_eq!(
        w.post("/v1/scans/verify", &f.gate, &json!({"code": good}))
            .await
            .body["detail"],
        "Choose the door."
    );
    // A door that is not there, is another institution's, or is retired is not looked up.
    let foreign: String = sqlx::query_scalar("insert into card_zone (id, workspace_id, name) values ('3f2c1a9e-0000-4000-8000-0000000000bb', 'w-bbbbbbbb', 'Foreign') returning id").fetch_one(&f.world.owner).await.unwrap();
    w.post(
        &format!("/v1/cards/zones/{lab}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    for door in [
        foreign.as_str(),
        "3f2c1a9e-0000-4000-8000-0000000000ee",
        lab.as_str(),
    ] {
        let reply = f.scan(&good, door).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (
                StatusCode::NOT_FOUND,
                Some("That door is not set up for cards.")
            ),
            "{door}"
        );
    }
}

pub(crate) async fn a_withdrawn_card(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "students", true).await;
    for (reason, words) in [
        ("lost", "This card was reported lost."),
        ("stolen", "This card was reported stolen."),
        ("damaged", "This card was withdrawn after it was damaged."),
        ("left", "This card was withdrawn when they left."),
        ("other", "This card was withdrawn."),
    ] {
        let holder = f
            .world
            .student(A, 30 + u32::try_from(words.len()).unwrap())
            .await;
        let card = f.card(&holder, &student).await;
        let code = f.code(&card);
        assert_eq!(f.scan(&code, &gate).await.body["granted"], true);
        let body = if reason == "other" {
            json!({"reason": reason, "note": "Chewed"})
        } else {
            json!({"reason": reason})
        };
        assert_eq!(
            w.post(&format!("/v1/cards/{card}/withdraw"), &f.admin, &body)
                .await
                .status,
            StatusCode::OK
        );
        // Opens nothing with the code it was printed with, or one a scanner saw earlier, and says why.
        let again = f.scan(&code, &gate).await;
        assert_eq!(
            (
                again.body["granted"].clone(),
                again.body["reason"].clone(),
                again.body["message"].clone()
            ),
            (json!(false), json!("revoked"), json!(words)),
            "{reason}"
        );
    }
    // Replaced: the new card opens while the card it replaces opens nothing.
    let holder = f.world.student(A, 99).await;
    let old = f.card(&holder, &student).await;
    let replaced = w
        .post(
            &format!("/v1/cards/{old}/replace"),
            &f.admin,
            &json!({"reason": "replaced"}),
        )
        .await;
    let new = replaced.body["id"].as_str().unwrap();
    let old_scan = f.scan(&f.code(&old), &gate).await;
    assert_eq!(
        (
            old_scan.body["reason"].clone(),
            old_scan.body["message"].clone()
        ),
        (
            json!("revoked"),
            json!("A newer card has replaced this one.")
        )
    );
    assert_eq!(f.scan(&f.code(new), &gate).await.body["granted"], true);
    // Stays withdrawn when its access is changed or its holder gets a new card.
    let path = format!("/v1/cards/{old}/access");
    assert_eq!(
        w.put(&path, &f.admin, &json!({"zones": [{"zoneId": gate}]}))
            .await
            .status,
        StatusCode::CONFLICT
    );
    assert_eq!(f.scan(&f.code(&old), &gate).await.body["reason"], "revoked");
    // It is looked at before anything else about it: even a closed door, an expired card.
    sqlx::query("update card_zone set open = false")
        .execute(&f.world.owner)
        .await
        .unwrap();
    sqlx::query("update card_credential set valid_from = '1999-01-01', valid_until = '2000-01-01' where id = $1")
        .bind(&old)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(f.scan(&f.code(&old), &gate).await.body["reason"], "revoked");
}

pub(crate) async fn a_withdrawal_and_a_scan_at_once(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "students", true).await;
    let card = f.card(&f.asha, &student).await;
    let code = f.code(&card);
    // Make a scan slow, so a withdrawal arrives while it is being decided.
    sqlx::raw_sql(
        "create function slow_scan() returns trigger language plpgsql as $$ begin perform pg_sleep(0.5); return new; end $$;
         create trigger slow_scan before insert on card_scan for each row execute function slow_scan();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let path = format!("/v1/cards/{card}/withdraw");
    let (code, gate_id, path) = (&code, &gate, &path);
    let both = super::support::join_all(2, |i| async move {
        let started = std::time::Instant::now();
        let reply = if i == 0 {
            f.scan(code, gate_id).await
        } else {
            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            let started = std::time::Instant::now();
            let reply = w.post(path, &f.admin, &json!({"reason": "stolen"})).await;
            return (reply, started.elapsed());
        };
        (reply, started.elapsed())
    })
    .await;
    let scan = both
        .iter()
        .find(|(r, _)| r.body.get("granted").is_some())
        .unwrap();
    let withdrawal = both
        .iter()
        .find(|(r, _)| r.body.get("state").is_some())
        .unwrap();
    assert_eq!(
        scan.0.body["granted"], true,
        "it began before the withdrawal"
    );
    assert_eq!(withdrawal.0.status, StatusCode::OK, "{}", withdrawal.0.body);
    // The withdrawal waited for the scan in flight: it began 150ms into a scan that takes 500ms.
    assert!(
        withdrawal.1 >= std::time::Duration::from_millis(250),
        "a withdrawal waits for the scan being decided; it took {:?}",
        withdrawal.1
    );
    // A scan that starts after the withdrawal has returned is never granted.
    let late = f.scan(code, gate_id).await;
    assert_eq!(
        (late.body["granted"].clone(), late.body["reason"].clone()),
        (json!(false), json!("revoked"))
    );
    // Every scan of a burst is recorded, in an order of its own.
    sqlx::query("drop trigger slow_scan on card_scan")
        .execute(&f.world.owner)
        .await
        .unwrap();
    let burst = super::support::join_all(20, |_| f.scan(code, gate_id)).await;
    assert!(burst.iter().all(|r| r.body["reason"] == "revoked"));
    assert_eq!(f.world.count("select count(*) from card_scan").await, 22);
    assert_eq!(
        f.world
            .count("select count(distinct seq) from card_scan")
            .await,
        22
    );
}

pub(crate) async fn reading_the_scans(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "students", true).await;
    let lab = f.zone("Lab", "none", true).await;
    let card = f.card(&f.asha, &student).await;
    let revoked = f.card(&f.ben, &student).await;
    w.post(
        &format!("/v1/cards/{revoked}/withdraw"),
        &f.admin,
        &json!({"reason": "lost"}),
    )
    .await;
    f.scan(&f.code(&card), &gate).await;
    f.scan(&f.code(&card), &lab).await;
    f.scan(&f.code(&revoked), &gate).await;
    f.scan("garbage", &gate).await;
    // The day is counted, and the ones turned away for a withdrawn card are singled out.
    let today = w.get("/v1/scans/today", &f.gate).await;
    assert_eq!(
        (
            today.body["granted"].clone(),
            today.body["denied"].clone(),
            today.body["withdrawn"].clone(),
            today.body["day"].clone()
        ),
        (json!(1), json!(3), json!(1), json!(f.today().await))
    );
    // Newest first; by outcome, door and day.
    let list = w.get("/v1/scans", &f.gate).await;
    assert_eq!(list.body["total"], 4);
    let reasons: Vec<&str> = list.body["scans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["reason"].as_str().unwrap_or("granted"))
        .collect();
    assert_eq!(reasons, ["unknown", "revoked", "no_access", "granted"]);
    assert_eq!(
        list.body["scans"][0]["message"],
        "This is not one of our cards."
    );
    assert_eq!(list.body["scans"][0]["cardLabel"], json!(null));
    assert_eq!(
        list.body["scans"][1]["message"], "This card was withdrawn.",
        "the list says it plainly, not by reason"
    );
    assert_eq!(
        w.get("/v1/scans?granted=false", &f.gate).await.body["total"],
        3
    );
    assert_eq!(
        w.get("/v1/scans?granted=true", &f.gate).await.body["total"],
        1
    );
    assert_eq!(
        w.get(&format!("/v1/scans?zoneId={lab}"), &f.gate)
            .await
            .body["total"],
        1
    );
    assert_eq!(
        w.get("/v1/scans?day=2001-01-01", &f.gate).await.body["total"],
        0
    );
    assert_eq!(
        w.get("/v1/scans?limit=1&offset=3", &f.gate).await.body["scans"][0]["reason"],
        json!(null)
    );
    assert_eq!(
        w.get("/v1/scans?day=2026-13-45", &f.gate).await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        w.get("/v1/scans?granted=maybe", &f.gate).await.status,
        StatusCode::BAD_REQUEST
    );
    // The doors a scanner can be set to are the ones in use.
    w.post(
        &format!("/v1/cards/zones/{lab}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    let zones = w.get("/v1/scans/zones", &f.gate).await;
    assert_eq!(zones.body["zones"].as_array().unwrap().len(), 1);
    assert_eq!(zones.body["zones"][0]["name"], "Main gate");
    // The scans of a card outlive its holder.
    sqlx::query("update card_credential set student_id = null where id = $1")
        .bind(&card)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(w.get("/v1/scans", &f.gate).await.body["total"], 4);
}

pub(crate) async fn another_institution(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "students", true).await;
    let card = f.card(&f.asha, &student).await;
    f.scan(&f.code(&card), &gate).await;
    // B's owner sees none of A's, and cannot scan at A's door.
    assert_eq!(w.get("/v1/scans", &f.owner_b).await.body["total"], 0);
    assert_eq!(
        w.get("/v1/scans/today", &f.owner_b).await.body["granted"],
        0
    );
    assert_eq!(
        w.get("/v1/scans/zones", &f.owner_b).await.body["zones"],
        json!([])
    );
    assert_eq!(w.get("/v1/cards", &f.owner_b).await.body["total"], 0);
    assert_eq!(w.get("/v1/cards/log", &f.owner_b).await.body["total"], 0);
    let at_a = w
        .post(
            "/v1/scans/verify",
            &f.owner_b,
            &json!({"code": f.code(&card), "zoneId": gate}),
        )
        .await;
    assert_eq!(at_a.status, StatusCode::NOT_FOUND);
    // A's code at B's own door names nothing: it is signed for A.
    let theirs: String = sqlx::query_scalar("insert into card_zone (id, workspace_id, name) values ('3f2c1a9e-0000-4000-8000-0000000000bb', 'w-bbbbbbbb', 'Gate') returning id").fetch_one(&f.world.owner).await.unwrap();
    let reply = w
        .post(
            "/v1/scans/verify",
            &f.owner_b,
            &json!({"code": f.code(&card), "zoneId": theirs}),
        )
        .await;
    assert_eq!(
        (reply.body["granted"].clone(), reply.body["reason"].clone()),
        (json!(false), json!("unknown"))
    );
    // The application isolates on its own: the same holds when the database does not.
    let alone = w.without_rls();
    assert_eq!(alone.get("/v1/cards", &f.owner_b).await.body["total"], 0);
    assert_eq!(
        alone
            .get(&format!("/v1/cards/{card}"), &f.owner_b)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        alone
            .post(
                "/v1/cards",
                &f.owner_b,
                &json!({"holderKind": "student", "holderId": f.asha, "templateId": student})
            )
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        alone
            .post("/v1/cards/print", &f.owner_b, &json!({"ids": [card]}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        alone.get("/v1/scans", &f.owner_b).await.body["total"],
        1,
        "only its own scan of A's code"
    );
    assert_eq!(
        f.world
            .count("select count(*) from card_scan where workspace_id = 'w-aaaaaaaa'")
            .await,
        1
    );
}
