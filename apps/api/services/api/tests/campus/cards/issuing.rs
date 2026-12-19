//! Issuing, replacing and withdrawing cards, as in `cards.e2e-spec.ts`.

use http::StatusCode;
use serde_json::json;

use super::{CountText, Fx, Put};

pub(crate) async fn issuing_a_card(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let staff = f.template("Staff card", "staff", 24).await;
    let students_zone = f.zone("Main gate", "students", true).await;
    let staff_zone = f.zone("Staff room", "staff", true).await;
    let library = f.zone("Library", "none", true).await;
    let today = f.today().await;

    // A card copies who it is for and when it is good; a student gets the zones meant for students.
    let made = f.issue("student", &f.asha, &student, json!({})).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let card = &made.body;
    assert_eq!(
        (
            card["number"].clone(),
            card["label"].clone(),
            card["holderKind"].clone(),
            card["holderId"].clone(),
            card["holderName"].clone(),
            card["holderNumber"].clone(),
            card["holderGroup"].clone()
        ),
        (
            json!(1),
            json!("ID-000001"),
            json!("student"),
            json!(f.asha),
            json!("Asha Student1"),
            json!("A-1"),
            json!("Class 5")
        )
    );
    assert_eq!(
        (
            card["templateName"].clone(),
            card["accent"].clone(),
            card["state"].clone(),
            card["validFrom"].clone()
        ),
        (
            json!("Student card"),
            json!("sky"),
            json!("active"),
            json!(today)
        )
    );
    let until = f
        .world
        .count_text(&format!(
            "select ('{today}'::date + interval '12 months' - interval '1 day')::date::text"
        ))
        .await;
    assert_eq!(card["validUntil"], json!(until));
    assert_eq!(card["access"].as_array().unwrap().len(), 1);
    assert_eq!(card["access"][0]["zoneId"], json!(students_zone));
    assert_eq!(card["access"][0]["zoneName"], "Main gate");
    assert_eq!(
        (
            card["issuedByName"].clone(),
            card["revokedAt"].clone(),
            card["replacesLabel"].clone()
        ),
        (json!("Person admin"), json!(null), json!(null))
    );
    assert!(card["issuedAt"].as_str().unwrap().ends_with('Z'));
    // A member of staff gets the zones meant for staff, and any chosen besides.
    let rao = f
        .issue("staff", &f.mr_rao, &staff, json!({"zoneIds": [library]}))
        .await;
    assert_eq!(rao.status, StatusCode::CREATED, "{}", rao.body);
    let zones: Vec<&str> = rao.body["access"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["zoneName"].as_str().unwrap())
        .collect();
    assert_eq!(zones, ["Library", "Staff room"]);
    assert_eq!(
        (
            rao.body["holderGroup"].clone(),
            rao.body["holderNumber"].clone(),
            rao.body["holderName"].clone()
        ),
        (json!("Math teacher"), json!("E-1"), json!("Meera Rao"))
    );
    let _ = staff_zone;
    // It can start on a later day, and says so.
    let later = f.on(10).await;
    let upcoming = f
        .issue("student", &f.ben, &student, json!({"validFrom": later}))
        .await;
    assert_eq!(
        (
            upcoming.body["state"].clone(),
            upcoming.body["validFrom"].clone()
        ),
        (json!("upcoming"), json!(later))
    );
    // The same holder cannot have a second card in force; once it is withdrawn they can.
    let second = f.issue("student", &f.asha, &student, json!({})).await;
    assert_eq!(
        (second.status, second.code()),
        (StatusCode::CONFLICT, "card-in-force")
    );
    assert_eq!(
        second.body["detail"],
        "Asha Student1 already has a card in force. Withdraw it, or replace it, before making another."
    );
    let first_id = made.body["id"].as_str().unwrap();
    w.post(
        &format!("/v1/cards/{first_id}/withdraw"),
        &f.admin,
        &json!({"reason": "lost"}),
    )
    .await;
    let third = f.issue("student", &f.asha, &student, json!({})).await;
    assert_eq!(
        (third.status, third.body["number"].clone()),
        (StatusCode::CREATED, json!(4))
    );
    // The wrong template, a retired one, and anything from another institution.
    assert_eq!(
        f.issue("student", &f.ben, &staff, json!({})).await.body["detail"],
        "That template is for the other kind of card."
    );
    let gone = f.template("Old", "student", 3).await;
    w.post(
        &format!("/v1/cards/templates/{gone}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    assert_eq!(
        f.issue("student", &f.ben, &gone, json!({})).await.body["detail"],
        "That template is no longer used."
    );
    assert_eq!(
        f.issue("student", &f.other, &student, json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        f.issue(
            "student",
            &f.ben,
            "3f2c1a9e-0000-4000-8000-0000000000ee",
            json!({})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let foreign: String = sqlx::query_scalar("insert into card_zone (id, workspace_id, name) values ('3f2c1a9e-0000-4000-8000-0000000000bb', 'w-bbbbbbbb', 'Foreign') returning id").fetch_one(&f.world.owner).await.unwrap();
    assert_eq!(
        f.issue("student", &f.ben, &student, json!({"zoneIds": [foreign]}))
            .await
            .body["detail"],
        "One of those zones is not available."
    );
    // A retired zone is not offered.
    w.post(
        &format!("/v1/cards/zones/{library}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    assert_eq!(
        f.issue("staff", &f.ms_das, &staff, json!({"zoneIds": [library]}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // Someone who has left gets no card.
    sqlx::query("update staff_member set status = 'left' where id = $1")
        .bind(&f.ms_das)
        .execute(&f.world.owner)
        .await
        .unwrap();
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&f.ben)
        .execute(&f.world.owner)
        .await
        .unwrap();
    for (kind, id, template) in [("staff", &f.ms_das, &staff), ("student", &f.ben, &student)] {
        let reply = f.issue(kind, id, template, json!({})).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (
                StatusCode::NOT_FOUND,
                Some("That person is not on the register.")
            )
        );
    }
    for (body, message) in [
        (
            json!({}),
            "Say whether the card is for {a person} or for staff.",
        ),
        (
            json!({"holderKind": "student"}),
            "Choose who the card is for.",
        ),
        (
            json!({"holderKind": "student", "holderId": f.asha}),
            "Choose a card template.",
        ),
        (
            json!({"holderKind": "student", "holderId": f.asha, "templateId": student, "validFrom": "2026-13-45"}),
            "Choose the first day of the card.",
        ),
        (
            json!({"holderKind": "student", "holderId": f.asha, "templateId": student, "zoneIds": ["x"]}),
            "Choose zones from the list.",
        ),
    ] {
        let reply = w.post("/v1/cards", &f.admin, &body).await;
        assert_eq!(
            (reply.status, reply.body["detail"].as_str()),
            (StatusCode::BAD_REQUEST, Some(message)),
            "{body}"
        );
    }
    let real = w.post("/v1/cards", &f.admin, &json!({"holderKind": "student", "holderId": f.asha, "templateId": student, "validFrom": "2026-02-30"})).await;
    assert_eq!(
        real.body["detail"], "Choose the first day of the card.",
        "a date that is no day"
    );
    // Past year 9999 the legacy answered a 500; here it is a 400.
    let hosed = f.template("Long", "staff", 24).await;
    sqlx::query("update staff_member set status = 'active' where id = $1")
        .bind(&f.ms_das)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let far = f
        .issue(
            "staff",
            &f.ms_das,
            &hosed,
            json!({"validFrom": "9999-12-31"}),
        )
        .await;
    assert_eq!(
        (far.status, far.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("Choose the first day of the card.")
        )
    );
    let log = w.get("/v1/cards/log?kind=card.issued", &f.admin).await;
    assert_eq!(
        log.body["events"][3]["summary"],
        "Card ID-000001 was issued to Asha Student1."
    );
}

pub(crate) async fn issuing_at_once(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    // One holder, many people issuing at once: one card, the rest told they have one.
    sqlx::raw_sql(
        "create function slow_card() returns trigger language plpgsql as $$ begin perform pg_sleep(0.05); return new; end $$;
         create trigger slow_card before insert on card_credential for each row execute function slow_card();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let tries =
        super::support::join_all(6, |_| f.issue("student", &f.asha, &student, json!({}))).await;
    let made = tries
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let refused = tries
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .count();
    assert_eq!(
        (made, refused),
        (1, 5),
        "{:?}",
        tries
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        f.world.count("select count(*) from card_credential").await,
        1
    );
    // Numbers have no gaps and no repeats however many are issued at once.
    let mut people = vec![f.ben.clone()];
    for n in 10..18 {
        people.push(f.world.student(super::A, n).await);
    }
    let many = super::support::join_all(people.len(), |i| {
        f.issue("student", &people[i], &student, json!({}))
    })
    .await;
    assert!(
        many.iter().all(|r| r.status == StatusCode::CREATED),
        "{:?}",
        many.iter().map(|r| r.body.to_string()).collect::<Vec<_>>()
    );
    assert_eq!(
        f.world
            .count("select count(distinct number) from card_credential")
            .await,
        10
    );
    assert_eq!(
        f.world
            .count("select max(number) from card_credential")
            .await,
        10
    );
    let _ = w;
}

pub(crate) async fn replacing_a_card(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let gate = f.zone("Main gate", "students", true).await;
    let lab = f.zone("Lab", "none", true).await;
    let old = f.card(&f.asha, &student).await;
    let set = w
        .put(
            &format!("/v1/cards/{old}/access"),
            &f.admin,
            &json!({"zones": [
                {"zoneId": gate, "weekdays": 62, "fromTime": "08:00", "untilTime": "16:00"},
                {"zoneId": lab, "validUntil": "2099-01-01"}
            ]}),
        )
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);

    // The old card is withdrawn and the new made as one step, keeping what it opened.
    let replaced = w
        .post(
            &format!("/v1/cards/{old}/replace"),
            &f.admin,
            &json!({"reason": "damaged"}),
        )
        .await;
    assert_eq!(replaced.status, StatusCode::CREATED, "{}", replaced.body);
    let new = &replaced.body;
    assert_eq!(
        (
            new["number"].clone(),
            new["replacesLabel"].clone(),
            new["state"].clone()
        ),
        (json!(2), json!("ID-000001"), json!("active"))
    );
    assert_eq!(new["access"].as_array().unwrap().len(), 2);
    let main = new["access"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["zoneName"] == "Main gate")
        .unwrap();
    assert_eq!(
        (
            main["weekdays"].clone(),
            main["fromTime"].clone(),
            main["untilTime"].clone()
        ),
        (json!(62), json!("08:00"), json!("16:00"))
    );
    let was = w.get(&format!("/v1/cards/{old}"), &f.admin).await;
    assert_eq!(
        (
            was.body["state"].clone(),
            was.body["revokedReason"].clone(),
            was.body["revokedByName"].clone()
        ),
        (json!("revoked"), json!("damaged"), json!("Person admin"))
    );
    let log = w.get("/v1/cards/log?kind=card.replaced", &f.admin).await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "Card ID-000001 of Asha Student1 was replaced by ID-000002. Reason: damaged."
    );
    // Not a withdrawn card, not another institution's, and a reason is wanted for "other".
    let again = w
        .post(
            &format!("/v1/cards/{old}/replace"),
            &f.admin,
            &json!({"reason": "lost"}),
        )
        .await;
    assert_eq!(
        (again.status, again.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("That card was withdrawn already.")
        )
    );
    let new_id = new["id"].as_str().unwrap();
    assert_eq!(
        w.post(
            &format!("/v1/cards/{new_id}/replace"),
            &f.owner_b,
            &json!({"reason": "lost"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let other = w
        .post(
            &format!("/v1/cards/{new_id}/replace"),
            &f.admin,
            &json!({"reason": "other", "note": " x "}),
        )
        .await;
    assert_eq!(
        (other.status, other.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("Say why, so the record shows the reason.")
        )
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/{new_id}/replace"),
            &f.admin,
            &json!({"reason": "other", "note": "Chewed by a dog"})
        )
        .await
        .status,
        StatusCode::CREATED
    );
    // Still replaces a card whose template has been retired; with no template it keeps its last day,
    // and an expired card starts a year from today.
    let current: String =
        sqlx::query_scalar("select id from card_credential where status = 'active'")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    w.post(
        &format!("/v1/cards/templates/{student}/retire"),
        &f.admin,
        &json!({}),
    )
    .await;
    sqlx::query("update card_credential set valid_until = (now() at time zone 'UTC')::date + 40 where id = $1").bind(&current).execute(&f.world.owner).await.unwrap();
    let kept = w
        .post(
            &format!("/v1/cards/{current}/replace"),
            &f.admin,
            &json!({"reason": "lost"}),
        )
        .await;
    assert_eq!(kept.status, StatusCode::CREATED, "{}", kept.body);
    assert_eq!(
        kept.body["validUntil"],
        json!(f.on(40).await),
        "a card still good keeps its last day"
    );
    let current: String =
        sqlx::query_scalar("select id from card_credential where status = 'active'")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    sqlx::query("update card_credential set valid_from = '2020-01-01', valid_until = '2020-12-31' where id = $1").bind(&current).execute(&f.world.owner).await.unwrap();
    let expired = w
        .post(
            &format!("/v1/cards/{current}/replace"),
            &f.admin,
            &json!({"reason": "lost"}),
        )
        .await;
    let year = f.world.count_text("select ((now() at time zone 'UTC')::date + interval '12 months' - interval '1 day')::date::text").await;
    assert_eq!(expired.body["validUntil"], json!(year));

    // Two people replacing one card at once make one new card.
    let current: String =
        sqlx::query_scalar("select id from card_credential where status = 'active'")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    sqlx::raw_sql(
        "create function slow_card() returns trigger language plpgsql as $$ begin perform pg_sleep(0.05); return new; end $$;
         create trigger slow_card before insert on card_credential for each row execute function slow_card();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let path = format!("/v1/cards/{current}/replace");
    let path = &path;
    let before = f.world.count("select count(*) from card_credential").await;
    let tries = super::support::join_all(5, |_| async move {
        w.post(path, &f.admin, &json!({"reason": "lost"})).await
    })
    .await;
    assert_eq!(
        tries
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        tries
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    assert!(
        tries
            .iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT)
    );
    assert_eq!(
        f.world.count("select count(*) from card_credential").await,
        before + 1
    );
    assert_eq!(
        f.world
            .count("select count(*) from card_credential where status = 'active'")
            .await,
        1
    );
}

pub(crate) async fn withdrawing_a_card(f: &Fx) {
    let w = &f.world;
    let student = f.template("Student card", "student", 12).await;
    let id = f.card(&f.asha, &student).await;
    let done = w
        .post(
            &format!("/v1/cards/{id}/withdraw"),
            &f.admin,
            &json!({"reason": "stolen", "note": "  at the market  "}),
        )
        .await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(
        (
            done.body["state"].clone(),
            done.body["revokedReason"].clone(),
            done.body["revokedNote"].clone(),
            done.body["revokedByName"].clone()
        ),
        (
            json!("revoked"),
            json!("stolen"),
            json!("at the market"),
            json!("Person admin")
        )
    );
    assert!(done.body["revokedAt"].as_str().unwrap().ends_with('Z'));
    // Said again as the same answer to anyone later: it is done already.
    let again = w
        .post(
            &format!("/v1/cards/{id}/withdraw"),
            &f.admin,
            &json!({"reason": "lost"}),
        )
        .await;
    assert_eq!(
        (again.status, again.body["detail"].as_str()),
        (
            StatusCode::CONFLICT,
            Some("That card was withdrawn already.")
        )
    );
    let log = w.get("/v1/cards/log?kind=card.revoked", &f.admin).await;
    assert_eq!(
        log.body["events"][0]["summary"],
        "Card ID-000001 of Asha Student1 was withdrawn. Reason: stolen."
    );
    // A note is wanted for "another reason"; only the institution's own cards are found.
    let other = f.card(&f.ben, &student).await;
    let bare = w
        .post(
            &format!("/v1/cards/{other}/withdraw"),
            &f.admin,
            &json!({"reason": "other"}),
        )
        .await;
    assert_eq!(
        (bare.status, bare.body["detail"].as_str()),
        (
            StatusCode::BAD_REQUEST,
            Some("Say why, so the record shows the reason.")
        )
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/{other}/withdraw"),
            &f.admin,
            &json!({"reason": "other", "note": "ab"})
        )
        .await
        .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/{other}/withdraw"),
            &f.owner_b,
            &json!({"reason": "lost"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            "/v1/cards/3f2c1a9e-0000-4000-8000-0000000000ee/withdraw",
            &f.admin,
            &json!({"reason": "lost"})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.post(
            &format!("/v1/cards/{other}/withdraw"),
            &f.admin,
            &json!({"reason": "nope"})
        )
        .await
        .body["detail"],
        "Say why the card is being withdrawn."
    );
    // Done once however many people do it at once.
    let path = format!("/v1/cards/{other}/withdraw");
    let path = &path;
    let tries = super::support::join_all(6, |_| async move {
        w.post(path, &f.admin, &json!({"reason": "lost"})).await
    })
    .await;
    assert_eq!(
        tries.iter().filter(|r| r.status == StatusCode::OK).count(),
        1
    );
    assert_eq!(
        tries
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
        5
    );
    assert_eq!(
        f.world
            .count("select count(*) from card_event where kind = 'card.revoked'")
            .await,
        2
    );
}
