//! "the rooms and beds" of the legacy spec.

use http::StatusCode;
use serde_json::{Value, json};

use super::{Fx, said};

fn labels(building: &Value) -> Vec<String> {
    building["rooms"][0]["beds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["label"].as_str().unwrap().to_owned())
        .collect()
}

pub(crate) async fn the_rooms_and_beds(f: &Fx) {
    let w = &f.world;
    // "builds a block with a room and its beds, and counts what can be given out"
    let built = w
        .post(
            "/v1/hostel/buildings",
            &f.admin,
            &json!({"name": "  Lake  House ", "code": " lh ", "wardenName": " Mr Rao ", "wardenPhone": "98450 11122"}),
        )
        .await;
    assert_eq!(built.status, StatusCode::CREATED, "{}", built.body);
    assert_eq!(
        built.body,
        json!({"id": built.body["id"], "name": "Lake  House", "code": "LH", "wardenName": "Mr Rao",
               "wardenPhone": "98450 11122", "active": true, "rooms": [], "capacity": 0, "occupied": 0})
    );
    let building = built.body["id"].as_str().unwrap().to_owned();
    let roomed = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": building, "label": "101", "beds": 4, "floor": 1}),
        )
        .await;
    assert_eq!(roomed.status, StatusCode::CREATED, "{}", roomed.body);
    assert_eq!(roomed.body["rooms"].as_array().unwrap().len(), 1);
    assert_eq!(labels(&roomed.body), ["1", "2", "3", "4"]);
    assert_eq!(roomed.body["capacity"], 4);
    assert_eq!(roomed.body["occupied"], 0);
    assert_eq!(roomed.body["code"], "LH");
    assert_eq!(roomed.body["rooms"][0]["floor"], 1);
    assert_eq!(roomed.body["rooms"][0]["beds"][0]["occupant"], Value::Null);
    // Rooms by floor, then label as people read numbers; beds in the same order.
    let room = roomed.body["rooms"][0]["id"].as_str().unwrap().to_owned();
    for label in ["10", "9", "2"] {
        w.post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": building, "label": label, "floor": 1}),
        )
        .await;
    }
    w.post(
        "/v1/hostel/rooms",
        &f.admin,
        &json!({"buildingId": building, "label": "G1", "floor": 0}),
    )
    .await;
    for label in ["10", "9"] {
        w.post(
            "/v1/hostel/beds",
            &f.admin,
            &json!({"roomId": room, "label": label}),
        )
        .await;
    }
    let read = f.buildings().await;
    let rooms: Vec<&str> = read[0]["rooms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["label"].as_str().unwrap())
        .collect();
    assert_eq!(rooms, ["G1", "2", "9", "10", "101"]);
    let beds: Vec<&str> = read[0]["rooms"][4]["beds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["label"].as_str().unwrap())
        .collect();
    assert_eq!(beds, ["1", "2", "3", "4", "9", "10"]);

    // "keeps a building's code its own, whatever the case, but not across institutions"
    let north = w
        .post(
            "/v1/hostel/buildings",
            &f.admin,
            &json!({"name": "North", "code": "n1"}),
        )
        .await;
    assert_eq!(north.status, StatusCode::CREATED);
    let clash = w
        .post(
            "/v1/hostel/buildings",
            &f.admin,
            &json!({"name": "Other", "code": "N1"}),
        )
        .await;
    assert_eq!(clash.status, StatusCode::CONFLICT);
    assert_eq!(said(&clash), "Another building already uses the code N1.");
    let abroad = w
        .post(
            "/v1/hostel/buildings",
            &f.owner_b,
            &json!({"name": "North", "code": "N1"}),
        )
        .await;
    assert_eq!(abroad.status, StatusCode::CREATED, "{}", abroad.body);
    assert_eq!(abroad.body["code"], "N1");
    // Changing a code onto another's is the same conflict, said with what was typed.
    let moved = w
        .patch(
            &format!(
                "/v1/hostel/buildings/{}",
                north.body["id"].as_str().unwrap()
            ),
            &f.admin,
            &json!({"code": "lh"}),
        )
        .await;
    assert_eq!(moved.status, StatusCode::CONFLICT);
    assert_eq!(said(&moved), "Another building already uses the code lh.");

    // "does not give two rooms in a building the same name, or two beds in a room"
    let twice = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": building, "label": "101"}),
        )
        .await;
    assert_eq!(
        (twice.status, said(&twice)),
        (
            StatusCode::CONFLICT,
            "This building already has a room 101."
        )
    );
    let bed = w
        .post(
            "/v1/hostel/beds",
            &f.admin,
            &json!({"roomId": room, "label": "2"}),
        )
        .await;
    assert_eq!(
        (bed.status, said(&bed)),
        (StatusCode::CONFLICT, "This room already has a bed 2.")
    );
    let same = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": building, "label": "g1"}),
        )
        .await;
    assert_eq!(same.status, StatusCode::CONFLICT, "whatever the case");
    let grown = w
        .post(
            "/v1/hostel/beds",
            &f.admin,
            &json!({"roomId": room, "label": "x"}),
        )
        .await;
    assert_eq!(grown.status, StatusCode::CREATED);
    assert_eq!(grown.body["capacity"], 7);
    // Nothing of the rooms and beds that were refused was kept.
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_room where building_id = '{building}'"
            ))
            .await,
        5
    );
    // A change touches what it sends, and a room does not move buildings.
    let changed = w
        .patch(
            &format!("/v1/hostel/buildings/{building}"),
            &f.admin,
            &json!({"wardenName": "Mrs Rao"}),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    assert_eq!(changed.body["wardenName"], "Mrs Rao");
    assert_eq!(changed.body["wardenPhone"], "98450 11122");
    assert_eq!(changed.body["name"], "Lake  House");
    let relabelled = w
        .patch(
            &format!("/v1/hostel/rooms/{room}"),
            &f.admin,
            &json!({"label": "201", "floor": 2}),
        )
        .await;
    assert_eq!(relabelled.status, StatusCode::OK, "{}", relabelled.body);
    let r = relabelled.body["rooms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == json!(room))
        .unwrap();
    assert_eq!(
        (r["label"].clone(), r["floor"].clone()),
        (json!("201"), json!(2))
    );
    let to_taken = w
        .patch(
            &format!("/v1/hostel/rooms/{room}"),
            &f.admin,
            &json!({"label": "G1"}),
        )
        .await;
    assert_eq!(to_taken.status, StatusCode::CONFLICT, "{}", to_taken.body);
    assert_eq!(said(&to_taken), "This building already has a room G1.");
    let bed_id = relabelled.body["rooms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == json!(room))
        .unwrap()["beds"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let renamed = w
        .patch(
            &format!("/v1/hostel/beds/{bed_id}"),
            &f.admin,
            &json!({"label": "A"}),
        )
        .await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.body);
    let clash = w
        .patch(
            &format!("/v1/hostel/beds/{bed_id}"),
            &f.admin,
            &json!({"label": "2"}),
        )
        .await;
    assert_eq!(
        (clash.status, said(&clash)),
        (StatusCode::CONFLICT, "This room already has a bed 2.")
    );
    // A required value cleared is the database's refusal, said in the API's words, not a 500.
    let cleared = w
        .patch(
            &format!("/v1/hostel/beds/{bed_id}"),
            &f.admin,
            &json!({"label": null}),
        )
        .await;
    assert_eq!(cleared.status, StatusCode::BAD_REQUEST, "{}", cleared.body);
    assert_eq!(said(&cleared), "A required value is missing.");

    // The sentences of the pipe.
    for (path, body, sentence) in [
        (
            "/v1/hostel/buildings",
            json!({"code": "X"}),
            "Give the building a name.",
        ),
        (
            "/v1/hostel/buildings",
            json!({"name": "X"}),
            "Give the building a short code.",
        ),
        (
            "/v1/hostel/buildings",
            json!({"name": "X", "code": "x".repeat(13)}),
            "Keep the code under 12 characters.",
        ),
        (
            "/v1/hostel/rooms",
            json!({"buildingId": "nope", "label": "1"}),
            "Choose a building.",
        ),
        (
            "/v1/hostel/rooms",
            json!({"buildingId": building}),
            "Give the room a number or name.",
        ),
        (
            "/v1/hostel/rooms",
            json!({"buildingId": building, "label": "x".repeat(21)}),
            "Keep the room under 20 characters.",
        ),
        (
            "/v1/hostel/rooms",
            json!({"buildingId": building, "label": "Z", "beds": 21}),
            "A room can be made with at most 20 beds at once.",
        ),
        (
            "/v1/hostel/rooms",
            json!({"buildingId": building, "label": "Z", "beds": 2.5}),
            "Beds must be a whole number.",
        ),
        (
            "/v1/hostel/rooms",
            json!({"buildingId": building, "label": "Z", "floor": 2.5}),
            "The floor must be a whole number.",
        ),
        ("/v1/hostel/beds", json!({"label": "1"}), "Choose a room."),
        (
            "/v1/hostel/beds",
            json!({"roomId": room}),
            "Give the bed a number or name.",
        ),
    ] {
        let reply = w.post(path, &f.admin, &body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{path} {body}");
        assert_eq!(said(&reply), sentence, "{path} {body}");
    }
    let floors = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": building, "label": "Z", "floor": 100}),
        )
        .await;
    assert_eq!(floors.status, StatusCode::BAD_REQUEST);
    let none = w
        .post(
            "/v1/hostel/rooms",
            &f.admin,
            &json!({"buildingId": "3f2c1a9e-0000-4000-8000-000000000001", "label": "Z"}),
        )
        .await;
    assert_eq!(
        (none.status, said(&none)),
        (StatusCode::NOT_FOUND, "That building is not in the hostel.")
    );
    let nobed = w
        .post(
            "/v1/hostel/beds",
            &f.admin,
            &json!({"roomId": "3f2c1a9e-0000-4000-8000-000000000001", "label": "Z"}),
        )
        .await;
    assert_eq!(
        (nobed.status, said(&nobed)),
        (StatusCode::NOT_FOUND, "That room is not in the hostel.")
    );
}

pub(crate) async fn switching_off_and_deleting(f: &Fx) {
    let w = &f.world;
    // "will not switch off a bed, a room or a building while someone sleeps in it"
    let h = f.hostel(2, "BLK").await;
    let resident = f.student("Asha").await;
    let stay = f.housed(&resident, &h.beds[0]).await;
    for (path, sentence) in [
        (
            format!("/v1/hostel/beds/{}", h.beds[0]),
            "Move or check out the resident of this bed before switching it off.",
        ),
        (
            format!("/v1/hostel/rooms/{}", h.room),
            "Move or check out the residents of this room before switching it off.",
        ),
        (
            format!("/v1/hostel/buildings/{}", h.building),
            "Move or check out the residents of this building before switching it off.",
        ),
    ] {
        let reply = w.patch(&path, &f.admin, &json!({"active": false})).await;
        assert_eq!(reply.status, StatusCode::CONFLICT, "{path}");
        assert_eq!(said(&reply), sentence, "{path}");
    }
    // The empty bed of the same room can be switched off, and the capacity says so.
    let spare = w
        .patch(
            &format!("/v1/hostel/beds/{}", h.beds[1]),
            &f.admin,
            &json!({"active": false}),
        )
        .await;
    assert_eq!(spare.status, StatusCode::OK, "{}", spare.body);
    assert_eq!(spare.body["capacity"], 1);
    w.patch(
        &format!("/v1/hostel/beds/{}", h.beds[1]),
        &f.admin,
        &json!({"active": true}),
    )
    .await;
    let ended = w
        .post(
            &format!(
                "/v1/hostel/allocations/{}/end",
                stay["id"].as_str().unwrap()
            ),
            &f.admin,
            &json!({}),
        )
        .await;
    assert_eq!(ended.status, StatusCode::OK, "{}", ended.body);
    let off = w
        .patch(
            &format!("/v1/hostel/beds/{}", h.beds[0]),
            &f.admin,
            &json!({"active": false}),
        )
        .await;
    assert_eq!(off.status, StatusCode::OK, "{}", off.body);
    let bed = off.body["rooms"][0]["beds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == json!(h.beds[0]))
        .unwrap();
    assert_eq!(bed["active"], false);
    assert_eq!(off.body["capacity"], 1);
    let blocked = f.check_in(&f.student("Ben").await, &h.beds[0]).await;
    assert_eq!(
        (blocked.status, said(&blocked)),
        (StatusCode::CONFLICT, "That bed is switched off.")
    );
    // A room or a building switched off takes its beds out of the capacity and out of reach.
    let room_off = w
        .patch(
            &format!("/v1/hostel/rooms/{}", h.room),
            &f.admin,
            &json!({"active": false}),
        )
        .await;
    assert_eq!(room_off.body["capacity"], 0);
    let blocked = f.check_in(&f.student("Cara").await, &h.beds[1]).await;
    assert_eq!(
        (blocked.status, said(&blocked)),
        (StatusCode::CONFLICT, "That bed is switched off.")
    );
    w.patch(
        &format!("/v1/hostel/rooms/{}", h.room),
        &f.admin,
        &json!({"active": true}),
    )
    .await;
    let building_off = w
        .patch(
            &format!("/v1/hostel/buildings/{}", h.building),
            &f.admin,
            &json!({"active": false}),
        )
        .await;
    assert_eq!(
        (
            building_off.body["capacity"].clone(),
            building_off.body["active"].clone()
        ),
        (json!(0), json!(false))
    );
    let blocked = f.check_in(&f.student("Dev").await, &h.beds[1]).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    w.patch(
        &format!("/v1/hostel/buildings/{}", h.building),
        &f.admin,
        &json!({"active": true}),
    )
    .await;

    // "never deletes a bed, room or building that has housed anyone, but removes empty ones"
    for (path, sentence) in [
        (
            "/v1/hostel/beds/delete",
            (
                "This bed has housed residents, so it can only be switched off.",
                &h.beds[0],
            ),
        ),
        (
            "/v1/hostel/rooms/delete",
            (
                "This room has housed residents, so it can only be switched off.",
                &h.room,
            ),
        ),
        (
            "/v1/hostel/buildings/delete",
            (
                "This building has housed residents, so it can only be switched off.",
                &h.building,
            ),
        ),
    ] {
        let reply = w.post(path, &f.admin, &json!({"id": sentence.1})).await;
        assert_eq!(reply.status, StatusCode::CONFLICT, "{path}");
        assert_eq!(said(&reply), sentence.0, "{path}");
    }
    let gone = w
        .post(
            "/v1/hostel/beds/delete",
            &f.admin,
            &json!({"id": h.beds[1]}),
        )
        .await;
    assert_eq!(
        (gone.status, gone.body),
        (StatusCode::OK, json!({"deleted": true}))
    );
    let spare = f.hostel(0, "SPARE").await;
    let gone = w
        .post(
            "/v1/hostel/buildings/delete",
            &f.admin,
            &json!({"id": spare.building}),
        )
        .await;
    assert_eq!(
        (gone.status, gone.body),
        (StatusCode::OK, json!({"deleted": true}))
    );
    let empty = f.hostel(3, "EMPTY").await;
    let gone = w
        .post(
            "/v1/hostel/rooms/delete",
            &f.admin,
            &json!({"id": empty.room}),
        )
        .await;
    assert_eq!(gone.status, StatusCode::OK, "{}", gone.body);
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from hostel_bed where room_id = '{}'",
                empty.room
            ))
            .await,
        0,
        "the beds of a room go with it"
    );
    for (path, sentence) in [
        ("/v1/hostel/beds/delete", "That bed is not in the hostel."),
        ("/v1/hostel/rooms/delete", "That room is not in the hostel."),
        (
            "/v1/hostel/buildings/delete",
            "That building is not in the hostel.",
        ),
    ] {
        let reply = w
            .post(
                path,
                &f.admin,
                &json!({"id": "3f2c1a9e-0000-4000-8000-000000000001"}),
            )
            .await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::NOT_FOUND, sentence),
            "{path}"
        );
        let reply = w.post(path, &f.admin, &json!({"id": "nope"})).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, "That is not a valid id."),
            "{path}"
        );
    }
}
