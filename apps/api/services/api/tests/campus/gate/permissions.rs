//! "who may collect a child" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

pub(crate) async fn saying_who_may_collect(f: &Fx) {
    let w = &f.world;
    // "authorises nobody by default, even the guardians on the record"
    let child = f.child("Asha", "Nair", None).await;
    f.guardian_of(&child, "Meena Nair", "mother").await;
    let found = f.lookup("asha").await;
    assert_eq!(found[0]["name"], "Asha Nair");
    assert_eq!(found[0]["authorisedNow"], json!([]));
    assert_eq!(found[0]["barredNow"], json!([]));
    assert_eq!(found[0]["out"], Value::Null);
    let held = f
        .handover(json!({"studentId": child, "name": "Meena Nair", "idChecked": true}))
        .await;
    assert_eq!(
        (held["outcome"].clone(), held["reason"].clone()),
        (json!("held"), json!("not_authorised"))
    );

    // "authorises a guardian, with their details from the record, and shows them at the gate"
    let bala = f.child("Bala", "Rao", Some("GF-201")).await;
    let mother = f.guardian_of(&bala, "Meena Rao", "mother").await;
    let made = w
        .post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": bala, "effect": "allow", "guardianId": mother, "idHint": "Aadhaar ending 4821"}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    for (key, value) in [
        ("personName", json!("Meena Rao")),
        ("relation", json!("mother")),
        ("phone", json!("98450 11122")),
        ("holdsNow", json!(true)),
        ("effect", json!("allow")),
        ("guardianId", json!(mother)),
        ("studentName", json!("Bala Rao")),
        ("admissionNumber", json!("GF-201")),
        ("className", json!("")),
        ("revokedAt", Value::Null),
    ] {
        assert_eq!(made.body[key], value, "{key}");
    }
    let at_the_gate = f.lookup("GF-201").await;
    let who = &at_the_gate[0]["authorisedNow"][0];
    assert_eq!(who["name"], "Meena Rao");
    assert_eq!(who["relation"], "mother");
    assert_eq!(who["idHint"], "Aadhaar ending 4821");
    assert_eq!(who["phone"], "98450 11122");
    // What was typed wins over the record.
    let typed = w
        .post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": bala, "effect": "allow", "guardianId": mother, "personName": "  M. Rao ", "relation": "aunt"}),
        )
        .await;
    assert_eq!(
        (
            typed.body["personName"].clone(),
            typed.body["relation"].clone()
        ),
        (json!("M. Rao"), json!("aunt"))
    );

    // "authorises every guardian in one step, skipping those who already are"
    let chitra = f.child("Chitra", "Nair", None).await;
    let m = f.guardian_of(&chitra, "Mother M", "mother").await;
    f.guardian_of(&chitra, "Father F", "father").await;
    f.permit(json!({"studentId": chitra, "effect": "allow", "guardianId": m}))
        .await;
    let all = w
        .post(
            "/v1/pickups/permissions/guardians",
            &f.admin,
            &json!({"studentId": chitra}),
        )
        .await;
    assert_eq!(all.status, StatusCode::CREATED, "{}", all.body);
    let people: Vec<&str> = all.body["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["personName"].as_str().unwrap())
        .collect();
    assert_eq!(people, ["Father F"]);
    let none = w
        .post(
            "/v1/pickups/permissions/guardians",
            &f.admin,
            &json!({"studentId": chitra}),
        )
        .await;
    assert_eq!(
        (none.status, none.body["permissions"].clone()),
        (StatusCode::CREATED, json!([]))
    );
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from gate_pickup_permission where student_id = '{chitra}'"
            ))
            .await,
        2
    );
    let missing = w
        .post(
            "/v1/pickups/permissions/guardians",
            &f.admin,
            &json!({"studentId": "3f2c1a9e-0000-4000-8000-000000000001"}),
        )
        .await;
    assert_eq!(
        (missing.status, said(&missing)),
        (StatusCode::NOT_FOUND, "That person is not on the register.")
    );

    // "takes a guardian only from the child's own record"
    let dev = f.child("Dev", "Nair", None).await;
    let stranger = f
        .guardian_of(
            &f.child("Other", "Nair", None).await,
            "Not Theirs",
            "mother",
        )
        .await;
    let theirs = w
        .post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": dev, "effect": "allow", "guardianId": stranger}),
        )
        .await;
    assert_eq!(theirs.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        said(&theirs),
        "That person is not one of this {person}'s {guardian.many}."
    );

    // "asks for a reason when someone is barred, and for a name"
    let esha = f.child("Esha", "Nair", None).await;
    for (body, sentence) in [
        (
            json!({"studentId": esha, "effect": "deny", "personName": "X Y"}),
            "Say why they are barred, so the next person to read it understands.",
        ),
        (
            json!({"studentId": esha, "effect": "allow"}),
            "Give the name of the person.",
        ),
        (
            json!({"studentId": esha, "effect": "allow", "personName": "X", "validFrom": "2026-11-05", "validUntil": "2026-11-04"}),
            "The last day cannot be before the first day.",
        ),
        (
            json!({"studentId": esha, "effect": "deny", "personName": " ", "validFrom": "2026-11-05", "validUntil": "2026-11-04"}),
            "Give the name of the person. Say why they are barred, so the next person to read it understands. The last day cannot be before the first day.",
        ),
    ] {
        let reply = w.post("/v1/pickups/permissions", &f.admin, &body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(said(&reply), sentence, "{body}");
    }
    let nobody = w
        .post(
            "/v1/pickups/permissions",
            &f.admin,
            &json!({"studentId": "3f2c1a9e-0000-4000-8000-000000000001", "effect": "allow", "personName": "P"}),
        )
        .await;
    assert_eq!(nobody.status, StatusCode::NOT_FOUND);
    // Nothing was kept of the permissions that were refused.
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from gate_pickup_permission where student_id = '{esha}'"
            ))
            .await,
        0
    );
}

pub(crate) async fn windows_and_withdrawals(f: &Fx) {
    let w = &f.world;
    // "limits a permission to its days, weekdays and hours"
    let child = f.child("Farid", "Nair", None).await;
    f.permit(
        json!({"studentId": child, "effect": "allow", "personName": "Uncle U",
                    "validFrom": f.day(1).await, "validUntil": f.day(5).await}),
    )
    .await;
    assert_eq!(f.lookup("farid").await[0]["authorisedNow"], json!([]));
    let held = f
        .handover(json!({"studentId": child, "name": "Uncle U", "idChecked": true}))
        .await;
    assert_eq!(
        (held["outcome"].clone(), held["reason"].clone()),
        (json!("held"), json!("outside_window"))
    );
    assert_eq!(
        held["message"],
        "Uncle U is authorised, but not at this time. A supervisor has been asked to decide. Do not hand them over."
    );
    // A permission for the other days of the week does not hold today, one for every day does.
    let today_bit: i32 =
        sqlx::query_scalar("select extract(dow from now() at time zone 'utc')::int")
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    let not_today = 127 - (1 << today_bit);
    let gina = f.child("Gina", "Nair", None).await;
    f.permit(json!({"studentId": gina, "effect": "allow", "personName": "Weekday W", "weekdays": not_today}))
        .await;
    f.permit(json!({"studentId": gina, "effect": "allow", "personName": "Today T", "weekdays": 1 << today_bit}))
        .await;
    let found = f.lookup("gina").await;
    let now: Vec<&str> = found[0]["authorisedNow"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].as_str().unwrap())
        .collect();
    assert_eq!(now, ["Today T"]);
    // A window that closed earlier today does not hold either.
    let hours = f.child("Hana", "Nair", None).await;
    f.permit(json!({"studentId": hours, "effect": "allow", "personName": "Morning M", "fromTime": "00:00", "untilTime": "00:01"}))
        .await;
    let minute: i32 = sqlx::query_scalar("select (extract(hour from now() at time zone 'utc')*60 + extract(minute from now() at time zone 'utc'))::int")
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    if minute > 1 {
        assert_eq!(f.lookup("hana").await[0]["authorisedNow"], json!([]));
    }

    // "withdraws a permission with a reason, once, and then it counts for nothing"
    let gauri = f.child("Gauri", "Nair", None).await;
    let made = f
        .permit(json!({"studentId": gauri, "effect": "allow", "personName": "Nanny N"}))
        .await;
    let id = made["id"].as_str().unwrap();
    let gone = w
        .post(
            &format!("/v1/pickups/permissions/{id}/revoke"),
            &f.admin,
            &json!({"note": "Left the family's service"}),
        )
        .await;
    assert_eq!(gone.status, StatusCode::OK, "{}", gone.body);
    assert_eq!(gone.body["holdsNow"], false);
    assert_eq!(gone.body["revokedNote"], "Left the family's service");
    assert!(gone.body["revokedAt"].is_string());
    let again = w
        .post(
            &format!("/v1/pickups/permissions/{id}/revoke"),
            &f.admin,
            &json!({"note": "again"}),
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (
            StatusCode::CONFLICT,
            "That permission was already withdrawn."
        )
    );
    let held = f
        .handover(json!({"studentId": gauri, "grantId": id, "idChecked": true}))
        .await;
    assert_eq!(
        (held["outcome"].clone(), held["reason"].clone()),
        (json!("held"), json!("not_authorised"))
    );
    let current = w
        .get(
            &format!("/v1/pickups/permissions?studentId={gauri}"),
            &f.admin,
        )
        .await;
    assert_eq!(current.body["permissions"], json!([]));
    let every = w
        .get(
            &format!("/v1/pickups/permissions?studentId={gauri}&show=all"),
            &f.admin,
        )
        .await;
    assert_eq!(every.body["permissions"].as_array().unwrap().len(), 1);
    let blank = w
        .post(
            &format!("/v1/pickups/permissions/{id}/revoke"),
            &f.admin,
            &json!({"note": " "}),
        )
        .await;
    assert_eq!(
        (blank.status, said(&blank)),
        (
            StatusCode::BAD_REQUEST,
            "Say why, so the record shows the reason."
        )
    );
    assert_eq!(
        f.kinds()
            .await
            .iter()
            .filter(|k| *k == "permission.revoked")
            .count(),
        1
    );
}

pub(crate) async fn finding_permissions(f: &Fx) {
    let w = &f.world;
    // "finds permissions by child or by person, bars first"
    let child = f.child("Hari", "Om", Some("GF-300")).await;
    f.permit(json!({"studentId": child, "effect": "allow", "personName": "Zara Z"}))
        .await;
    f.permit(json!({"studentId": child, "effect": "deny", "personName": "Yusuf Y", "note": "Order of 3 Nov"}))
        .await;
    let all = w.get("/v1/pickups/permissions?q=gf-300", &f.admin).await;
    let effects: Vec<&str> = all.body["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["effect"].as_str().unwrap())
        .collect();
    assert_eq!(effects, ["deny", "allow"]);
    assert_eq!(all.body["total"], 2);
    let bar = &all.body["permissions"][0];
    assert_eq!(bar["note"], "Order of 3 Nov");
    assert_eq!(bar["holdsNow"], true, "a bar in force holds");
    let by_person = w.get("/v1/pickups/permissions?q=yusuf", &f.admin).await;
    assert_eq!(by_person.body["permissions"].as_array().unwrap().len(), 1);
    assert_eq!(
        w.get("/v1/pickups/permissions?q=nobody", &f.admin)
            .await
            .body["total"],
        0
    );
    let one = w
        .get(
            &format!("/v1/pickups/permissions?studentId={child}&limit=1&offset=1"),
            &f.admin,
        )
        .await;
    assert_eq!(
        (
            one.body["permissions"][0]["effect"].clone(),
            one.body["total"].clone()
        ),
        (json!("allow"), json!(2))
    );
    let children = w.get("/v1/pickups/children?q=hari", &f.admin).await;
    assert_eq!(children.status, StatusCode::OK);
    assert_eq!(children.body["children"][0]["name"], "Hari Om");
    assert_eq!(children.body["children"][0]["admissionNumber"], "GF-300");
    // The children a permission can be given to come with their guardians, the primary one first.
    let guardians = f.child("Ira", "Om", None).await;
    f.guardian_of(&guardians, "Bea", "aunt").await;
    let primary = f.guardian_of(&guardians, "Zoe", "mother").await;
    sqlx::query("update guardian set is_primary = true where id = $1")
        .bind(&primary)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let listed = w.get("/v1/pickups/children?q=ira", &f.admin).await;
    let names: Vec<&str> = listed.body["children"][0]["guardians"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Zoe", "Bea"]);
    // At most 20 children come back, and the empty search finds some.
    for n in 0..22 {
        f.child(&format!("Kid{n:02}"), "Many", None).await;
    }
    let many = w.get("/v1/pickups/children", &f.admin).await;
    assert_eq!(many.body["children"].as_array().unwrap().len(), 20);
    // The permission list is paged and its sentences are the pipe's.
    let bad = w.get("/v1/pickups/permissions?show=some", &f.admin).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let bad = w
        .get("/v1/pickups/permissions?studentId=nope", &f.admin)
        .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
}
