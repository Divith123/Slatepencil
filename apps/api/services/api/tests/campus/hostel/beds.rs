//! "giving beds" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

pub(crate) async fn giving_beds(f: &Fx) {
    let w = &f.world;
    // "gives a bed, shows the resident in it, and stops offering them for another"
    let h = f.hostel(2, "BLK").await;
    let resident = f.student("Divya").await;
    let found = w.get("/v1/hostel/candidates?q=divya", &f.admin).await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.body);
    assert_eq!(found.body["candidates"][0]["id"], json!(resident));
    assert_eq!(found.body["candidates"][0]["name"], "Divya");
    let stay = f.housed(&resident, &h.beds[0]).await;
    for (key, value) in [
        ("studentId", json!(resident)),
        ("studentName", json!("Divya")),
        ("bedId", json!(h.beds[0])),
        ("bedLabel", json!("1")),
        ("roomId", json!(h.room)),
        ("roomLabel", json!("101")),
        ("buildingId", json!(h.building)),
        ("buildingName", json!("Block BLK")),
        ("startedOn", json!(f.day(0).await)),
        ("endedOn", Value::Null),
        ("admissionNumber", json!("")),
        ("className", json!("")),
    ] {
        assert_eq!(stay[key], value, "{key}");
    }
    let after = w.get("/v1/hostel/candidates?q=divya", &f.admin).await;
    assert_eq!(after.body["candidates"], json!([]));
    let read = f.buildings().await;
    assert_eq!(read[0]["occupied"], 1);
    assert_eq!(
        read[0]["rooms"][0]["beds"][0]["occupant"]["studentName"],
        "Divya"
    );
    assert_eq!(
        read[0]["rooms"][0]["beds"][0]["occupant"]["allocationId"],
        stay["id"]
    );
    assert_eq!(
        read[0]["rooms"][0]["beds"][0]["occupant"]["since"],
        json!(f.day(0).await)
    );
    // The desk is offered the number and the class to tell two of one name apart.
    sqlx::query(
        "insert into school_class (id, workspace_id, name) values ('c1', 'w-aaaaaaaa', 'Class 5')",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let twin = f.student("Divya").await;
    sqlx::query("update student set admission_number = 'A-7', class_id = 'c1' where id = $1")
        .bind(&twin)
        .execute(&f.world.owner)
        .await
        .unwrap();
    let both = w.get("/v1/hostel/candidates?q=divya", &f.admin).await;
    assert_eq!(both.body["candidates"][0]["detail"], "A-7 · Class 5");
    let by_number = w.get("/v1/hostel/candidates?q=a-7", &f.admin).await;
    assert_eq!(by_number.body["candidates"].as_array().unwrap().len(), 1);

    // "refuses a bed that is taken, and a resident who already has one"
    let second = f.student("Farid").await;
    let taken = f.check_in(&second, &h.beds[0]).await;
    assert_eq!(
        (taken.status, said(&taken)),
        (StatusCode::CONFLICT, "That bed is taken.")
    );
    let again = f.check_in(&resident, &h.beds[1]).await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "They already have a bed.")
    );
    assert_eq!(f.open_stays(&h.beds[1]).await, 0);

    // "only gives a bed to someone on the register, and not to a day that has not come"
    let former = f.student_in_status("Hari", "former").await;
    let off = f.check_in(&former, &h.beds[1]).await;
    assert_eq!(off.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&off),
        "Only someone currently on the register can be given a bed."
    );
    let future = w
        .post(
            "/v1/hostel/allocations",
            &f.admin,
            &json!({"studentId": f.student("Indu").await, "bedId": h.beds[1], "startedOn": f.day(1).await}),
        )
        .await;
    assert_eq!(
        (future.status, said(&future)),
        (
            StatusCode::BAD_REQUEST,
            "A stay cannot begin in the future."
        )
    );
    let ghost = f
        .check_in("3f2c1a9e-0000-4000-8000-000000000001", &h.beds[1])
        .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That person is not on the register.")
    );
    let no_bed = f
        .check_in(
            &f.student("Jay").await,
            "3f2c1a9e-0000-4000-8000-000000000001",
        )
        .await;
    assert_eq!(
        (no_bed.status, said(&no_bed)),
        (StatusCode::NOT_FOUND, "That bed is not in the hostel.")
    );
    let odd = w
        .post(
            "/v1/hostel/allocations",
            &f.admin,
            &json!({"studentId": f.student("Kia").await, "bedId": h.beds[1], "startedOn": "2026-02-30"}),
        )
        .await;
    assert_eq!(
        (odd.status, said(&odd)),
        (StatusCode::BAD_REQUEST, "Choose a real day.")
    );
    // A stay may begin on a day that has passed.
    let past = w
        .post(
            "/v1/hostel/allocations",
            &f.admin,
            &json!({"studentId": f.student("Lee").await, "bedId": h.beds[1], "startedOn": f.day(-5).await}),
        )
        .await;
    assert_eq!(past.status, StatusCode::CREATED, "{}", past.body);
    assert_eq!(past.body["startedOn"], json!(f.day(-5).await));
    for (body, sentence) in [
        (json!({"bedId": h.beds[0]}), "Choose {a person}."),
        (json!({"studentId": resident}), "Choose a bed."),
    ] {
        let reply = w.post("/v1/hostel/allocations", &f.admin, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
}

impl Fx {
    async fn student_in_status(&self, name: &str, status: &str) -> String {
        self.student_in(super::A, name, status).await
    }
}

pub(crate) async fn finding_stays(f: &Fx) {
    let w = &f.world;
    // "finds residents by name or admission number, and pages the list"
    let h = f.hostel(3, "BLK").await;
    for (index, name) in ["Alok", "Alka", "Bhanu"].iter().enumerate() {
        let id = f.student(name).await;
        f.housed(&id, &h.beds[index]).await;
    }
    sqlx::query("update student set admission_number = 'GF-42' where first_name = 'Bhanu'")
        .execute(&f.world.owner)
        .await
        .unwrap();
    let found = w.get("/v1/hostel/allocations?q=al", &f.admin).await;
    let mut names: Vec<&str> = found.body["stays"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["studentName"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["Alka", "Alok"]);
    assert_eq!(found.body["total"], 2);
    assert_eq!(
        w.get("/v1/hostel/allocations?q=zzz", &f.admin).await.body["total"],
        0
    );
    let by_number = w.get("/v1/hostel/allocations?q=gf-42", &f.admin).await;
    assert_eq!(by_number.body["stays"][0]["studentName"], "Bhanu");
    let page = w
        .get(
            &format!(
                "/v1/hostel/allocations?limit=1&offset=1&buildingId={}",
                h.building
            ),
            &f.admin,
        )
        .await;
    assert_eq!(page.body["stays"].as_array().unwrap().len(), 1);
    assert_eq!(page.body["total"], 3);
    // By building, floor, room and bed.
    assert_eq!(page.body["stays"][0]["bedLabel"], "2");
    // Another building's residents are not in this one's list.
    let other = f.hostel(1, "OTHER").await;
    let elsewhere = w
        .get(
            &format!("/v1/hostel/allocations?buildingId={}", other.building),
            &f.admin,
        )
        .await;
    assert_eq!(elsewhere.body["total"], 0);
    let one = f.student("Chandra").await;
    let student_stays = w
        .get(
            &format!("/v1/hostel/allocations?studentId={one}&show=all"),
            &f.admin,
        )
        .await;
    assert_eq!(student_stays.body["total"], 0);
    for query in ["show=some", "limit=0", "buildingId=nope", "studentId=nope"] {
        let reply = w
            .get(&format!("/v1/hostel/allocations?{query}"), &f.admin)
            .await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{query}");
    }
}

pub(crate) async fn moving_a_resident(f: &Fx) {
    let w = &f.world;
    // "moves a resident: the old bed is free, the new one is taken, and the history stays"
    let h = f.hostel(3, "BLK").await;
    let resident = f.student("Jaya").await;
    let first = f.housed(&resident, &h.beds[0]).await;
    let move_path = |stay: &Value| {
        format!(
            "/v1/hostel/allocations/{}/move",
            stay["id"].as_str().unwrap()
        )
    };
    let moved = w
        .post(&move_path(&first), &f.admin, &json!({"bedId": h.beds[1]}))
        .await;
    assert_eq!(moved.status, StatusCode::OK, "{}", moved.body);
    assert_eq!(moved.body["bedId"], json!(h.beds[1]));
    assert_eq!(moved.body["endedOn"], Value::Null);
    assert_eq!(moved.body["studentId"], json!(resident));
    assert_ne!(moved.body["id"], first["id"], "a move begins a new stay");
    assert_eq!(f.open_stays(&h.beds[0]).await, 0);
    let all = w
        .get(
            &format!("/v1/hostel/allocations?show=all&studentId={resident}"),
            &f.admin,
        )
        .await;
    assert_eq!(all.body["stays"].as_array().unwrap().len(), 2);
    let open = all.body["stays"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["endedOn"].is_null())
        .count();
    assert_eq!(open, 1);
    let old = all.body["stays"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == first["id"])
        .unwrap();
    assert_eq!(old["endedOn"], json!(f.day(0).await));
    // The old stay has ended: it cannot move again.
    let stale = w
        .post(&move_path(&first), &f.admin, &json!({"bedId": h.beds[2]}))
        .await;
    assert_eq!(
        (stale.status, said(&stale)),
        (StatusCode::CONFLICT, "That stay has already ended.")
    );
    let ghost = w
        .post(
            "/v1/hostel/allocations/3f2c1a9e-0000-4000-8000-000000000001/move",
            &f.admin,
            &json!({"bedId": h.beds[2]}),
        )
        .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That stay is not in the hostel.")
    );
    let no_bed = w
        .post(
            &move_path(&moved.body),
            &f.admin,
            &json!({"bedId": "3f2c1a9e-0000-4000-8000-000000000001"}),
        )
        .await;
    assert_eq!(
        (no_bed.status, said(&no_bed)),
        (StatusCode::NOT_FOUND, "That bed is not in the hostel.")
    );
    let bad = w
        .post(&move_path(&moved.body), &f.admin, &json!({"bedId": "nope"}))
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (
            StatusCode::BAD_REQUEST,
            "Choose the bed they are moving to."
        )
    );

    // "leaves a resident where they were when the move cannot be made"
    let kiran = f.student("Kiran").await;
    let sitting = f.student("Lata").await;
    let h2 = f.hostel(2, "TWO").await;
    let stay = f.housed(&kiran, &h2.beds[0]).await;
    f.housed(&sitting, &h2.beds[1]).await;
    let taken = w
        .post(&move_path(&stay), &f.admin, &json!({"bedId": h2.beds[1]}))
        .await;
    assert_eq!(
        (taken.status, said(&taken)),
        (StatusCode::CONFLICT, "That bed is taken.")
    );
    let same = w
        .post(&move_path(&stay), &f.admin, &json!({"bedId": h2.beds[0]}))
        .await;
    assert_eq!(
        (same.status, said(&same)),
        (StatusCode::CONFLICT, "They are already in that bed.")
    );
    assert_eq!(f.open_stays(&h2.beds[0]).await, 1);
    let still: String = sqlx::query_scalar(
        "select student_id from hostel_allocation where bed_id = $1 and ended_on is null",
    )
    .bind(&h2.beds[0])
    .fetch_one(&f.world.owner)
    .await
    .unwrap();
    assert_eq!(still, kiran);
    assert_eq!(f.open_stays(&h2.beds[1]).await, 1);
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_allocation where student_id = '{kiran}'"
            ))
            .await,
        1,
        "the failed moves wrote no stay"
    );
    // A bed that is switched off cannot be moved into.
    w.patch(
        &format!("/v1/hostel/beds/{}", h.beds[2]),
        &f.admin,
        &json!({"active": false}),
    )
    .await;
    let off = w
        .post(
            &move_path(&moved.body),
            &f.admin,
            &json!({"bedId": h.beds[2]}),
        )
        .await;
    assert_eq!(
        (off.status, said(&off)),
        (StatusCode::CONFLICT, "That bed is switched off.")
    );
    assert_eq!(
        f.open_stays(&h.beds[1]).await,
        1,
        "and the resident stays where they were"
    );
}

pub(crate) async fn ending_a_stay(f: &Fx) {
    let w = &f.world;
    // "ends a stay, frees the bed for the next resident, and calls off leaves still to come"
    let h = f.hostel(1, "BLK").await;
    let resident = f.student("Omar").await;
    let stay = f.housed(&resident, &h.beds[0]).await;
    let path = format!(
        "/v1/hostel/allocations/{}/end",
        stay["id"].as_str().unwrap()
    );
    let leave = f.ask_leave(&resident, 3, 5).await;
    assert_eq!(leave.status, StatusCode::CREATED, "{}", leave.body);
    let passed = f.ask_leave(&resident, 0, 1).await;
    assert_eq!(passed.status, StatusCode::CREATED);
    let ended = w.post(&path, &f.admin, &json!({})).await;
    assert_eq!(ended.status, StatusCode::OK, "{}", ended.body);
    assert_eq!(ended.body["endedOn"], json!(f.day(0).await));
    let again = w.post(&path, &f.admin, &json!({})).await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::CONFLICT, "That stay has already ended.")
    );
    let state: (String, Option<String>) =
        sqlx::query_as("select status, cancelled_by from hostel_leave where id = $1")
            .bind(leave.body["id"].as_str().unwrap())
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
    assert_eq!(state.0, "cancelled");
    assert!(state.1.is_some(), "who called it off is kept");
    let kept: String = sqlx::query_scalar("select status from hostel_leave where id = $1")
        .bind(passed.body["id"].as_str().unwrap())
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        kept, "cancelled",
        "a leave that was still to come when the stay ended"
    );
    let next = f.check_in(&f.student("Pia").await, &h.beds[0]).await;
    assert_eq!(next.status, StatusCode::CREATED, "{}", next.body);
    assert_eq!(next.body["bedId"], json!(h.beds[0]));

    // "will not end a stay before it began or on a day that has not come"
    let h = f.hostel(1, "TWO").await;
    let stay = f.housed(&f.student("Qadir").await, &h.beds[0]).await;
    let path = format!(
        "/v1/hostel/allocations/{}/end",
        stay["id"].as_str().unwrap()
    );
    for (day, sentence) in [
        (f.day(1).await, "A stay cannot end in the future."),
        (f.day(-1).await, "A stay cannot end before it began."),
        ("2026-02-30".to_owned(), "Choose a real day."),
    ] {
        let reply = w.post(&path, &f.admin, &json!({"endedOn": day})).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{day}"
        );
    }
    let bad = w
        .post(&path, &f.admin, &json!({"endedOn": "2026-1-06"}))
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (StatusCode::BAD_REQUEST, "Use a date written as YYYY-MM-DD.")
    );
    let ghost = w
        .post(
            "/v1/hostel/allocations/3f2c1a9e-0000-4000-8000-000000000001/end",
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That stay is not in the hostel.")
    );
    // The stay is as it was after every refusal; today ends it.
    assert_eq!(f.open_stays(&h.beds[0]).await, 1);
    let done = w
        .post(&path, &f.admin, &json!({"endedOn": f.day(0).await}))
        .await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    // Every leave still to come when the stay ends is called off with it.
    let h = f.hostel(1, "THREE").await;
    let resident = f.student("Ravi").await;
    let stay = f.housed(&resident, &h.beds[0]).await;
    let early = f.ask_leave(&resident, 1, 2).await;
    let reply = w
        .post(
            &format!(
                "/v1/hostel/allocations/{}/end",
                stay["id"].as_str().unwrap()
            ),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK);
    let status: String = sqlx::query_scalar("select status from hostel_leave where id = $1")
        .bind(early.body["id"].as_str().unwrap())
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(status, "cancelled");
}
