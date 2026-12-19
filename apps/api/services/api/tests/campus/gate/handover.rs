//! "handing a child over" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

fn outcome(result: &Value) -> (String, Option<String>) {
    (
        result["outcome"].as_str().unwrap().to_owned(),
        result["reason"].as_str().map(str::to_owned),
    )
}

fn held(reason: &str) -> (String, Option<String>) {
    ("held".to_owned(), Some(reason.to_owned()))
}

pub(crate) async fn handing_a_child_over(f: &Fx) {
    let w = &f.world;
    // "hands a child to someone authorised whose identity was checked, and records it"
    let (child, _, grant) = f.authorised("Indu").await;
    let grant_id = grant["id"].as_str().unwrap();
    let result = f
        .handover(json!({"studentId": child, "grantId": grant_id, "idChecked": true, "idNote": "Aadhaar"}))
        .await;
    assert_eq!(outcome(&result), ("released".to_owned(), None));
    assert_eq!(result["message"], "Handed over to Meena Nair.");
    let found = f.lookup("indu").await;
    assert_eq!(found[0]["out"]["to"], "Meena Nair");
    assert!(found[0]["out"]["at"].as_str().unwrap().ends_with('Z'));
    let row: (String, String, bool, String, String, Option<String>) = sqlx::query_as(
        "select released_to, relation, id_checked, id_note, actor_name, permission_id from gate_release where id = $1",
    )
    .bind(result["releaseId"].as_str().unwrap())
    .fetch_one(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(
        row,
        (
            "Meena Nair".to_owned(),
            "mother".to_owned(),
            true,
            "Aadhaar".to_owned(),
            "Person officer".to_owned(),
            Some(grant_id.to_owned())
        )
    );
    let log = f.log("kind=release.released").await;
    let summary = log["events"][0]["summary"].as_str().unwrap();
    assert_eq!(
        summary,
        "Indu Nair was handed to Meena Nair (mother), identity checked."
    );
    // The handover is on the board and in today's list, with the child and the officer named.
    let board = w.get("/v1/gate/today", &f.officer).await;
    assert_eq!(board.body["childrenOut"], 1);
    let today = f.releases("today").await;
    assert_eq!(today[0]["studentName"], "Indu Nair");
    assert_eq!(today[0]["officerName"], "Person officer");
    assert_eq!(today[0]["outcome"], "released");
    assert_eq!(today[0]["message"], "");
    assert_eq!(today[0]["reason"], Value::Null);
    assert_eq!(today[0]["idChecked"], true);

    // "does not let one person's permission hand a child to another"
    let kiran = f.child("Kiran", "Nair", None).await;
    let grant = f
        .permit(json!({"studentId": kiran, "effect": "allow", "personName": "Meena Nair"}))
        .await;
    let result = f
        .handover(json!({"studentId": kiran, "grantId": grant["id"], "name": "Somebody Else", "idChecked": true}))
        .await;
    assert_eq!(outcome(&result).0, "released");
    let to: String = sqlx::query_scalar("select released_to from gate_release where id = $1")
        .bind(result["releaseId"].as_str().unwrap())
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(to, "Meena Nair");

    // "will not use another child's permission for this child"
    let lata = f.child("Lata", "Nair", None).await;
    let manoj = f.child("Manoj", "Nair", None).await;
    let theirs = f
        .permit(json!({"studentId": manoj, "effect": "allow", "personName": "Parent P"}))
        .await;
    let result = f
        .handover(json!({"studentId": lata, "grantId": theirs["id"], "name": "Parent P", "idChecked": true}))
        .await;
    assert_eq!(outcome(&result), held("not_authorised"));
    // The relation typed beside a name is kept when no permission gives one.
    let rani = f.child("Rani", "Nair", None).await;
    let result = f
        .handover(
            json!({"studentId": rani, "name": "Aunt A", "relation": "aunt", "idChecked": true}),
        )
        .await;
    let relation: String = sqlx::query_scalar("select relation from gate_release where id = $1")
        .bind(result["releaseId"].as_str().unwrap())
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(relation, "aunt");
    // A child that is not there, and the sentences of the pipe.
    let ghost = f
        .release(json!({"studentId": "3f2c1a9e-0000-4000-8000-000000000001", "name": "P", "idChecked": true}))
        .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That person is not on the register.")
    );
}

pub(crate) async fn holding_what_is_not_in_order(f: &Fx) {
    // "holds the release when the identity was not checked"
    let (child, _, grant) = f.authorised("Indu").await;
    let result = f
        .handover(json!({"studentId": child, "grantId": grant["id"], "idChecked": false}))
        .await;
    assert_eq!(outcome(&result), held("id_not_checked"));
    assert!(
        result["message"]
            .as_str()
            .unwrap()
            .contains("A supervisor has been asked to decide")
    );
    assert_eq!(
        result["message"],
        "Meena Nair's identity was not checked. A supervisor has been asked to decide. Do not hand them over."
    );

    // "holds a release to someone nobody authorised, and records the attempt"
    let jaya = f.child("Jaya", "Nair", None).await;
    let result = f
        .handover(json!({"studentId": jaya, "name": "Stranger Danger", "idChecked": true}))
        .await;
    assert_eq!(outcome(&result), held("not_authorised"));
    let open = f.releases("open").await;
    assert_eq!(open.len(), 2, "the one for Indu waits too");
    let stranger = open
        .iter()
        .find(|r| r["releasedTo"] == "Stranger Danger")
        .unwrap();
    assert_eq!(stranger["outcome"], "held");
    assert_eq!(stranger["studentName"], "Jaya Nair");
    assert_eq!(
        stranger["message"],
        "Nobody has authorised Stranger Danger to collect them."
    );
    assert_eq!(open[0]["releasedTo"], "Meena Nair", "the oldest hold first");

    // "asks the officer to say who is collecting"
    let neha = f.child("Neha", "Nair", None).await;
    for body in [
        json!({"studentId": neha, "idChecked": true}),
        json!({"studentId": neha, "name": "   ", "idChecked": true}),
    ] {
        let reply = f.release(body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(
            said(&reply),
            "Say who is collecting, or pick them from the list."
        );
    }

    // "holds a child who has left the school"
    let (gone, _, grant) = f.authorised("Usha").await;
    sqlx::query("update student set status = 'former' where id = $1")
        .bind(&gone)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let result = f
        .handover(json!({"studentId": gone, "grantId": grant["id"], "idChecked": true}))
        .await;
    assert_eq!(outcome(&result), held("not_registered"));
    assert_eq!(
        result["message"],
        "They are not on the register any more. A supervisor has been asked to decide. Do not hand them over."
    );
    assert_eq!(f.lookup("usha").await, Vec::<Value>::new());

    // "does not let a stale list release": a permission picked from a list and since withdrawn, or
    // one that is not a permission to collect, authorises nobody.
    let (pat, mother, grant) = f.authorised("Pat").await;
    let bar = f.bar(&pat, &mother, "Court order").await;
    let barred = f
        .handover(json!({"studentId": pat, "grantId": bar["id"], "idChecked": true}))
        .await;
    assert_eq!(
        outcome(&barred),
        ("refused".to_owned(), Some("barred".to_owned()))
    );
    let _ = grant;
    let quin = f.child("Quin", "Nair", None).await;
    let somebody = f
        .permit(
            json!({"studentId": quin, "effect": "deny", "personName": "Bad B", "note": "Order"}),
        )
        .await;
    let result = f
        .handover(json!({"studentId": quin, "grantId": somebody["id"], "idChecked": true}))
        .await;
    assert_eq!(
        outcome(&result),
        ("refused".to_owned(), Some("barred".to_owned())),
        "a bar picked from the list is a bar"
    );
    // A bar that is not in force yet bars nobody now, and is not a permission to collect either.
    let rhea = f.child("Rhea", "Nair", None).await;
    let later = f
        .permit(json!({"studentId": rhea, "effect": "deny", "personName": "Later L", "note": "Order", "validFrom": f.day(2).await}))
        .await;
    let result = f
        .handover(json!({"studentId": rhea, "grantId": later["id"], "idChecked": true}))
        .await;
    assert_eq!(outcome(&result), held("not_authorised"));
}

pub(crate) async fn turning_a_barred_person_away(f: &Fx) {
    // "never hands a child to someone who is barred, however the officer puts it"
    let (child, mother, grant) = f.authorised("Indu").await;
    f.bar(&child, &mother, "Court order").await;
    for body in [
        json!({"grantId": grant["id"]}),
        json!({"name": "meena  NAIR"}),
        json!({"grantId": grant["id"], "name": "Someone Else"}),
    ] {
        let mut ask = json!({"studentId": child, "idChecked": true});
        for (key, value) in body.as_object().unwrap() {
            ask[key] = value.clone();
        }
        let result = f.handover(ask).await;
        assert_eq!(
            outcome(&result),
            ("refused".to_owned(), Some("barred".to_owned())),
            "{body}"
        );
        assert!(
            result["message"]
                .as_str()
                .unwrap()
                .ends_with("Do not hand them over. A supervisor can see this attempt.")
        );
    }
    let found = f.lookup("indu").await;
    assert_eq!(found[0]["authorisedNow"], json!([]));
    assert_eq!(found[0]["barredNow"], json!(["Meena Nair"]));
    assert_eq!(found[0]["out"], Value::Null);

    // "records a barred person's attempt on its own, even while another hold is waiting"
    let (child, _, grant) = f.authorised("Jyoti").await;
    let father = f.guardian_of(&child, "Ravi Nair", "father").await;
    f.bar(&child, &father, "Court order").await;
    let waiting = f
        .handover(json!({"studentId": child, "grantId": grant["id"], "idChecked": false}))
        .await;
    assert_eq!(outcome(&waiting), held("id_not_checked"));
    let turned_away = f
        .handover(json!({"studentId": child, "name": "ravi NAIR", "idChecked": true}))
        .await;
    assert_eq!(
        outcome(&turned_away),
        ("refused".to_owned(), Some("barred".to_owned()))
    );
    assert_ne!(turned_away["releaseId"], waiting["releaseId"]);
    let mut today: Vec<(String, String, String)> = f
        .releases("today")
        .await
        .iter()
        .filter(|r| r["studentId"] == json!(child))
        .map(|r| {
            (
                r["releasedTo"].as_str().unwrap().to_owned(),
                r["outcome"].as_str().unwrap().to_owned(),
                r["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    today.sort();
    assert_eq!(
        today,
        [
            (
                "Meena Nair".to_owned(),
                "held".to_owned(),
                "id_not_checked".to_owned()
            ),
            // Recorded as the officer typed it: that is the faithful record of who turned up.
            (
                "ravi NAIR".to_owned(),
                "refused".to_owned(),
                "barred".to_owned()
            ),
        ]
    );
    // Three attempts above, and this one.
    assert_eq!(
        f.world.get("/v1/gate/today", &f.officer).await.body["barredAttempts"],
        4
    );
    let log = f.log("kind=release.refused").await;
    assert!(
        log["events"][0]["summary"]
            .as_str()
            .unwrap()
            .contains("ravi NAIR was turned away")
    );
    let row: (String, Option<String>) =
        sqlx::query_as("select resolved_by_name, resolved_by from gate_release where id = $1")
            .bind(turned_away["releaseId"].as_str().unwrap())
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(row, ("Turned away by rule".to_owned(), None));

    // "keeps a turned-away barred person from blocking anyone else's handover or hold"
    let (child, _, grant) = f.authorised("Kavya").await;
    let father = f.guardian_of(&child, "Ravi Nair", "father").await;
    f.bar(&child, &father, "Court order").await;
    for _ in 0..3 {
        let result = f
            .handover(json!({"studentId": child, "name": "Ravi Nair", "idChecked": true}))
            .await;
        assert_eq!(outcome(&result).0, "refused");
    }
    let result = f
        .handover(json!({"studentId": child, "grantId": grant["id"], "idChecked": true}))
        .await;
    assert_eq!(outcome(&result).0, "released");
    assert_eq!(
        f.world.get("/v1/gate/today", &f.officer).await.body["barredAttempts"],
        7
    );
    let open: Vec<Value> = f
        .releases("open")
        .await
        .into_iter()
        .filter(|r| r["studentId"] == json!(child))
        .collect();
    assert_eq!(open, Vec::<Value>::new());

    // "hands the child over again once the bar is lifted, with the reason on record"
    let (child, mother, grant) = f.authorised("Lalit").await;
    let bar = f.bar(&child, &mother, "Court order").await;
    let refused = f
        .handover(json!({"studentId": child, "grantId": grant["id"], "idChecked": true}))
        .await;
    assert_eq!(outcome(&refused).0, "refused");
    let lifted = f
        .world
        .post(
            &format!(
                "/v1/pickups/permissions/{}/revoke",
                bar["id"].as_str().unwrap()
            ),
            &f.admin,
            &json!({"note": "Order set aside on 5 Nov"}),
        )
        .await;
    assert_eq!(lifted.status, StatusCode::OK, "{}", lifted.body);
    let again = f
        .handover(json!({"studentId": child, "grantId": grant["id"], "idChecked": true}))
        .await;
    assert_eq!(outcome(&again).0, "released");
    let log = f.log("kind=permission.revoked").await;
    assert_eq!(
        log["events"][0]["summary"],
        "The bar on Meena Nair collecting Lalit Nair was lifted. Reason: Order set aside on 5 Nov"
    );
}

pub(crate) async fn children_who_are_out_and_back(f: &Fx) {
    let w = &f.world;
    // "holds a second handover of a child who is already out"
    let (child, _, grant) = f.authorised("Indu").await;
    let ask = json!({"studentId": child, "grantId": grant["id"], "idChecked": true});
    let first = f.handover(ask.clone()).await;
    assert_eq!(outcome(&first).0, "released");
    let second = f.handover(ask.clone()).await;
    assert_eq!(outcome(&second), held("already_out"));
    assert_eq!(
        second["message"],
        "They have already been released and have not come back. A supervisor has been asked to decide. Do not hand them over."
    );
    // "lets a child who came back be handed over again later"
    let release_id = first["releaseId"].as_str().unwrap();
    let back = w
        .post(
            &format!("/v1/gate/releases/{release_id}/return"),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(back.status, StatusCode::OK, "{}", back.body);
    assert!(back.body["returnedAt"].is_string());
    assert_eq!(back.body["outcome"], "released");
    let again = w
        .post(
            &format!("/v1/gate/releases/{release_id}/return"),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (
            StatusCode::CONFLICT,
            "That is not a handover that is still out."
        )
    );
    // The hold made while the child was out is still waiting, so this is held again.
    let held_again = f.handover(ask.clone()).await;
    assert_eq!(outcome(&held_again), held("pending_hold"));
    assert_eq!(
        held_again["releaseId"], second["releaseId"],
        "one hold stays open however many attempts follow it"
    );
    let log = f.log("kind=release.returned").await;
    assert_eq!(
        log["events"][0]["summary"],
        "Indu Nair, handed to Meena Nair, is back."
    );
    // A handover that was held, or refused, is not one that can come back.
    let hold = second["releaseId"].as_str().unwrap();
    let not_out = w
        .post(
            &format!("/v1/gate/releases/{hold}/return"),
            &f.officer,
            &json!({}),
        )
        .await;
    assert_eq!(not_out.status, StatusCode::CONFLICT);
    // "keeps one hold open for a child however many attempts follow it"
    let omar = f.child("Omar", "Nair", None).await;
    let one = f
        .handover(json!({"studentId": omar, "name": "Stranger 1", "idChecked": true}))
        .await;
    let two = f
        .handover(json!({"studentId": omar, "name": "Stranger 2", "idChecked": true}))
        .await;
    assert_eq!(outcome(&two), held("pending_hold"));
    assert_eq!(two["releaseId"], one["releaseId"]);
    assert_eq!(
        f.releases("open")
            .await
            .iter()
            .filter(|r| r["studentId"] == json!(omar))
            .count(),
        1
    );
    let held_lines: Vec<String> = f.log("kind=release.held&limit=100").await["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["summary"].as_str().unwrap().to_owned())
        .filter(|s| s.starts_with("Omar Nair"))
        .collect();
    assert_eq!(held_lines.len(), 2);
    assert!(held_lines.join(" ").contains("Stranger 2"));
    assert!(held_lines[0].contains("another attempt, by Stranger 2, while a hold was waiting"));
    assert_eq!(f.lookup("omar").await[0]["holdOpen"], true);
}

pub(crate) async fn looking_a_child_up(f: &Fx) {
    // "looks a child up only from a few letters, and answers with a handful at most"
    for n in 0..12 {
        f.child(&format!("Child{n}"), "Same", None).await;
    }
    assert_eq!(f.lookup("c").await, Vec::<Value>::new());
    assert_eq!(f.lookup("%20").await, Vec::<Value>::new());
    assert_eq!(f.lookup("child").await.len(), 8);
    // "tells two children with the same name apart by their number"
    f.child("Priya", "Singh", Some("GF-1")).await;
    f.child("Priya", "Singh", Some("GF-2")).await;
    let mut numbers: Vec<String> = f
        .lookup("priya%20singh")
        .await
        .iter()
        .map(|c| c["admissionNumber"].as_str().unwrap().to_owned())
        .collect();
    numbers.sort();
    assert_eq!(numbers, ["GF-1", "GF-2"]);
    // A search for a number finds the child; what comes back is no more than a handover needs.
    let found = f.lookup("gf-2").await;
    assert_eq!(found.len(), 1);
    let mut keys: Vec<&str> = found[0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "admissionNumber",
            "authorisedNow",
            "barredNow",
            "className",
            "holdOpen",
            "name",
            "out",
            "studentId"
        ]
    );
    // "shows a permission that holds for part of today only until it ends"
    let qadir = f.child("Qadir", "Nair", None).await;
    f.permit(json!({"studentId": qadir, "effect": "allow", "personName": "Day Visitor", "fromTime": "00:00", "untilTime": "23:59"}))
        .await;
    let minute: i32 = sqlx::query_scalar("select (extract(hour from now() at time zone 'utc')*60 + extract(minute from now() at time zone 'utc'))::int")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    if minute < 23 * 60 + 59 {
        let found = f.lookup("qadir").await;
        assert_eq!(found[0]["authorisedNow"][0]["name"], "Day Visitor");
        assert_eq!(found[0]["authorisedNow"][0]["untilTime"], "23:59");
    }
    // A child who has left is not offered.
    sqlx::query("update student set status = 'former' where first_name = 'Qadir'")
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(f.lookup("qadir").await, Vec::<Value>::new());
    let bad = f
        .world
        .get("/v1/gate/pickup/lookup?q=%20", &f.officer)
        .await;
    assert_eq!(bad.status, StatusCode::OK);
    let long = f
        .world
        .get(
            &format!("/v1/gate/pickup/lookup?q={}", "x".repeat(81)),
            &f.officer,
        )
        .await;
    assert_eq!(long.status, StatusCode::BAD_REQUEST);
}
