//! Who may do what, the legacy spec's "over real HTTP" group, and another institution.

use http::StatusCode;
use serde_json::json;

use super::{B, Fx, said};

const ID: &str = "3f2c1a9e-0000-4000-8000-000000000001";

pub(crate) async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    // Reading the hostel is the warden's office's: the admin may; the front desk, the gate officer, a
    // teacher and a parent may not.
    for path in [
        "/v1/hostel/buildings",
        "/v1/hostel/allocations",
        "/v1/hostel/candidates",
        "/v1/hostel/roll-call",
        "/v1/hostel/leaves",
    ] {
        for (cookie, status) in [
            (&f.admin, StatusCode::OK),
            (&f.desk, StatusCode::FORBIDDEN),
            (&f.gate, StatusCode::FORBIDDEN),
            (&f.teacher, StatusCode::FORBIDDEN),
            (&f.guardian, StatusCode::FORBIDDEN),
        ] {
            assert_eq!(w.get(path, cookie).await.status, status, "{path}");
        }
        assert_eq!(
            w.get(path, "garbage").await.status,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    // Writing: nobody but the admin, however valid the request.
    let h = f.hostel(1, "BLK").await;
    let resident = f.student("Asha").await;
    let stay = f.housed(&resident, &h.beds[0]).await;
    let stay_id = stay["id"].as_str().unwrap();
    let leave = f.ask_leave(&resident, 1, 2).await;
    let leave_id = leave.body["id"].as_str().unwrap();
    let writes = [
        (
            "POST",
            "/v1/hostel/buildings".to_owned(),
            json!({"name": "N", "code": "N"}),
        ),
        (
            "PATCH",
            format!("/v1/hostel/buildings/{}", h.building),
            json!({"name": "N"}),
        ),
        (
            "POST",
            "/v1/hostel/buildings/delete".to_owned(),
            json!({"id": h.building}),
        ),
        (
            "POST",
            "/v1/hostel/rooms".to_owned(),
            json!({"buildingId": h.building, "label": "2"}),
        ),
        (
            "PATCH",
            format!("/v1/hostel/rooms/{}", h.room),
            json!({"label": "9"}),
        ),
        (
            "POST",
            "/v1/hostel/rooms/delete".to_owned(),
            json!({"id": h.room}),
        ),
        (
            "POST",
            "/v1/hostel/beds".to_owned(),
            json!({"roomId": h.room, "label": "9"}),
        ),
        (
            "PATCH",
            format!("/v1/hostel/beds/{}", h.beds[0]),
            json!({"label": "9"}),
        ),
        (
            "POST",
            "/v1/hostel/beds/delete".to_owned(),
            json!({"id": h.beds[0]}),
        ),
        (
            "POST",
            "/v1/hostel/allocations".to_owned(),
            json!({"studentId": resident, "bedId": h.beds[0]}),
        ),
        (
            "POST",
            format!("/v1/hostel/allocations/{stay_id}/move"),
            json!({"bedId": h.beds[0]}),
        ),
        (
            "POST",
            format!("/v1/hostel/allocations/{stay_id}/end"),
            json!({}),
        ),
        (
            "POST",
            "/v1/hostel/roll-call".to_owned(),
            json!({"studentId": resident, "status": "present"}),
        ),
        (
            "POST",
            "/v1/hostel/leaves".to_owned(),
            json!({"studentId": resident, "leavesOn": "2026-11-06", "returnsOn": "2026-11-07"}),
        ),
        (
            "POST",
            format!("/v1/hostel/leaves/{leave_id}/decision"),
            json!({"decision": "approve"}),
        ),
        (
            "POST",
            format!("/v1/hostel/leaves/{leave_id}/cancel"),
            json!({}),
        ),
    ];
    for (method, path, body) in &writes {
        for cookie in [&f.desk, &f.gate, &f.teacher, &f.guardian] {
            let reply = if *method == "PATCH" {
                w.patch(path, cookie, body).await
            } else {
                w.call(method, path, Some(cookie), &[], Some(body)).await
            };
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
        }
        let reply = w.call(method, path, Some("garbage"), &[], Some(body)).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{method} {path}");
    }
    // Nothing was changed by the refusals.
    assert_eq!(f.open_stays(&h.beds[0]).await, 1);
    assert_eq!(f.buildings().await[0]["name"], "Block BLK");
    let leaves = w.get("/v1/hostel/leaves", &f.admin).await;
    assert_eq!(leaves.body["leaves"][0]["status"], "requested");
}

/// "runs a night from building to leave through the real routes", "explains what is wrong with a
/// request in plain words" and "answers an id that belongs to nobody as not found".
pub(crate) async fn a_night_through_the_routes(f: &Fx) {
    let w = &f.world;
    let built = w
        .post(
            "/v1/hostel/buildings",
            &f.admin,
            &json!({"name": "Lake House", "code": "lh"}),
        )
        .await;
    assert_eq!(built.status, StatusCode::CREATED);
    assert_eq!(built.body["code"], "LH");
    let building = built.body["id"].as_str().unwrap();
    let roomed = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": building, "label": "G1", "beds": 2}),
        )
        .await;
    assert_eq!(roomed.status, StatusCode::CREATED);
    let bed = roomed.body["rooms"][0]["beds"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let resident = f.student("Esther").await;
    let candidates = w.get("/v1/hostel/candidates?q=esther", &f.admin).await;
    assert_eq!(candidates.body["candidates"][0]["id"], json!(resident));
    let given = f.check_in(&resident, &bed).await;
    assert_eq!(given.status, StatusCode::CREATED);
    let felix = f.student("Felix").await;
    let taken = f.check_in(&felix, &bed).await;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(said(&taken), "That bed is taken.");
    assert_eq!(taken.body["code"], "bed-taken");
    let marked = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": resident, "status": "present"}),
        )
        .await;
    assert_eq!(marked.status, StatusCode::OK);
    let tonight = w.get("/v1/hostel/roll-call", &f.admin).await;
    assert_eq!(tonight.body["counts"]["present"], 1);
    let asked = f.ask_leave(&resident, 1, 3).await;
    assert_eq!(asked.status, StatusCode::CREATED);
    let decided = w
        .post(
            &format!(
                "/v1/hostel/leaves/{}/decision",
                asked.body["id"].as_str().unwrap()
            ),
            &f.admin,
            &json!({"decision": "approve"}),
        )
        .await;
    assert_eq!(decided.status, StatusCode::OK);
    assert_eq!(decided.body["status"], "approved");

    // Errors in plain words.
    let no_name = w
        .post("/v1/hostel/buildings", &f.admin, &json!({"code": "X"}))
        .await;
    assert_eq!(no_name.status, StatusCode::BAD_REQUEST);
    assert!(
        no_name
            .body
            .to_string()
            .contains("Give the building a name.")
    );
    let bad_mark = w
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": ID, "status": "maybe"}),
        )
        .await;
    assert!(
        bad_mark
            .body
            .to_string()
            .contains("Mark them present or absent.")
    );
    let too_many = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": ID, "label": "Z", "beds": 999}),
        )
        .await;
    assert_eq!(too_many.status, StatusCode::BAD_REQUEST);
    // An id that belongs to nobody is not found.
    let ghost = w
        .patch(
            &format!("/v1/hostel/buildings/{ID}"),
            &f.admin,
            &json!({"name": "Ghost"}),
        )
        .await;
    assert_eq!(ghost.status, StatusCode::NOT_FOUND);
    for path in ["buildings", "rooms", "beds"] {
        let not_an_id = w
            .patch(
                &format!("/v1/hostel/{path}/not-an-id"),
                &f.admin,
                &json!({"name": "Ghost"}),
            )
            .await;
        assert_eq!(
            (not_an_id.status, said(&not_an_id)),
            (StatusCode::NOT_FOUND, "That record was not found."),
            "{path}"
        );
    }
    for path in [
        "allocations/not-an-id/move",
        "allocations/not-an-id/end",
        "leaves/not-an-id/decision",
        "leaves/not-an-id/cancel",
    ] {
        let reply = w
            .post(
                &format!("/v1/hostel/{path}"),
                &f.admin,
                &json!({"bedId": ID, "decision": "approve"}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
    }
}

/// "keeps one institution's beds and residents out of another's", "does not reach another
/// institution's leave", with row-level security and without.
pub(crate) async fn another_institution(f: &Fx) {
    let h = f.hostel(2, "BLK").await;
    let mine = f.student("Rani").await;
    let stay = f.housed(&mine, &h.beds[0]).await;
    let leave = f.ask_leave(&mine, 1, 3).await;
    let leave_id = leave.body["id"].as_str().unwrap().to_owned();
    let stay_id = stay["id"].as_str().unwrap().to_owned();
    f.world
        .post(
            "/v1/hostel/roll-call",
            &f.admin,
            &json!({"studentId": mine, "status": "present"}),
        )
        .await;
    // B has a hostel of its own and a resident.
    let own = f
        .world
        .post(
            "/v1/hostel/buildings",
            &f.owner_b,
            &json!({"name": "Theirs", "code": "TH"}),
        )
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let own_room = f
        .world
        .post(
            "/v1/hostel/rooms",
            &f.owner_b,
            &json!({"buildingId": own, "label": "1", "beds": 1}),
        )
        .await;
    let own_bed = own_room.body["rooms"][0]["beds"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let theirs = f.student_in(B, "Theirs", "active").await;
    let alone = f.world.without_rls();
    for world in [&f.world, &alone] {
        let b = &f.owner_b;
        // Lists show nothing of A's.
        let seen = world.get("/v1/hostel/buildings", b).await;
        assert_eq!(seen.body["buildings"].as_array().unwrap().len(), 1);
        assert_eq!(seen.body["buildings"][0]["name"], "Theirs");
        assert_eq!(
            world.get("/v1/hostel/allocations", b).await.body["total"],
            0
        );
        assert_eq!(world.get("/v1/hostel/leaves", b).await.body["total"], 0);
        assert_eq!(
            world.get("/v1/hostel/roll-call", b).await.body["rows"],
            json!([])
        );
        assert_eq!(
            world.get("/v1/hostel/candidates", b).await.body["candidates"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            world.get("/v1/hostel/candidates?q=rani", b).await.body["candidates"],
            json!([])
        );
        // A's records cannot be reached by id.
        let by_id = [
            (
                "PATCH",
                format!("/v1/hostel/buildings/{}", h.building),
                json!({"name": "x"}),
            ),
            (
                "PATCH",
                format!("/v1/hostel/rooms/{}", h.room),
                json!({"label": "x"}),
            ),
            (
                "PATCH",
                format!("/v1/hostel/beds/{}", h.beds[0]),
                json!({"label": "x"}),
            ),
            (
                "POST",
                "/v1/hostel/buildings/delete".to_owned(),
                json!({"id": h.building}),
            ),
            (
                "POST",
                "/v1/hostel/rooms/delete".to_owned(),
                json!({"id": h.room}),
            ),
            (
                "POST",
                "/v1/hostel/beds/delete".to_owned(),
                json!({"id": h.beds[0]}),
            ),
            (
                "POST",
                format!("/v1/hostel/allocations/{stay_id}/move"),
                json!({"bedId": own_bed}),
            ),
            (
                "POST",
                format!("/v1/hostel/allocations/{stay_id}/end"),
                json!({}),
            ),
            (
                "POST",
                format!("/v1/hostel/leaves/{leave_id}/decision"),
                json!({"decision": "approve"}),
            ),
            (
                "POST",
                format!("/v1/hostel/leaves/{leave_id}/cancel"),
                json!({}),
            ),
            (
                "POST",
                "/v1/hostel/rooms".to_owned(),
                json!({"buildingId": h.building, "label": "9"}),
            ),
            (
                "POST",
                "/v1/hostel/beds".to_owned(),
                json!({"roomId": h.room, "label": "9"}),
            ),
            (
                "POST",
                "/v1/hostel/allocations".to_owned(),
                json!({"studentId": theirs, "bedId": h.beds[1]}),
            ),
            (
                "POST",
                "/v1/hostel/allocations".to_owned(),
                json!({"studentId": mine, "bedId": own_bed}),
            ),
            (
                "POST",
                "/v1/hostel/roll-call".to_owned(),
                json!({"studentId": mine, "status": "absent"}),
            ),
            (
                "POST",
                "/v1/hostel/leaves".to_owned(),
                json!({"studentId": mine, "leavesOn": f.day(10).await, "returnsOn": f.day(11).await}),
            ),
        ];
        for (method, path, body) in &by_id {
            let reply = if *method == "PATCH" {
                world.patch(path, b, body).await
            } else {
                world.call(method, path, Some(b), &[], Some(body)).await
            };
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{method} {path} {body}: {}",
                reply.body
            );
        }
        // B's own resident can be given B's bed; not by way of A's.
        let given = world
            .post(
                "/v1/hostel/allocations",
                b,
                &json!({"studentId": theirs, "bedId": own_bed}),
            )
            .await;
        assert_eq!(given.status, StatusCode::CREATED, "{}", given.body);
        let ended = world
            .post(
                &format!(
                    "/v1/hostel/allocations/{}/end",
                    given.body["id"].as_str().unwrap()
                ),
                b,
                &json!({}),
            )
            .await;
        assert_eq!(ended.status, StatusCode::OK);
    }
    // Nothing of A's changed.
    assert_eq!(f.open_stays(&h.beds[0]).await, 1);
    let read = f.buildings().await;
    assert_eq!(read[0]["name"], "Block BLK");
    assert_eq!(
        read[0]["rooms"][0]["beds"][0]["occupant"]["studentName"],
        "Rani"
    );
    let leaves = f.world.get("/v1/hostel/leaves", &f.admin).await;
    assert_eq!(leaves.body["leaves"][0]["status"], "requested");
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_roll_call where student_id = '{mine}' and status = 'present'"
            ))
            .await,
        1,
        "the mark B tried to change stands"
    );
}
