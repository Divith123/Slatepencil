//! Transport end to end on a private PostgreSQL: the real router, the real SQL, the unprivileged
//! database role with row-level security on (the policies of `rls/parts/campus/transport.sql` and
//! `rls/parts/platform/bulk.sql`), sessions signed as the sign-in library signs them. The legacy API has no
//! e2e spec for transport, so every case is written from the legacy services
//! (`legacy/src/transport`): one test drives the named cases so the cluster starts once and
//! always stops.
//!
//! Needs the PostgreSQL binaries (`SLATEPENCIL_PG_BIN`, for example
//! `/opt/homebrew/opt/postgresql@18/bin`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

#[path = "../support/mod.rs"]
mod support;

use std::future::Future;

use http::StatusCode;
use persistence::testing::TempPostgres;
use serde_json::{Value, json};
use support::{Reply, World};

const A: &str = "w-aaaaaaaa";
const B: &str = "w-bbbbbbbb";
const ID: &str = "3f2c1a9e-0000-4000-8000-000000000001";

/// Two institutions. In A (a school): an admin, a front desk (may read transport), a gate officer, a
/// teacher and a parent, with four students. In B: an owner, a student and a vehicle.
struct Fx {
    world: World,
    admin: String,
    desk: String,
    gate: String,
    teacher: String,
    guardian: String,
    owner_b: String,
    students: Vec<String>,
    other: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let world = World::new(server).await;
    for part in [
        include_str!("../../../../crates/persistence/rls/parts/campus/transport.sql"),
        include_str!("../../../../crates/persistence/rls/parts/platform/bulk.sql"),
    ] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(part.to_owned()))
            .execute(&world.owner)
            .await
            .unwrap();
    }
    let (founder_a, _) = world.person("founder-a").await;
    let (founder_b, owner_b) = world.person("founder-b").await;
    world.workspace(A, &founder_a).await;
    world.workspace(B, &founder_b).await;
    world.member(B, &founder_b, "owner").await;
    sqlx::query("update workspace set type = 'school' where id = $1")
        .bind(A)
        .execute(&world.owner)
        .await
        .unwrap();
    let (_, admin) = world.staff_member(A, "admin", "admin").await;
    let (_, desk) = world.staff_member(A, "desk", "front-desk").await;
    let (_, gate) = world.staff_member(A, "gate", "gate").await;
    let (_, teacher) = world.staff_member(A, "teacher", "teacher").await;
    let (_, guardian) = world.staff_member(A, "guardian", "guardian").await;
    let mut students = Vec::new();
    for n in 1..=6 {
        students.push(world.student(A, n).await);
    }
    let other = world.student(B, 9).await;
    Fx {
        world,
        admin,
        desk,
        gate,
        teacher,
        guardian,
        owner_b,
        students,
        other,
    }
}

impl Fx {
    async fn vehicle(&self, name: &str, plate: &str, capacity: i64) -> String {
        let made = self
            .world
            .post(
                "/v1/transport/vehicles",
                &self.admin,
                &json!({"name": name, "registrationNumber": plate, "capacity": capacity}),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    async fn route(&self, name: &str, code: &str, extra: Value) -> Value {
        let mut body = json!({"name": name, "code": code});
        for (key, value) in extra.as_object().cloned().unwrap_or_default() {
            body[key] = value;
        }
        let made = self
            .world
            .post("/v1/transport/routes", &self.admin, &body)
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body
    }

    fn seat(&self, route: &str, student: &str, stop: Option<&str>) -> impl Future<Output = Reply> {
        let mut body = json!({"routeId": route, "studentId": student});
        if let Some(stop) = stop {
            body["stopId"] = json!(stop);
        }
        async move {
            self.world
                .post("/v1/transport/allocations", &self.admin, &body)
                .await
        }
    }

    async fn seated(&self, route: &str, student: &str, stop: Option<&str>) -> Value {
        let made = self.seat(route, student, stop).await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body
    }

    async fn today(&self) -> String {
        sqlx::query_scalar("select (now() at time zone 'utc')::date::text")
            .fetch_one(&self.world.owner)
            .await
            .unwrap()
    }
}

/// Runs `action` while another transaction holds the row `id` of `table` in the one way that only an
/// explicit row lock (`for update`) conflicts with. The action must still be waiting after 400 ms,
/// and completes once the row is let go. A handler that does not take the row first does not wait.
async fn waits_for_row<T>(f: &Fx, table: &str, id: &str, action: impl Future<Output = T>) -> T {
    let mut tx = f.world.owner.begin().await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select 1 from {table} where id = $1 for no key update"
    )))
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    let mut action = Box::pin(action);
    let early = tokio::time::timeout(std::time::Duration::from_millis(400), action.as_mut()).await;
    assert!(early.is_err(), "it did not wait for the row of {table}");
    tx.commit().await.unwrap();
    action.await
}

fn said(reply: &Reply) -> &str {
    reply.body["message"].as_str().unwrap_or_default()
}

async fn who_may_do_what(f: &Fx) {
    let w = &f.world;
    // Reading: the front desk may (transport.view); the gate officer, a teacher and a parent may not.
    for path in [
        "/v1/transport/vehicles",
        "/v1/transport/routes",
        "/v1/transport/allocations",
    ] {
        for (cookie, status) in [
            (&f.admin, StatusCode::OK),
            (&f.desk, StatusCode::OK),
            (&f.gate, StatusCode::FORBIDDEN),
            (&f.teacher, StatusCode::FORBIDDEN),
            (&f.guardian, StatusCode::FORBIDDEN),
        ] {
            assert_eq!(w.get(path, cookie).await.status, status, "{path}");
        }
        assert_eq!(
            w.get(path, "garbage").await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    // Changing needs transport.edit and removing transport.delete: the front desk has neither.
    let vehicle = json!({"name": "Bus 1", "registrationNumber": "KA-01"});
    assert_eq!(
        w.post("/v1/transport/vehicles", &f.desk, &vehicle)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    let made = w.post("/v1/transport/vehicles", &f.admin, &vehicle).await;
    assert_eq!(made.status, StatusCode::CREATED);
    let id = made.body["id"].as_str().unwrap();
    assert_eq!(
        w.patch(
            &format!("/v1/transport/vehicles/{id}"),
            &f.desk,
            &json!({"name": "x"})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/transport/vehicles/delete", &f.desk, &json!({"id": id}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post(
            "/v1/transport/routes",
            &f.desk,
            &json!({"name": "R", "code": "R1"})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    let route = f.route("North", "N1", json!({})).await;
    let route_id = route["id"].as_str().unwrap();
    for (method, path) in [
        ("POST", "/v1/transport/allocations".to_owned()),
        ("POST", format!("/v1/transport/routes/{route_id}/roster")),
    ] {
        let body = json!({"routeId": route_id, "studentId": f.students[0], "status": "boarded"});
        let reply = w.call(method, &path, Some(&f.desk), &[], Some(&body)).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{path}");
    }
    assert_eq!(
        w.get(&format!("/v1/transport/routes/{route_id}/roster"), &f.desk)
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        w.post(
            "/v1/transport/routes/delete",
            &f.desk,
            &json!({"id": route_id})
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.post("/v1/transport/vehicles", &f.guardian, &vehicle)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
}

async fn the_fleet(f: &Fx) {
    let w = &f.world;
    // A vehicle is written the way the legacy wrote it: name spaces collapsed, plate upper case,
    // seats 30 unless a whole number from 1 to 999 was sent, the rest trimmed and cut.
    let made = w
        .post(
            "/v1/transport/vehicles",
            &f.admin,
            &json!({"name": "  Bus   One ", "registrationNumber": " ka-01-ab-1234 ",
                    "driverName": " Mr Rao ", "driverPhone": " 98450 11122 ", "attendantName": "Mrs Devi",
                    "accessible": true}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let bus = made.body.clone();
    assert_eq!(
        bus,
        json!({"id": bus["id"], "name": "Bus One", "registrationNumber": "KA-01-AB-1234",
               "capacity": 30, "driverName": "Mr Rao", "driverPhone": "98450 11122",
               "attendantName": "Mrs Devi", "accessible": true, "attendantRequired": true,
               "active": true})
    );
    let id = bus["id"].as_str().unwrap().to_owned();
    // Another institution does not carry children, so an attendant is not expected there.
    let abroad = w
        .post(
            "/v1/transport/vehicles",
            &f.owner_b,
            &json!({"name": "Van", "registrationNumber": "ka-01-ab-1234", "capacity": "12"}),
        )
        .await;
    assert_eq!(abroad.status, StatusCode::CREATED, "{}", abroad.body);
    assert_eq!(abroad.body["attendantRequired"], false);
    assert_eq!(abroad.body["capacity"], 12);

    // The sentences of the validation pipe.
    for (body, sentence) in [
        // The legacy DTO ends a required field with `@IsString`, which is judged last, so a name
        // that is missing is told it is too long.
        (
            json!({"registrationNumber": "X"}),
            "Keep the name under 80 characters.",
        ),
        (
            json!({"name": "  ", "registrationNumber": "X"}),
            "Give the vehicle a name.",
        ),
        (
            json!({"name": "x".repeat(81), "registrationNumber": "X"}),
            "Keep the name under 80 characters.",
        ),
        (
            json!({"name": "Bus"}),
            "Keep the registration under 20 characters.",
        ),
        (
            json!({"name": "Bus", "registrationNumber": " "}),
            "Give the registration number.",
        ),
        (
            json!({"name": "Bus", "registrationNumber": "x".repeat(21)}),
            "Keep the registration under 20 characters.",
        ),
        (
            json!({"name": "Bus", "registrationNumber": "X", "capacity": 0}),
            "A vehicle needs at least one seat.",
        ),
        (
            json!({"name": "Bus", "registrationNumber": "X", "capacity": 1000}),
            "A vehicle can have at most 999 seats.",
        ),
        (
            json!({"name": "Bus", "registrationNumber": "X", "capacity": 2.5}),
            "Seats must be a whole number.",
        ),
    ] {
        let reply = w.post("/v1/transport/vehicles", &f.admin, &body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(said(&reply), sentence, "{body}");
    }
    // A plate is unique in an institution whatever its case; a plate of another institution is free.
    let clash = w
        .post(
            "/v1/transport/vehicles",
            &f.admin,
            &json!({"name": "Twin", "registrationNumber": "KA-01-ab-1234"}),
        )
        .await;
    assert_eq!(clash.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&clash),
        "Another vehicle already has that registration."
    );

    // A change touches only what it sends, and the list is by name.
    let second = f.vehicle("Alpha", "MH-02", 40).await;
    let changed = w
        .patch(
            &format!("/v1/transport/vehicles/{id}"),
            &f.admin,
            &json!({"capacity": 45, "active": false, "driverName": ""}),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    assert_eq!(changed.body["name"], "Bus One");
    assert_eq!(changed.body["capacity"], 45);
    assert_eq!(changed.body["active"], false);
    assert_eq!(changed.body["driverName"], "");
    assert_eq!(changed.body["driverPhone"], "98450 11122");
    let list = w.get("/v1/transport/vehicles", &f.desk).await;
    let names: Vec<&str> = list.body["vehicles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["Alpha", "Bus One"],
        "by name, and only this institution's"
    );
    // Renaming the plate onto another vehicle's is refused, not a 500.
    let taken = w
        .patch(
            &format!("/v1/transport/vehicles/{second}"),
            &f.admin,
            &json!({"registrationNumber": "ka-01-ab-1234"}),
        )
        .await;
    assert_eq!(taken.status, StatusCode::CONFLICT, "{}", taken.body);
    // A change that is not valid is the pipe's word; a vehicle that is not there is a 404.
    let bad = w
        .patch(
            &format!("/v1/transport/vehicles/{id}"),
            &f.admin,
            &json!({"name": ""}),
        )
        .await;
    assert_eq!(
        (bad.status, said(&bad)),
        (StatusCode::BAD_REQUEST, "Give the vehicle a name.")
    );
    let missing = w
        .patch(
            &format!("/v1/transport/vehicles/{ID}"),
            &f.admin,
            &json!({"name": "x"}),
        )
        .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(said(&missing), "That vehicle is not in the fleet.");
    let not_an_id = w
        .patch(
            "/v1/transport/vehicles/nope",
            &f.admin,
            &json!({"name": "x"}),
        )
        .await;
    assert_eq!(not_an_id.status, StatusCode::NOT_FOUND);
    assert_eq!(said(&not_an_id), "That record was not found.");

    // Seats are never taken away from riders who sit in them.
    let route = f.route("North", "N1", json!({"vehicleId": second})).await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    for n in 0..3 {
        f.seated(&route_id, &f.students[n], None).await;
    }
    let squeeze = w
        .patch(
            &format!("/v1/transport/vehicles/{second}"),
            &f.admin,
            &json!({"capacity": 2}),
        )
        .await;
    assert_eq!(squeeze.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&squeeze),
        "A route it runs already carries 3 riders, more than 2 seats."
    );
    assert_eq!(
        w.patch(
            &format!("/v1/transport/vehicles/{second}"),
            &f.admin,
            &json!({"capacity": 3})
        )
        .await
        .status,
        StatusCode::OK
    );

    // Taking a vehicle out leaves its routes without one.
    let gone = w
        .post(
            "/v1/transport/vehicles/delete",
            &f.admin,
            &json!({"id": second}),
        )
        .await;
    assert_eq!(
        (gone.status, gone.body),
        (StatusCode::OK, json!({"deleted": true}))
    );
    let routes = w.get("/v1/transport/routes", &f.admin).await;
    assert_eq!(routes.body["routes"][0]["vehicleId"], Value::Null);
    assert_eq!(routes.body["routes"][0]["vehicleName"], Value::Null);
    assert_eq!(routes.body["routes"][0]["capacity"], Value::Null);
    assert_eq!(routes.body["routes"][0]["studentCount"], 3);
    let again = w
        .post(
            "/v1/transport/vehicles/delete",
            &f.admin,
            &json!({"id": second}),
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::NOT_FOUND, "That vehicle is not in the fleet.")
    );
    let nonsense = w
        .post(
            "/v1/transport/vehicles/delete",
            &f.admin,
            &json!({"id": "x"}),
        )
        .await;
    assert_eq!(
        (nonsense.status, said(&nonsense)),
        (StatusCode::BAD_REQUEST, "That is not a valid id.")
    );
}

async fn roads_and_stops(f: &Fx) {
    let w = &f.world;
    let bus = f.vehicle("Bus 1", "KA-01", 30).await;
    let made = f
        .route(
            "  North   loop ",
            " n1 ",
            json!({"vehicleId": bus, "monthlyFee": "2500",
                   "stops": [{"name": " Gate  1 ", "pickupTime": "07:30", "dropTime": "15:30"},
                             {"pickupTime": "07:45"}, {"name": "Park", "pickupTime": ""}]}),
        )
        .await;
    assert_eq!(made["name"], "North loop");
    assert_eq!(made["code"], "N1");
    assert_eq!(made["monthlyFee"], 2500);
    assert_eq!(made["vehicleName"], "Bus 1");
    assert_eq!(made["capacity"], 30);
    assert_eq!(made["studentCount"], 0);
    let stops: Vec<(&str, i64, Option<&str>, Option<&str>)> = made["stops"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["name"].as_str().unwrap(),
                s["position"].as_i64().unwrap(),
                s["pickupTime"].as_str(),
                s["dropTime"].as_str(),
            )
        })
        .collect();
    assert_eq!(
        stops,
        [
            ("Gate 1", 0, Some("07:30"), Some("15:30")),
            ("Stop 2", 1, Some("07:45"), None),
            ("Park", 2, None, None),
        ]
    );
    let route_id = made["id"].as_str().unwrap().to_owned();

    for (body, sentence) in [
        (json!({"code": "X"}), "Keep the name under 120 characters."),
        (json!({"name": " ", "code": "X"}), "Give the route a name."),
        (json!({"name": "R"}), "Keep the code under 12 characters."),
        (
            json!({"name": "R", "code": " "}),
            "Give the route a short code.",
        ),
        (
            json!({"name": "R", "code": "x".repeat(13)}),
            "Keep the code under 12 characters.",
        ),
        (
            json!({"name": "x".repeat(121), "code": "X"}),
            "Keep the name under 120 characters.",
        ),
        (
            json!({"name": "R", "code": "X", "vehicleId": "nope"}),
            "Choose a vehicle from the fleet.",
        ),
        (
            json!({"name": "R", "code": "X", "monthlyFee": -1}),
            "The fee cannot be negative.",
        ),
        (
            json!({"name": "R", "code": "X", "monthlyFee": 1.5}),
            "The fee must be a whole number of the smallest unit.",
        ),
        (
            json!({"name": "R", "code": "X", "stops": (0..41).map(|_| json!({})).collect::<Vec<_>>()}),
            "A route can have at most 40 stops.",
        ),
        (
            json!({"name": "R", "code": "X", "stops": [{"pickupTime": "7:30"}]}),
            "Use a time written as HH:MM.",
        ),
    ] {
        let reply = w.post("/v1/transport/routes", &f.admin, &body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(said(&reply), sentence, "{body}");
    }
    // A code is unique whatever its case; a vehicle that is not this institution's is not found.
    let clash = w
        .post(
            "/v1/transport/routes",
            &f.admin,
            &json!({"name": "Other", "code": "N1"}),
        )
        .await;
    assert_eq!(
        (clash.status, said(&clash)),
        (
            StatusCode::CONFLICT,
            "Another route already uses that code."
        )
    );
    let abroad = w
        .post(
            "/v1/transport/routes",
            &f.admin,
            &json!({"name": "Other", "code": "Z9", "vehicleId": ID}),
        )
        .await;
    assert_eq!(
        (abroad.status, said(&abroad)),
        (StatusCode::NOT_FOUND, "That vehicle is not in the fleet.")
    );
    let theirs = f
        .world
        .post(
            "/v1/transport/vehicles",
            &f.owner_b,
            &json!({"name": "Van", "registrationNumber": "B-1"}),
        )
        .await;
    let theirs = theirs.body["id"].as_str().unwrap().to_owned();
    let stolen = w
        .post(
            "/v1/transport/routes",
            &f.admin,
            &json!({"name": "Other", "code": "Z9", "vehicleId": theirs}),
        )
        .await;
    assert_eq!(
        stolen.status,
        StatusCode::NOT_FOUND,
        "another institution's vehicle is not found"
    );

    // Riders keep the stop a change names by its id; what the list leaves out is gone.
    let first = made["stops"][0]["id"].as_str().unwrap().to_owned();
    let third = made["stops"][2]["id"].as_str().unwrap().to_owned();
    f.seated(&route_id, &f.students[0], Some(&first)).await;
    f.seated(&route_id, &f.students[1], Some(&third)).await;
    let changed = w
        .patch(
            &format!("/v1/transport/routes/{route_id}"),
            &f.admin,
            &json!({"code": "n2", "stops": [{"id": first, "name": "Gate one", "dropTime": "16:00"},
                                             {"id": ID, "name": "Brand new"}]}),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    assert_eq!(changed.body["code"], "N2");
    assert_eq!(
        changed.body["name"], "North loop",
        "what was not sent stays"
    );
    let after = changed.body["stops"].as_array().unwrap();
    assert_eq!(after.len(), 2);
    assert_eq!(
        after[0]["id"],
        json!(first),
        "the stop the list named is changed in place"
    );
    assert_eq!(after[0]["name"], "Gate one");
    assert_eq!(
        after[0]["pickupTime"],
        Value::Null,
        "a time not sent is cleared: the list is whole"
    );
    assert_eq!(after[0]["dropTime"], "16:00");
    assert_ne!(
        after[1]["id"],
        json!(ID),
        "an id of no stop of this route is ignored"
    );
    let seats = w
        .get(
            &format!("/v1/transport/allocations?routeId={route_id}"),
            &f.admin,
        )
        .await;
    let by_student: Vec<(&str, Option<&str>)> = seats.body["allocations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["studentId"].as_str().unwrap(), a["stopName"].as_str()))
        .collect();
    assert_eq!(
        by_student,
        [
            (f.students[0].as_str(), Some("Gate one")),
            (f.students[1].as_str(), None)
        ],
        "the rider of a stop that went is left without one"
    );
    // A change without stops leaves them; an empty list clears them.
    let kept = w
        .patch(
            &format!("/v1/transport/routes/{route_id}"),
            &f.admin,
            &json!({"active": false}),
        )
        .await;
    assert_eq!(kept.body["stops"].as_array().unwrap().len(), 2);
    assert_eq!(kept.body["active"], false);
    let cleared = w
        .patch(
            &format!("/v1/transport/routes/{route_id}"),
            &f.admin,
            &json!({"stops": []}),
        )
        .await;
    assert_eq!(cleared.body["stops"], json!([]));
    // A code taken by another route is refused as a conflict, not a 500.
    let other = f.route("South", "S1", json!({})).await;
    let taken = w
        .patch(
            &format!("/v1/transport/routes/{}", other["id"].as_str().unwrap()),
            &f.admin,
            &json!({"code": "n2"}),
        )
        .await;
    assert_eq!(taken.status, StatusCode::CONFLICT, "{}", taken.body);
    // The list is by code and counts riders.
    let list = w.get("/v1/transport/routes", &f.desk).await;
    let codes: Vec<(&str, i64)> = list.body["routes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["code"].as_str().unwrap(),
                r["studentCount"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(codes, [("N2", 2), ("S1", 0)]);
    // A vehicle with fewer seats than the route carries is refused, by name.
    let small = f.vehicle("Mini", "KA-09", 1).await;
    let refused = w
        .patch(
            &format!("/v1/transport/routes/{route_id}"),
            &f.admin,
            &json!({"vehicleId": small}),
        )
        .await;
    assert_eq!(refused.status, StatusCode::CONFLICT);
    assert_eq!(
        said(&refused),
        "Mini has 1 seats and this route already carries 2."
    );
    let unset = w
        .patch(
            &format!("/v1/transport/routes/{route_id}"),
            &f.admin,
            &json!({"vehicleId": null}),
        )
        .await;
    assert_eq!(
        unset.body["vehicleId"],
        Value::Null,
        "null takes the vehicle off"
    );
    // Taking a route off the road takes its seats with it.
    let gone = w
        .post(
            "/v1/transport/routes/delete",
            &f.admin,
            &json!({"id": route_id}),
        )
        .await;
    assert_eq!(
        (gone.status, gone.body),
        (StatusCode::OK, json!({"deleted": true}))
    );
    assert_eq!(
        f.world
            .count("select count(*) from transport_allocation")
            .await,
        0
    );
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from transport_stop where route_id = '{route_id}'"
            ))
            .await,
        0,
        "its stops go with it"
    );
    let again = w
        .post(
            "/v1/transport/routes/delete",
            &f.admin,
            &json!({"id": route_id}),
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::NOT_FOUND, "That route is not on the road.")
    );
}

async fn seats(f: &Fx) {
    let w = &f.world;
    let bus = f.vehicle("Mini", "KA-09", 2).await;
    let route = f
        .route(
            "North",
            "N1",
            json!({"vehicleId": bus, "stops": [{"name": "Gate"}]}),
        )
        .await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    let gate = route["stops"][0]["id"].as_str().unwrap().to_owned();
    let elsewhere = f
        .route("South", "S1", json!({"stops": [{"name": "Far"}]}))
        .await;
    let far = elsewhere["stops"][0]["id"].as_str().unwrap().to_owned();

    let seat = f.seated(&route_id, &f.students[0], Some(&gate)).await;
    assert_eq!(
        seat,
        json!({"id": seat["id"], "routeId": route_id, "routeName": "North", "studentId": f.students[0],
               "studentName": "Asha Student1", "admissionNumber": "A-1", "className": "Class 5",
               "stopId": gate, "stopName": "Gate"})
    );
    let no_stop = f.seated(&route_id, &f.students[1], None).await;
    assert_eq!(
        (no_stop["stopId"].clone(), no_stop["stopName"].clone()),
        (Value::Null, Value::Null)
    );
    // One seat each; the vehicle's seats are all there is.
    let twice = f.seat(&route_id, &f.students[0], None).await;
    assert_eq!(
        (twice.status, said(&twice)),
        (
            StatusCode::CONFLICT,
            "They already have a seat on this route."
        )
    );
    let full = f.seat(&route_id, &f.students[2], None).await;
    assert_eq!(
        (full.status, said(&full)),
        (StatusCode::CONFLICT, "Mini is full: all 2 seats are taken.")
    );
    // A stop of another route, a student of another institution and a route that is not there.
    let wrong = f
        .seat(
            elsewhere["id"].as_str().unwrap(),
            &f.students[2],
            Some(&gate),
        )
        .await;
    assert_eq!(
        (wrong.status, said(&wrong)),
        (StatusCode::BAD_REQUEST, "That stop is not on this route.")
    );
    let right = f
        .seat(
            elsewhere["id"].as_str().unwrap(),
            &f.students[2],
            Some(&far),
        )
        .await;
    assert_eq!(right.status, StatusCode::CREATED);
    let stranger = f.seat(&route_id, &f.other, None).await;
    assert_eq!(
        (stranger.status, said(&stranger)),
        (StatusCode::NOT_FOUND, "That person is not on the register.")
    );
    let ghost = f.seat(ID, &f.students[3], None).await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That route is not on the road.")
    );
    for (body, sentence) in [
        (json!({"studentId": f.students[3]}), "Choose a route."),
        (json!({"routeId": route_id}), "Choose {a person}."),
        (
            json!({"routeId": route_id, "studentId": f.students[3], "stopId": "nope"}),
            "Choose one of the stops of this route.",
        ),
    ] {
        let reply = w.post("/v1/transport/allocations", &f.admin, &body).await;
        assert_eq!(
            (reply.status, said(&reply)),
            (StatusCode::BAD_REQUEST, sentence),
            "{body}"
        );
    }
    // The list: by route code then admission number, filtered, paged, with the total.
    let all = w.get("/v1/transport/allocations", &f.desk).await;
    assert_eq!(all.body["total"], 3);
    let order: Vec<&str> = all.body["allocations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["routeName"].as_str().unwrap())
        .collect();
    assert_eq!(order, ["North", "North", "South"]);
    let one = w
        .get(
            &format!("/v1/transport/allocations?studentId={}", f.students[2]),
            &f.desk,
        )
        .await;
    assert_eq!(one.body["total"], 1);
    let page = w
        .get("/v1/transport/allocations?limit=1&offset=1", &f.desk)
        .await;
    assert_eq!(
        (
            page.body["allocations"].as_array().unwrap().len(),
            page.body["total"].clone()
        ),
        (1, json!(3))
    );
    let bad = w.get("/v1/transport/allocations?limit=0", &f.desk).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let bad = w
        .get("/v1/transport/allocations?routeId=nope", &f.desk)
        .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    // Giving a seat up frees it.
    let id = seat["id"].as_str().unwrap();
    let freed = w
        .call(
            "POST",
            &format!("/v1/transport/allocations/{id}/detach"),
            Some(&f.admin),
            &[],
            None,
        )
        .await;
    assert_eq!(
        (freed.status, freed.body),
        (StatusCode::OK, json!({"detached": true}))
    );
    assert_eq!(
        f.seat(&route_id, &f.students[2], None).await.status,
        StatusCode::CREATED
    );
    let again = w
        .call(
            "POST",
            &format!("/v1/transport/allocations/{id}/detach"),
            Some(&f.admin),
            &[],
            None,
        )
        .await;
    assert_eq!(
        (again.status, said(&again)),
        (StatusCode::NOT_FOUND, "That seat is not on any route.")
    );
}

fn riders(reply: &Reply) -> Vec<(String, String)> {
    reply.body["riders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["studentName"].as_str().unwrap().to_owned(),
                r["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

async fn the_roll_of_a_trip(f: &Fx) {
    let w = &f.world;
    let route = f
        .route(
            "North",
            "N1",
            json!({"stops": [{"name": "First"}, {"name": "Second"}]}),
        )
        .await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    let (first, second) = (
        route["stops"][0]["id"].as_str().unwrap().to_owned(),
        route["stops"][1]["id"].as_str().unwrap().to_owned(),
    );
    f.seated(&route_id, &f.students[1], Some(&second)).await;
    f.seated(&route_id, &f.students[0], Some(&first)).await;
    f.seated(&route_id, &f.students[2], None).await;
    let roster = w
        .get(&format!("/v1/transport/routes/{route_id}/roster"), &f.desk)
        .await;
    assert_eq!(roster.status, StatusCode::OK, "{}", roster.body);
    assert_eq!(roster.body["routeName"], "North");
    assert_eq!(roster.body["day"], json!(f.today().await));
    assert_eq!(roster.body["direction"], "pickup");
    assert_eq!(
        (
            roster.body["onBoard"].clone(),
            roster.body["waiting"].clone()
        ),
        (json!(0), json!(3))
    );
    assert_eq!(
        riders(&roster).into_iter().map(|r| r.0).collect::<Vec<_>>(),
        ["Asha Student1", "Asha Student2", "Asha Student3"],
        "by stop, riders without one last"
    );
    assert_eq!(roster.body["riders"][0]["boardedAt"], Value::Null);

    let mark = |student: &str, status: &str, direction: Option<&str>| {
        let mut body = json!({"studentId": student, "status": status});
        if let Some(direction) = direction {
            body["direction"] = json!(direction);
        }
        let path = format!("/v1/transport/routes/{route_id}/roster");
        let admin = f.admin.clone();
        async move { f.world.post(&path, &admin, &body).await }
    };
    // Off before on is refused; boarded stays on board until marked off.
    let early = mark(&f.students[0], "alighted", None).await;
    assert_eq!(
        (early.status, said(&early)),
        (
            StatusCode::CONFLICT,
            "They have not boarded, so they cannot be marked off."
        )
    );
    let boarded = mark(&f.students[0], "boarded", None).await;
    assert_eq!(boarded.status, StatusCode::OK, "{}", boarded.body);
    assert_eq!(
        (
            boarded.body["onBoard"].clone(),
            boarded.body["waiting"].clone()
        ),
        (json!(1), json!(2))
    );
    let at = boarded.body["riders"][0]["boardedAt"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        at.ends_with('Z') && at.len() == 24,
        "an ISO time with milliseconds: {at}"
    );
    assert_eq!(boarded.body["riders"][0]["alightedAt"], Value::Null);
    let off = mark(&f.students[0], "alighted", None).await;
    assert_eq!(off.body["riders"][0]["state"], "alighted");
    assert_eq!(
        off.body["riders"][0]["boardedAt"],
        json!(at),
        "the time they boarded is kept"
    );
    assert!(off.body["riders"][0]["alightedAt"].is_string());
    assert_eq!(off.body["onBoard"], 0);
    let again = mark(&f.students[0], "alighted", None).await;
    assert_eq!(again.status, StatusCode::OK, "off is off again");
    // Absent clears the time they boarded; the drop trip is its own roll.
    let absent = mark(&f.students[0], "absent", None).await;
    assert_eq!(absent.body["riders"][0]["state"], "absent");
    assert_eq!(absent.body["riders"][0]["boardedAt"], Value::Null);
    assert_eq!(absent.body["riders"][0]["alightedAt"], Value::Null);
    let drop = w
        .get(
            &format!("/v1/transport/routes/{route_id}/roster?direction=drop"),
            &f.admin,
        )
        .await;
    assert_eq!(drop.body["direction"], "drop");
    assert!(riders(&drop).iter().all(|r| r.1 == "waiting"));
    let boarded_drop = mark(&f.students[1], "boarded", Some("drop")).await;
    assert_eq!(boarded_drop.body["direction"], "drop");
    assert_eq!(boarded_drop.body["onBoard"], 1);
    let pickup = w
        .get(&format!("/v1/transport/routes/{route_id}/roster"), &f.admin)
        .await;
    assert_eq!(
        pickup.body["onBoard"], 0,
        "the pickup roll is not the drop roll"
    );
    // Who is not on the route, a status that is not one, a direction that is not one.
    let stranger = mark(&f.students[3], "boarded", None).await;
    assert_eq!(
        (stranger.status, said(&stranger)),
        (
            StatusCode::NOT_FOUND,
            "They do not have a seat on this route."
        )
    );
    let odd = mark(&f.students[0], "asleep", None).await;
    assert_eq!(
        (odd.status, said(&odd)),
        (StatusCode::BAD_REQUEST, "Mark them boarded, off or absent.")
    );
    let way = mark(&f.students[0], "boarded", Some("sideways")).await;
    assert_eq!(way.status, StatusCode::BAD_REQUEST);
    let who = w
        .post(
            &format!("/v1/transport/routes/{route_id}/roster"),
            &f.admin,
            &json!({"studentId": "x", "status": "boarded"}),
        )
        .await;
    assert_eq!(
        (who.status, said(&who)),
        (StatusCode::BAD_REQUEST, "Choose a rider.")
    );
    let query = w
        .get(
            &format!("/v1/transport/routes/{route_id}/roster?direction=x"),
            &f.admin,
        )
        .await;
    assert_eq!(query.status, StatusCode::BAD_REQUEST);
    let ghost = w
        .get(&format!("/v1/transport/routes/{ID}/roster"), &f.admin)
        .await;
    assert_eq!(
        (ghost.status, said(&ghost)),
        (StatusCode::NOT_FOUND, "That route is not on the road.")
    );
    // Two people marking the same rider first, at once, do not fail: the later mark wins.
    sqlx::raw_sql(
        "create function slow_board() returns trigger language plpgsql as $$ begin perform pg_sleep(0.1); return new; end $$;
         create trigger slow_board before insert on transport_boarding for each row execute function slow_board();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let replies = support::join_all(4, |i| {
        mark(
            &f.students[2],
            if i % 2 == 0 { "boarded" } else { "absent" },
            None,
        )
    })
    .await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        f.world
            .count(&format!(
                "select count(*) from transport_boarding where student_id = '{}' and direction = 'pickup'",
                f.students[2]
            ))
            .await,
        1,
        "one record for the rider on the trip"
    );
}

async fn another_institution(f: &Fx) {
    let w = &f.world;
    let bus = f.vehicle("Bus 1", "KA-01", 30).await;
    let route = f
        .route(
            "North",
            "N1",
            json!({"vehicleId": bus, "stops": [{"name": "Gate"}]}),
        )
        .await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    let gate = route["stops"][0]["id"].as_str().unwrap().to_owned();
    let seat = f.seated(&route_id, &f.students[0], Some(&gate)).await;
    let seat_id = seat["id"].as_str().unwrap().to_owned();
    f.seated(&route_id, &f.students[1], None).await;
    let own = w
        .post(
            "/v1/transport/vehicles",
            &f.owner_b,
            &json!({"name": "Van", "registrationNumber": "B-1"}),
        )
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let own_route = w
        .post(
            "/v1/transport/routes",
            &f.owner_b,
            &json!({"name": "Their road", "code": "T1"}),
        )
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    // With row-level security, and with the application alone (the table owner is not bound by it).
    let alone = w.without_rls();
    for (round, world) in [w, &alone].into_iter().enumerate() {
        // B's owner sees nothing of A's and cannot reach it by id.
        let vehicles = world.get("/v1/transport/vehicles", &f.owner_b).await;
        assert_eq!(
            vehicles.body["vehicles"].as_array().unwrap().len(),
            1 + round,
            "only B's own"
        );
        let routes = world.get("/v1/transport/routes", &f.owner_b).await;
        assert_eq!(routes.body["routes"].as_array().unwrap().len(), 1);
        assert_eq!(
            world
                .get("/v1/transport/allocations", &f.owner_b)
                .await
                .body["total"],
            0
        );
        assert_eq!(
            world
                .get(
                    &format!("/v1/transport/allocations?routeId={route_id}"),
                    &f.owner_b
                )
                .await
                .body["total"],
            0
        );
        for (method, path, body) in [
            (
                "PATCH",
                format!("/v1/transport/vehicles/{bus}"),
                json!({"name": "x"}),
            ),
            (
                "PATCH",
                format!("/v1/transport/routes/{route_id}"),
                json!({"name": "x"}),
            ),
            (
                "POST",
                "/v1/transport/vehicles/delete".to_owned(),
                json!({"id": bus}),
            ),
            (
                "POST",
                "/v1/transport/routes/delete".to_owned(),
                json!({"id": route_id}),
            ),
            (
                "POST",
                format!("/v1/transport/allocations/{seat_id}/detach"),
                json!({}),
            ),
            (
                "POST",
                "/v1/transport/allocations".to_owned(),
                json!({"routeId": route_id, "studentId": f.other}),
            ),
            (
                "POST",
                "/v1/transport/allocations".to_owned(),
                json!({"routeId": own_route, "studentId": f.students[1]}),
            ),
            (
                "POST",
                format!("/v1/transport/routes/{route_id}/roster"),
                json!({"studentId": f.students[0], "status": "boarded"}),
            ),
            (
                "GET",
                format!("/v1/transport/routes/{route_id}/roster"),
                json!(null),
            ),
        ] {
            let reply = if method == "PATCH" {
                world.patch(&path, &f.owner_b, &body).await
            } else {
                world
                    .call(
                        method,
                        &path,
                        Some(&f.owner_b),
                        &[],
                        (!body.is_null()).then_some(&body),
                    )
                    .await
            };
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{method} {path}: {}",
                reply.body
            );
        }
        // Nothing of A's is told to B: not that a change would leave a route without seats.
        let squeeze = world
            .patch(
                &format!("/v1/transport/vehicles/{bus}"),
                &f.owner_b,
                &json!({"capacity": 1}),
            )
            .await;
        assert_eq!(squeeze.status, StatusCode::NOT_FOUND, "{}", squeeze.body);
        let small = world
            .post(
                "/v1/transport/vehicles",
                &f.owner_b,
                &json!({"name": "Mini", "registrationNumber": format!("MINI-{round}"), "capacity": 1}),
            )
            .await;
        assert_eq!(small.status, StatusCode::CREATED, "{}", small.body);
        let squeeze = world
            .patch(
                &format!("/v1/transport/routes/{route_id}"),
                &f.owner_b,
                &json!({"vehicleId": small.body["id"]}),
            )
            .await;
        assert_eq!(squeeze.status, StatusCode::NOT_FOUND, "{}", squeeze.body);
        // A route of theirs cannot take one of A's vehicles.
        let stolen = world
            .patch(
                &format!("/v1/transport/routes/{own_route}"),
                &f.owner_b,
                &json!({"vehicleId": bus}),
            )
            .await;
        assert_eq!(stolen.status, StatusCode::NOT_FOUND, "{}", stolen.body);
        assert_eq!(
            world
                .patch(
                    &format!("/v1/transport/routes/{own_route}"),
                    &f.owner_b,
                    &json!({"vehicleId": own})
                )
                .await
                .status,
            StatusCode::OK
        );
        assert_eq!(
            world
                .patch(
                    &format!("/v1/transport/routes/{own_route}"),
                    &f.owner_b,
                    &json!({"vehicleId": null})
                )
                .await
                .status,
            StatusCode::OK
        );
    }
    // Nothing of A's changed.
    assert_eq!(
        f.world
            .count("select count(*) from transport_vehicle where workspace_id = 'w-aaaaaaaa'")
            .await,
        1
    );
    assert_eq!(
        f.world
            .count("select count(*) from transport_allocation where workspace_id = 'w-aaaaaaaa'")
            .await,
        2
    );
    assert_eq!(
        w.get("/v1/transport/routes", &f.admin).await.body["routes"][0]["name"],
        "North"
    );
}

async fn races(f: &Fx) {
    let w = &f.world;
    // Slow the insert so the requests really overlap.
    sqlx::raw_sql(
        "create function slow_seat() returns trigger language plpgsql as $$ begin perform pg_sleep(0.1); return new; end $$;
         create trigger slow_seat before insert on transport_allocation for each row execute function slow_seat();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    // The last seat: two seats, five desks.
    let bus = f.vehicle("Mini", "KA-09", 2).await;
    let route = f.route("North", "N1", json!({"vehicleId": bus})).await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    let replies = support::join_all(5, |i| f.seat(&route_id, &f.students[i], None)).await;
    let won = replies
        .iter()
        .filter(|r| r.status == StatusCode::CREATED)
        .count();
    let full = replies
        .iter()
        .filter(|r| r.status == StatusCode::CONFLICT)
        .count();
    assert_eq!(
        (won, full),
        (2, 3),
        "two seats, five desks: {:?}",
        replies
            .iter()
            .map(|r| r.body.to_string())
            .collect::<Vec<_>>()
    );
    assert!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .all(|r| said(r) == "Mini is full: all 2 seats are taken."),
        "the ones turned away are told the vehicle is full"
    );
    assert_eq!(
        f.world
            .count("select count(*) from transport_allocation")
            .await,
        2,
        "the vehicle is never over-full"
    );

    // The same rider asked for twice at once is seated once, and the rest are told so.
    let roomy = f.vehicle("Coach", "KA-10", 50).await;
    let wide = f.route("East", "E1", json!({"vehicleId": roomy})).await;
    let wide_id = wide["id"].as_str().unwrap().to_owned();
    let once = support::join_all(4, |_| f.seat(&wide_id, &f.students[5], None)).await;
    assert_eq!(
        once.iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1,
        "{:?}",
        once.iter().map(|r| r.body.to_string()).collect::<Vec<_>>()
    );
    assert!(
        once.iter()
            .filter(|r| r.status != StatusCode::CREATED)
            .all(|r| r.status == StatusCode::CONFLICT
                && said(r) == "They already have a seat on this route."),
        "{:?}",
        once.iter().map(|r| r.body.to_string()).collect::<Vec<_>>()
    );

    // Two desks adding the same plate at once: one vehicle, the other told it is taken.
    let twin = json!({"name": "Twin", "registrationNumber": "tw-1"});
    let plates = support::join_all(4, |_| w.post("/v1/transport/vehicles", &f.admin, &twin)).await;
    assert_eq!(
        plates
            .iter()
            .filter(|r| r.status == StatusCode::CREATED)
            .count(),
        1
    );
    assert!(
        plates
            .iter()
            .all(|r| r.status == StatusCode::CREATED || r.status == StatusCode::CONFLICT)
    );
    assert_eq!(
        f.world
            .count(
                "select count(*) from transport_vehicle where upper(registration_number) = 'TW-1'"
            )
            .await,
        1
    );

    // A vehicle losing a seat while the last one is being given: whichever goes first, the riders
    // never outnumber the seats.
    let tight = f.vehicle("Tight", "KA-11", 3).await;
    let narrow = f.route("West", "W1", json!({"vehicleId": tight})).await;
    let narrow_id = narrow["id"].as_str().unwrap().to_owned();
    f.seated(&narrow_id, &f.students[0], None).await;
    f.seated(&narrow_id, &f.students[1], None).await;
    let (tight_ref, narrow_ref) = (&tight, &narrow_id);
    let replies = support::join_all(2, |i| async move {
        if i == 0 {
            w.patch(
                &format!("/v1/transport/vehicles/{tight_ref}"),
                &f.admin,
                &json!({"capacity": 2}),
            )
            .await
        } else {
            f.seat(narrow_ref, &f.students[2], None).await
        }
    })
    .await;
    let riders = f
        .world
        .count(&format!(
            "select count(*) from transport_allocation where route_id = '{narrow_id}'"
        ))
        .await;
    let seats = f
        .world
        .count(&format!(
            "select capacity from transport_vehicle where id = '{tight}'"
        ))
        .await;
    assert!(
        riders <= seats,
        "{riders} riders on {seats} seats: {:?}",
        replies
            .iter()
            .map(|r| (r.status, r.body.to_string()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        replies
            .iter()
            .filter(|r| r.status == StatusCode::CONFLICT)
            .count(),
        1,
        "exactly one of the two had to give way"
    );
}

/// The rows each action takes first: while someone else has hold of the row, the action waits for
/// it, and carries on when it is let go.
async fn actions_take_the_vehicle_first(f: &Fx) {
    let w = &f.world;
    let bus = f.vehicle("Mini", "KA-09", 2).await;
    let route = f.route("North", "N1", json!({"vehicleId": bus})).await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    // Seating a rider takes hold of the vehicle, so two desks cannot both take its last seat.
    let seat = waits_for_row(
        f,
        "transport_vehicle",
        &bus,
        f.seat(&route_id, &f.students[0], None),
    )
    .await;
    assert_eq!(seat.status, StatusCode::CREATED, "{}", seat.body);
    // A change to the vehicle takes it too, so the seats cannot shrink under a rider being seated.
    let path = format!("/v1/transport/vehicles/{bus}");
    let changed = waits_for_row(
        f,
        "transport_vehicle",
        &bus,
        w.patch(&path, &f.admin, &json!({"capacity": 3})),
    )
    .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    // Marking a rider does not wait for the vehicle: the roll is not about seats.
    let mark = w
        .post(
            &format!("/v1/transport/routes/{route_id}/roster"),
            &f.admin,
            &json!({"studentId": f.students[0], "status": "boarded"}),
        )
        .await;
    assert_eq!(mark.status, StatusCode::OK);
}

/// The day is the school's: the roll of a trip is today at the school, not in UTC. A zone the
/// database does not know is read as UTC.
async fn the_day_is_the_schools(f: &Fx) {
    let w = &f.world;
    let route = f.route("North", "N1", json!({})).await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    f.seated(&route_id, &f.students[0], None).await;
    for (zone, read_as) in [
        ("Pacific/Auckland", "Pacific/Auckland"),
        ("America/Los_Angeles", "America/Los_Angeles"),
        ("Mars/Base", "UTC"),
    ] {
        sqlx::query("update workspace set timezone = $1 where id = $2")
            .bind(zone)
            .bind(A)
            .execute(&f.world.owner)
            .await
            .unwrap();
        let there: String = sqlx::query_scalar("select (now() at time zone $1)::date::text")
            .bind(read_as)
            .fetch_one(&f.world.owner)
            .await
            .unwrap();
        let roster = w
            .get(&format!("/v1/transport/routes/{route_id}/roster"), &f.admin)
            .await;
        assert_eq!(roster.body["day"], json!(there), "{zone}");
        let marked = w
            .post(
                &format!("/v1/transport/routes/{route_id}/roster"),
                &f.admin,
                &json!({"studentId": f.students[0], "status": "boarded"}),
            )
            .await;
        assert_eq!(marked.body["day"], json!(there), "{zone}");
        let stored: String = sqlx::query_scalar(
            "select day::text from transport_boarding order by updated_at desc limit 1",
        )
        .fetch_one(&f.world.owner)
        .await
        .unwrap();
        assert_eq!(stored, there, "{zone}");
        sqlx::query("delete from transport_boarding")
            .execute(&f.world.owner)
            .await
            .unwrap();
    }
}

async fn a_failure_keeps_nothing(f: &Fx) {
    let w = &f.world;
    let bus = f.vehicle("Bus 1", "KA-01", 30).await;
    let route = f
        .route(
            "North",
            "N1",
            json!({"vehicleId": bus, "stops": [{"name": "Gate", "pickupTime": "07:30"}]}),
        )
        .await;
    let route_id = route["id"].as_str().unwrap().to_owned();
    f.seated(&route_id, &f.students[0], route["stops"][0]["id"].as_str())
        .await;
    sqlx::raw_sql(
        "create function no_stops() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$;
         create trigger no_stops before insert on transport_stop for each row execute function no_stops();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    // A new route whose stops cannot be written is not half made.
    let failed = w
        .post(
            "/v1/transport/routes",
            &f.admin,
            &json!({"name": "East", "code": "E1", "stops": [{"name": "A"}]}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        !failed.body.to_string().contains("forced"),
        "the database's words never reach the caller"
    );
    assert_eq!(
        f.world.count("select count(*) from transport_route").await,
        1,
        "no route was left behind"
    );
    // A change whose new stops cannot be written changes nothing: not the route, not its stops.
    let failed = w
        .patch(
            &format!("/v1/transport/routes/{route_id}"),
            &f.admin,
            &json!({"name": "Renamed", "stops": [{"name": "New one"}]}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    let after = w.get("/v1/transport/routes", &f.admin).await;
    assert_eq!(after.body["routes"][0]["name"], "North");
    assert_eq!(after.body["routes"][0]["stops"][0]["name"], "Gate");
    assert_eq!(after.body["routes"][0]["studentCount"], 1);
    // A roll whose record cannot be written is not half marked.
    sqlx::raw_sql(
        "create function no_roll() returns trigger language plpgsql as $$ begin raise exception 'forced'; end $$;
         create trigger no_roll before insert on transport_boarding for each row execute function no_roll();",
    )
    .execute(&f.world.owner)
    .await
    .unwrap();
    let failed = w
        .post(
            &format!("/v1/transport/routes/{route_id}/roster"),
            &f.admin,
            &json!({"studentId": f.students[0], "status": "boarded"}),
        )
        .await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        f.world
            .count("select count(*) from transport_boarding")
            .await,
        0
    );
}

/// What a failed case said.
fn why(error: tokio::task::JoinError) -> String {
    match error.try_into_panic() {
        Ok(panic) => panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_else(|| "a panic".to_owned()),
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn transport_end_to_end() {
    let server = std::sync::Arc::new(
        TempPostgres::start()
            .await
            .expect("a private PostgreSQL (set SLATEPENCIL_PG_BIN)"),
    );
    let mut failures = Vec::new();
    // Each case runs on its own task and its own database, so one failing does not hide the rest.
    macro_rules! case {
        ($name:path) => {{
            let server = server.clone();
            let run = tokio::task::spawn_local(async move {
                let f = fixture(&server).await;
                $name(&f).await;
            });
            if let Err(error) = run.await {
                failures.push(format!("{}: {}", stringify!($name), why(error)));
            }
        }};
    }
    tokio::task::LocalSet::new()
        .run_until(async {
            case!(who_may_do_what);
            case!(the_fleet);
            case!(roads_and_stops);
            case!(seats);
            case!(the_roll_of_a_trip);
            case!(another_institution);
            case!(races);
            case!(actions_take_the_vehicle_first);
            case!(the_day_is_the_schools);
            case!(a_failure_keeps_nothing);
        })
        .await;
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
