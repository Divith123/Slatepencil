//! "the security log" of the legacy spec.

use http::StatusCode;
use serde_json::json;

use super::Fx;

pub(crate) async fn the_security_log(f: &Fx) {
    let w = &f.world;
    // "records each thing the gate does, in order, newest first"
    let day = f.day(0).await;
    let visit = f.walk_in("Log Visitor", json!({"badgeNo": "L1"})).await;
    w.post(
        &format!(
            "/v1/gate/visits/{}/leave",
            visit.body["id"].as_str().unwrap()
        ),
        &f.officer,
        &json!({}),
    )
    .await;
    let issued = f
        .plan(
            &day,
            json!({"visitorName": "Passed Visitor", "purpose": "Tour"}),
        )
        .await;
    f.arrive(issued["pass"].as_str().unwrap(), json!({})).await;
    let log = f.log("").await;
    let kinds: Vec<&str> = log["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["pass.used", "pass.issued", "visit.out", "visit.in"]);
    assert_eq!(log["total"], 4);
    assert!(
        log["events"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["actorName"] == "Person officer" || e["actorName"] == "Person desk")
    );
    assert_eq!(
        f.log("kind=visit.in").await["events"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let paged = f.log("limit=2&offset=1").await;
    let kinds: Vec<&str> = paged["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["pass.issued", "visit.out"]);
    assert_eq!(paged["total"], 4);
    let line = &log["events"][3];
    assert_eq!(line["summary"], "Log Visitor came in, badge L1.");
    assert!(line["at"].as_str().unwrap().ends_with('Z'));
    assert!(line["id"].is_string());
    assert_eq!(
        log["events"][2]["summary"],
        "Log Visitor went out, badge L1 handed back."
    );
    let tail = issued["pass"].as_str().unwrap();
    assert!(
        log["events"][1]["summary"]
            .as_str()
            .unwrap()
            .starts_with("A pass for Passed Visitor on "),
        "{}",
        log["events"][1]["summary"]
    );
    assert!(
        log["events"][1]["summary"]
            .as_str()
            .unwrap()
            .ends_with(&format!(", ending {}.", &tail[10..]))
    );
    assert_eq!(
        log["events"][0]["summary"],
        "Passed Visitor came in with a pass to see Principal."
    );
    // "never holds a pass": the log names the end of a pass and nothing more of it.
    let bare = tail.replace('-', "");
    assert!(!log.to_string().contains(&bare));
    // A line keeps the child it is about.
    let child = f.child("Vani", "Nair", None).await;
    f.permit(json!({"studentId": child, "effect": "allow", "personName": "Parent P"}))
        .await;
    f.handover(json!({"studentId": child, "name": "Parent P", "idChecked": true}))
        .await;
    let said: String = f.log("limit=100").await["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["summary"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>()
        .join(" ");
    // "says nothing of a child's grades, fees or health"
    for word in ["fee", "grade", "mark", "health", "medical", "allerg"] {
        assert!(
            !said
                .to_lowercase()
                .split(|c: char| !c.is_alphabetic())
                .any(|w| w.starts_with(word)),
            "{word}"
        );
    }
    assert!(said.contains("Vani Nair was handed to Parent P"), "{said}");
    let stored: i64 = f
        .world
        .count(&format!(
            "select count(*) from gate_event where student_id = '{child}'"
        ))
        .await;
    assert_eq!(stored, 2, "the permission and the handover name the child");
    // "is kept when the child or the visit it describes is gone"
    sqlx::query("delete from student where id = $1")
        .bind(&child)
        .execute(&f.world.owner)
        .await
        .unwrap();
    assert_eq!(
        f.log("kind=permission.added").await["events"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        f.world
            .count("select count(*) from gate_pickup_permission")
            .await,
        0
    );
    // Only the kinds the gate writes can be asked for, and the log is paged within its bounds.
    for query in ["kind=made.up", "limit=0", "limit=2.5", "offset=-1"] {
        assert_eq!(
            w.get(&format!("/v1/gate/log?{query}"), &f.officer)
                .await
                .status,
            StatusCode::BAD_REQUEST,
            "{query}"
        );
    }
    let wide = w.get("/v1/gate/log?limit=500", &f.officer).await;
    assert_eq!(
        wide.status,
        StatusCode::BAD_REQUEST,
        "the page may not be larger than the pipe allows"
    );
    let capped = w.get("/v1/gate/log?limit=200", &f.officer).await;
    assert_eq!(capped.status, StatusCode::OK, "{}", capped.body);
    assert!(capped.body["events"].as_array().unwrap().len() <= 100);
    // Nothing edits or deletes a line: there is no route for it.
    for method in ["PUT", "PATCH", "DELETE"] {
        let reply = w
            .call(method, "/v1/gate/log", Some(&f.admin), &[], None)
            .await;
        assert!(
            reply.status == StatusCode::METHOD_NOT_ALLOWED || reply.status == StatusCode::NOT_FOUND,
            "{method}: {}",
            reply.status
        );
    }
}
