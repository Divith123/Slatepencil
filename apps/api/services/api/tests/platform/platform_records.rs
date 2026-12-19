//! Notes, tasks, meetings, files and the timeline on a record, end to end: the real router and SQL
//! on a private PostgreSQL, as the unprivileged role, with the row-level security parts applied.
//! Each case repeats something the legacy `records` module promises.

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
use io_kit::{Raw, Rig};
use persistence::testing::TempPostgres;
use serde_json::{Value, json};

const A: &str = "w-recordsa";
const B: &str = "w-recordsb";
const PDF: &[u8] = b"%PDF-1.4 a pretend document";

struct Fx {
    kit: Rig,
    owner: String,
    admin: String,
    admin_member: String,
    front: String,
    front_member: String,
    teacher: String,
    teacher_member: String,
    gate: String,
    gate_member: String,
    guardian: String,
    owner_b: String,
    student: String,
    staff: String,
    applicant: String,
    student_b: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let kit = Rig::new(server).await;
    let w = &kit.world;
    let (founder, owner) = w.person("owner-a").await;
    w.workspace(A, &founder).await;
    w.member(A, &founder, "owner").await;
    let (founder_b, owner_b) = w.person("owner-b").await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    let (admin_member, admin) = w.staff_member(A, "admin", "admin").await;
    let (front_member, front) = w.staff_member(A, "front", "front-desk").await;
    let (teacher_member, teacher) = w.staff_member(A, "teacher", "teacher").await;
    let (gate_member, gate) = w.staff_member(A, "gate", "gate").await;
    let (_, guardian) = w.staff_member(A, "guardian", "guardian").await;
    let student = w.student(A, 1).await;
    let student_b = w.student(B, 2).await;
    let staff = "00000000-0000-4000-8000-0000000000aa".to_owned();
    sqlx::query("insert into staff_member (id, workspace_id, first_name, last_name) values ($1, $2, 'Meera', 'Das')")
        .bind(&staff)
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    let applicant = "00000000-0000-4000-8000-0000000000bb".to_owned();
    sqlx::query("insert into applicant (id, workspace_id, first_name, last_name) values ($1, $2, 'Ravi', 'Rao')")
        .bind(&applicant)
        .bind(A)
        .execute(&w.owner)
        .await
        .unwrap();
    Fx {
        kit,
        owner,
        admin,
        admin_member,
        front,
        front_member,
        teacher,
        teacher_member,
        gate,
        gate_member,
        guardian,
        owner_b,
        student,
        staff,
        applicant,
        student_b,
    }
}

fn path(f: &Fx, tail: &str) -> String {
    format!("/v1/records/students/{}/{tail}", f.student)
}

async fn who_may_reach_what(f: &Fx) {
    let k = &f.kit;
    let notes = path(f, "notes");
    // Signed out.
    let signed_out = k.call_as(None, "GET", &notes, None).await;
    assert_eq!(signed_out.status, StatusCode::UNAUTHORIZED);
    // A tab that shows another institution than the account works in is refused, as is a person
    // with no institution at all.
    let stale = k.in_tab("GET", &notes, &f.admin, B).await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::CONFLICT, "workspace-changed".into())
    );
    let (_, loner) = k.world.person("loner").await;
    assert_eq!(k.get(&notes, &loner).await.status, StatusCode::NOT_FOUND);
    // A kind with no activity, and a record that is not there.
    let odd_kind = k
        .get(
            &format!("/v1/records/parents/{}/notes", f.student),
            &f.admin,
        )
        .await;
    assert_eq!(
        (odd_kind.status, odd_kind.detail()),
        (
            StatusCode::NOT_FOUND,
            "That kind of record has no activity.".into()
        )
    );
    let absent = k.get("/v1/records/students/nope/notes", &f.admin).await;
    assert_eq!(
        (absent.status, absent.detail()),
        (StatusCode::NOT_FOUND, "That record was not found.".into())
    );
    // Another institution's student is not found, never forbidden, for reading and for writing.
    let theirs = format!("/v1/records/students/{}/notes", f.student_b);
    assert_eq!(k.get(&theirs, &f.admin).await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        k.post(&theirs, &f.admin, &json!({"body": "x"}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    // Reading and changing are different permissions, and each kind has its own.
    assert_eq!(k.get(&notes, &f.teacher).await.status, StatusCode::OK);
    let refused = k.post(&notes, &f.teacher, &json!({"body": "x"})).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::FORBIDDEN, "forbidden".into())
    );
    assert_eq!(k.get(&notes, &f.gate).await.status, StatusCode::FORBIDDEN);
    assert_eq!(
        k.get(&notes, &f.guardian).await.status,
        StatusCode::FORBIDDEN
    );
    let staff_notes = format!("/v1/records/staff/{}/notes", f.staff);
    assert_eq!(k.get(&staff_notes, &f.front).await.status, StatusCode::OK);
    assert_eq!(
        k.post(&staff_notes, &f.front, &json!({"body": "x"}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        k.post(&staff_notes, &f.admin, &json!({"body": "x"}))
            .await
            .status,
        StatusCode::CREATED
    );
    let applicant_notes = format!("/v1/records/applicants/{}/notes", f.applicant);
    assert_eq!(
        k.post(&applicant_notes, &f.front, &json!({"body": "x"}))
            .await
            .status,
        StatusCode::CREATED
    );
    assert_eq!(
        k.get(&applicant_notes, &f.teacher).await.status,
        StatusCode::FORBIDDEN
    );
}

async fn notes(f: &Fx) {
    let k = &f.kit;
    let url = path(f, "notes");
    let empty = k
        .post(&url, &f.front, &json!({"title": "  ", "body": "\n"}))
        .await;
    assert_eq!(
        (empty.status, empty.detail()),
        (
            StatusCode::BAD_REQUEST,
            "Write something in the note.".into()
        )
    );
    let long = k
        .post(&url, &f.front, &json!({"title": "x".repeat(121)}))
        .await;
    assert_eq!(
        long.detail(),
        "title must be shorter than or equal to 120 characters"
    );
    let made = k
        .post(
            &url,
            &f.front,
            &json!({"title": "  Parent   call {x} ", "body": "a  \n\n\n\nb "}),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    let note = made.json()["note"].clone();
    assert_eq!(
        (
            note["title"].as_str(),
            note["body"].as_str(),
            note["canManage"].as_bool()
        ),
        (Some("Parent call {x}"), Some("a\n\nb"), Some(true))
    );
    let id = note["id"].as_str().unwrap().to_owned();
    let other = k
        .post(&url, &f.admin, &json!({"body": "second"}))
        .await
        .json()["note"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    // Newest first, and who may manage which.
    let seen_by_front = k.get(&url, &f.front).await.json();
    let list = seen_by_front["notes"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(
        (list[0]["id"].as_str(), list[0]["canManage"].as_bool()),
        (Some(other.as_str()), Some(false))
    );
    assert_eq!(
        (list[1]["id"].as_str(), list[1]["canManage"].as_bool()),
        (Some(id.as_str()), Some(true))
    );
    // The administrator may manage both; a colleague who may edit but did not write it, may not.
    let seen_by_admin = k.get(&url, &f.admin).await.json();
    assert!(
        seen_by_admin["notes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["canManage"] == true)
    );
    let theirs = format!("{url}/{other}");
    let denied = k
        .patch(&theirs, &f.front, &json!({"body": "mine now"}))
        .await;
    assert_eq!(
        (denied.status, denied.detail()),
        (
            StatusCode::FORBIDDEN,
            "Only the person who added this, or an administrator, can change it.".into()
        )
    );
    assert_eq!(
        k.delete(&theirs, &f.front).await.status,
        StatusCode::FORBIDDEN
    );
    // What a change leaves out is kept; clearing both is refused.
    let mine = format!("{url}/{id}");
    let changed = k.patch(&mine, &f.front, &json!({"body": "new text"})).await;
    assert_eq!(
        (
            changed.json()["note"]["title"].as_str(),
            changed.json()["note"]["body"].as_str()
        ),
        (Some("Parent call {x}"), Some("new text"))
    );
    let blank = k
        .patch(&mine, &f.front, &json!({"title": "", "body": ""}))
        .await;
    assert_eq!(blank.detail(), "Write something in the note.");
    assert_eq!(
        k.patch(&format!("{url}/{}", "0".repeat(8)), &f.front, &json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(k.delete(&mine, &f.admin).await.status, StatusCode::OK);
    assert_eq!(
        k.delete(&mine, &f.admin).await.status,
        StatusCode::NOT_FOUND
    );
    // The timeline holds what happened, as templates with braces kept literal.
    let line = f
        .kit
        .world
        .count(&format!("select count(*) from record_activity where target_id = '{}' and kind = 'note.created' and summary = 'added the note “Parent call {{{{x}}}}”'", f.student))
        .await;
    assert_eq!(line, 1);
}

async fn tasks(f: &Fx) {
    let k = &f.kit;
    let url = path(f, "tasks");
    assert_eq!(
        k.post(&url, &f.front, &json!({})).await.detail(),
        "Give the task a title."
    );
    assert_eq!(
        k.post(&url, &f.front, &json!({"title": "x", "status": "later"}))
            .await
            .detail(),
        "A task is to do, in progress or done."
    );
    assert_eq!(
        k.post(
            &url,
            &f.front,
            &json!({"title": "x", "dueOn": "2026-02-30"})
        )
        .await
        .detail(),
        "Choose a due date."
    );
    let nobody = k
        .post(
            &url,
            &f.front,
            &json!({"title": "x", "assigneeId": "m-none"}),
        )
        .await;
    assert_eq!(
        (nobody.status, nobody.detail()),
        (
            StatusCode::NOT_FOUND,
            "That person is not on your team.".into()
        )
    );
    let parent = f
        .kit
        .world
        .count("select 1 from workspace_member where role = 'guardian' limit 1")
        .await;
    assert_eq!(parent, 1);
    let parent_id: String =
        sqlx::query_scalar("select id from workspace_member where role = 'guardian' limit 1")
            .fetch_one(&f.kit.world.owner)
            .await
            .unwrap();
    assert_eq!(
        k.post(
            &url,
            &f.front,
            &json!({"title": "x", "assigneeId": parent_id})
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    let past = k
        .post(&url, &f.front, &json!({"title": "Collect form", "dueOn": "2020-01-05", "assigneeId": f.teacher_member}))
        .await;
    assert_eq!(past.status, StatusCode::CREATED);
    let past_task = past.json()["task"].clone();
    assert_eq!(
        (
            past_task["overdue"].as_bool(),
            past_task["assigneeName"].as_str(),
            past_task["status"].as_str()
        ),
        (Some(true), Some("Person teacher"), Some("todo"))
    );
    let undated = k
        .post(&url, &f.front, &json!({"title": "Call back"}))
        .await
        .json()["task"]
        .clone();
    let soon = k
        .post(
            &url,
            &f.front,
            &json!({"title": "Soon", "dueOn": "2099-01-01", "assigneeId": f.teacher_member}),
        )
        .await
        .json()["task"]
        .clone();
    let finished = k
        .post(
            &url,
            &f.front,
            &json!({"title": "Finished", "status": "done"}),
        )
        .await
        .json()["task"]
        .clone();
    assert!(finished["completedAt"].is_string());
    // Open work first by due day (undated last), finished work after.
    let titles: Vec<String> = k.get(&url, &f.teacher).await.json()["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(titles, ["Collect form", "Soon", "Call back", "Finished"]);
    // Anyone who may edit the record can tick it off or hand it on; rewriting it is the author's.
    let by_admin = format!("{url}/{}", undated["id"].as_str().unwrap());
    let ticked = k
        .patch(&by_admin, &f.admin, &json!({"status": "done"}))
        .await;
    assert_eq!(
        (
            ticked.status,
            ticked.json()["task"]["completedAt"].is_string()
        ),
        (StatusCode::OK, true)
    );
    let handed = k
        .patch(&by_admin, &f.admin, &json!({"assigneeId": f.admin_member}))
        .await;
    assert_eq!(
        handed.json()["task"]["assigneeId"].as_str(),
        Some(f.admin_member.as_str())
    );
    let soon_url = format!("{url}/{}", soon["id"].as_str().unwrap());
    let rewrite = k
        .patch(&soon_url, &f.admin, &json!({"title": "Soon, sooner"}))
        .await;
    assert_eq!(
        rewrite.status,
        StatusCode::OK,
        "an administrator may rewrite"
    );
    let mine = format!("{url}/{}", past_task["id"].as_str().unwrap());
    assert_eq!(
        k.patch(&mine, &f.admin, &json!({"dueOn": null}))
            .await
            .status,
        StatusCode::OK
    );
    let done_again = k.patch(&mine, &f.front, &json!({"status": "done"})).await;
    assert_eq!(done_again.status, StatusCode::OK);
    let reopen = k.patch(&mine, &f.front, &json!({"status": "todo"})).await;
    assert!(reopen.json()["task"]["completedAt"].is_null());
    // Finishing logs once, not on every save.
    k.patch(&mine, &f.front, &json!({"status": "done"})).await;
    k.patch(&mine, &f.front, &json!({"status": "done"})).await;
    let completed = f
        .kit
        .world
        .count("select count(*) from record_activity where kind = 'task.completed'")
        .await;
    assert_eq!(
        completed, 3,
        "three tasks were ticked off, one of them twice (after being reopened)"
    );
    // What the signed-in person has to do, wherever it was made.
    let mine_list = k.get("/v1/tasks", &f.teacher).await.json();
    let open: Vec<&str> = mine_list["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect();
    assert_eq!(open, ["Soon, sooner"]);
    assert_eq!(mine_list["tasks"][0]["recordName"], "Asha Student1");
    assert_eq!(mine_list["tasks"][0]["canEdit"], false);
    assert_eq!(mine_list["today"].as_str().unwrap().len(), 10);
    assert_eq!(k.get("/v1/tasks", &f.gate).await.json()["tasks"], json!([]));
    assert_eq!(
        k.get("/v1/tasks", &f.guardian).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        k.delete(&mine, &f.teacher).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(k.delete(&mine, &f.front).await.status, StatusCode::OK);
}

async fn meetings(f: &Fx) {
    let k = &f.kit;
    let url = path(f, "meetings");
    let need = |body: Value| {
        let (k, url, cookie) = (k, url.clone(), f.front.clone());
        async move { k.post(&url, &cookie, &body).await }
    };
    assert_eq!(need(json!({})).await.detail(), "Give the meeting a title.");
    assert_eq!(
        need(json!({"title": "PTA"})).await.detail(),
        "Choose the day of the meeting."
    );
    assert_eq!(
        need(json!({"title": "PTA", "heldOn": "2099-05-01"}))
            .await
            .detail(),
        "Enter when the meeting starts, like 10:30."
    );
    assert_eq!(
        need(json!({"title": "PTA", "heldOn": "2099-05-01", "startTime": "9:00"}))
            .await
            .detail(),
        "Enter when the meeting ends, like 11:15."
    );
    assert_eq!(
        need(
            json!({"title": "PTA", "heldOn": "2099-05-01", "startTime": "9:00", "endTime": "09:00"})
        )
        .await
        .detail(),
        "The meeting must end after it starts."
    );
    assert_eq!(need(json!({"title": "PTA", "heldOn": "2099-05-01", "startTime": "9:00", "endTime": "10:00", "attendees": "x"})).await.detail(), "Invite at most 20 people.");
    let upcoming = need(
        json!({"title": "PTA", "heldOn": "2099-05-01", "startTime": "9:00", "endTime": "10:00",
        "attendees": [{"name": "  Asha  Rao ", "role": "Mother"}, {"name": ""}, {"role": "x"}]}),
    )
    .await;
    assert_eq!(upcoming.status, StatusCode::CREATED);
    let meeting = upcoming.json()["meeting"].clone();
    assert_eq!(
        (
            meeting["startTime"].as_str(),
            meeting["phase"].as_str(),
            meeting["status"].as_str()
        ),
        (Some("09:00"), Some("upcoming"), Some("scheduled"))
    );
    assert_eq!(
        meeting["attendees"],
        json!([{"name": "Asha Rao", "role": "Mother"}])
    );
    let earlier = need(json!({"title": "Earlier", "heldOn": "2020-05-01", "startTime": "9:00", "endTime": "10:00"})).await.json()["meeting"].clone();
    assert_eq!(earlier["phase"], "past");
    need(
        json!({"title": "Sooner", "heldOn": "2098-01-01", "startTime": "9:00", "endTime": "10:00"}),
    )
    .await;
    let order: Vec<String> = k.get(&url, &f.teacher).await.json()["meetings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["title"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        order,
        ["Sooner", "PTA", "Earlier"],
        "upcoming soonest first, then past"
    );
    // A change checks the hours against the ones the meeting has.
    let mine = format!("{url}/{}", meeting["id"].as_str().unwrap());
    let bad = k.patch(&mine, &f.front, &json!({"endTime": "08:00"})).await;
    assert_eq!(bad.detail(), "The meeting must end after it starts.");
    let held = k
        .patch(&mine, &f.front, &json!({"status": "completed"}))
        .await;
    assert_eq!(
        (
            held.json()["meeting"]["status"].as_str(),
            held.json()["meeting"]["phase"].as_str()
        ),
        (Some("completed"), Some("past"))
    );
    let cancelled = k
        .patch(
            &mine,
            &f.front,
            &json!({"status": "cancelled", "notes": "Rain"}),
        )
        .await;
    assert_eq!(cancelled.json()["meeting"]["notes"], "Rain");
    assert_eq!(
        k.patch(&mine, &f.front, &json!({"status": "scheduled"}))
            .await
            .json()["meeting"]["phase"],
        "upcoming"
    );
    assert_eq!(
        k.patch(&mine, &f.teacher, &json!({"notes": "x"}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    let kinds: Vec<String> = sqlx::query_scalar("select kind from record_activity where target_id = $1 and kind like 'meeting.%' order by created_at, id")
        .bind(&f.student)
        .fetch_all(&f.kit.world.owner)
        .await
        .unwrap();
    assert_eq!(
        &kinds[3..],
        [
            "meeting.completed",
            "meeting.cancelled",
            "meeting.scheduled"
        ]
    );
    let summaries: Vec<String> = sqlx::query_scalar("select summary from record_activity where target_id = $1 and kind in ('meeting.completed', 'meeting.cancelled') order by created_at")
        .bind(&f.student)
        .fetch_all(&f.kit.world.owner)
        .await
        .unwrap();
    assert_eq!(
        summaries,
        [
            "marked the meeting “PTA” as held",
            "cancelled the meeting “PTA”"
        ]
    );
    assert_eq!(k.delete(&mine, &f.front).await.status, StatusCode::OK);
    assert_eq!(
        k.delete(&mine, &f.front).await.status,
        StatusCode::NOT_FOUND
    );
}

async fn files(f: &Fx) {
    let k = &f.kit;
    let url = path(f, "files");
    let octet = "application/octet-stream";
    // Without storage set up nothing is kept.
    let bare = k
        .raw(
            &k.bare(),
            "POST",
            &format!("{url}?name=a.pdf"),
            Some(&f.front),
            &[("content-type", octet)],
            PDF.to_vec(),
        )
        .await;
    assert_eq!(
        (bare.status, bare.detail()),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "File storage is not set up on this server.".into()
        )
    );
    let json_body = k
        .post(&format!("{url}?name=a.pdf"), &f.front, &json!({"a": 1}))
        .await;
    assert_eq!(json_body.detail(), "Send the file itself as the body.");
    assert_eq!(
        k.upload(&url, &f.front, octet, PDF).await.detail(),
        "The file needs a name."
    );
    let exe = k
        .upload(&format!("{url}?name=run.exe"), &f.front, octet, b"MZ")
        .await;
    assert!(
        exe.detail()
            .starts_with("Files of that kind cannot be kept here. Use PDF, PNG")
    );
    assert_eq!(
        k.upload(
            &format!("{url}?name=fake.pdf"),
            &f.front,
            octet,
            b"MZ\x90\0"
        )
        .await
        .detail(),
        "That file is not what its name says it is."
    );
    assert_eq!(
        k.upload(&format!("{url}?name=a.pdf"), &f.front, octet, b"")
            .await
            .detail(),
        "That file is empty."
    );
    assert_eq!(
        k.upload(&format!("{url}?name=a.pdf"), &f.teacher, octet, PDF)
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(k.store.keys().len(), 0, "nothing was kept by a refusal");

    let made = k
        .upload(
            &format!("{url}?name=..%2F..%2FBirth%20certificate.pdf"),
            &f.front,
            octet,
            PDF,
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED);
    let file = made.json()["file"].clone();
    assert_eq!(
        (
            file["name"].as_str(),
            file["contentType"].as_str(),
            file["size"].as_i64()
        ),
        (
            Some("Birth certificate.pdf"),
            Some("application/pdf"),
            Some(i64::try_from(PDF.len()).unwrap())
        )
    );
    let keys = k.store.keys();
    assert_eq!(keys.len(), 1);
    assert!(
        keys[0].starts_with(&format!("workspaces/{A}/records/student/{}/", f.student))
            && keys[0].ends_with("-Birth_certificate.pdf"),
        "{keys:?}"
    );
    // The key is never in what is returned.
    assert!(!made.text().contains("workspaces/"));
    let id = file["id"].as_str().unwrap();
    let down = k.get(&format!("{url}/{id}/download"), &f.teacher).await;
    assert_eq!(down.status, StatusCode::OK);
    assert_eq!(down.bytes, PDF);
    let h = |n: &str| down.headers.get(n).map(|v| v.to_str().unwrap().to_owned());
    assert_eq!(h("content-type").as_deref(), Some("application/pdf"));
    assert_eq!(
        h("content-disposition").as_deref(),
        Some(
            "attachment; filename=\"Birth certificate.pdf\"; filename*=UTF-8''Birth%20certificate.pdf"
        )
    );
    assert!(h("cache-control").unwrap().contains("no-store"));
    assert_eq!(h("x-content-type-options").as_deref(), Some("nosniff"));
    // Never to someone who may not read the record, nor from another institution.
    assert_eq!(
        k.get(&format!("{url}/{id}/download"), &f.gate).await.status,
        StatusCode::FORBIDDEN
    );
    let theirs = format!("/v1/records/students/{}/files/{id}/download", f.student_b);
    assert_eq!(
        k.get(&theirs, &f.owner_b).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        k.get(
            &format!("/v1/records/students/{}/files/{id}/download", f.student),
            &f.owner_b
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    // Whoever may delete such records may remove it; the bytes go with it.
    assert_eq!(
        k.delete(&format!("{url}/{id}"), &f.teacher).await.status,
        StatusCode::FORBIDDEN
    );
    // The bytes vanished from the bucket: the row is still there, the answer is 410.
    f.kit.store.delete_for_test(&keys);
    let gone = k.get(&format!("{url}/{id}/download"), &f.admin).await;
    assert_eq!(
        (gone.status, gone.detail()),
        (
            StatusCode::GONE,
            "That file is no longer in storage.".into()
        )
    );
    let again = k
        .upload(&format!("{url}?name=b.pdf"), &f.front, octet, PDF)
        .await
        .json()["file"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        k.delete(&format!("{url}/{again}"), &f.admin).await.status,
        StatusCode::OK
    );
    assert_eq!(k.store.keys().len(), 0);
    // A store that refuses leaves no row and no timeline entry.
    k.store.refuse_puts(true);
    let before = f.kit.world.count("select count(*) from record_file").await;
    assert_eq!(
        k.upload(&format!("{url}?name=c.pdf"), &f.front, octet, PDF)
            .await
            .status,
        StatusCode::INTERNAL_SERVER_ERROR
    );
    assert_eq!(
        f.kit.world.count("select count(*) from record_file").await,
        before
    );
    k.store.refuse_puts(false);
}

async fn timeline_and_summary(f: &Fx) {
    let k = &f.kit;
    for n in 0..4 {
        k.post(
            &path(f, "notes"),
            &f.front,
            &json!({"title": format!("n{n}")}),
        )
        .await;
    }
    k.post(&path(f, "tasks"), &f.front, &json!({"title": "open"}))
        .await;
    k.post(
        &path(f, "tasks"),
        &f.front,
        &json!({"title": "done", "status": "done"}),
    )
    .await;
    k.post(
        &path(f, "meetings"),
        &f.front,
        &json!({"title": "later", "heldOn": "2099-01-01", "startTime": "9:00", "endTime": "10:00"}),
    )
    .await;
    k.post(
        &path(f, "meetings"),
        &f.front,
        &json!({"title": "old", "heldOn": "2020-01-01", "startTime": "9:00", "endTime": "10:00"}),
    )
    .await;
    k.upload(
        &path(f, "files?name=a.pdf"),
        &f.front,
        "application/octet-stream",
        PDF,
    )
    .await;
    let summary = k.get(&path(f, "summary"), &f.teacher).await.json();
    assert_eq!(
        summary,
        json!({"notes": 4, "openTasks": 1, "files": 1, "upcomingMeetings": 1})
    );
    let page = k.get(&path(f, "timeline?limit=3"), &f.teacher).await.json();
    let entries = page["activity"].as_array().unwrap();
    assert_eq!((entries.len(), page["hasMore"].as_bool()), (3, Some(true)));
    assert_eq!(entries[0]["kind"], "file.uploaded");
    assert_eq!(entries[0]["actorName"], "Person front");
    let before = entries[2]["createdAt"].as_str().unwrap();
    assert!(before.ends_with('Z') && before.len() == 24, "{before}");
    let next = k
        .get(
            &path(f, &format!("timeline?limit=100&before={before}")),
            &f.teacher,
        )
        .await
        .json();
    assert_eq!(next["hasMore"], false);
    assert!(next["activity"].as_array().unwrap().len() >= 5);
    assert_eq!(
        k.get(&path(f, "timeline?limit=0"), &f.teacher)
            .await
            .detail(),
        "limit must not be less than 1"
    );
    // A moment that cannot be read limits nothing; one in the far past leaves nothing, one in the
    // future everything.
    let all = k
        .get(&path(f, "timeline?limit=100"), &f.teacher)
        .await
        .json();
    for (before, kept) in [
        ("not-a-date", true),
        ("", true),
        ("2099-01-01", true),
        ("2000-01-01", false),
    ] {
        let page = k
            .get(
                &path(f, &format!("timeline?limit=100&before={before}")),
                &f.teacher,
            )
            .await
            .json();
        assert_eq!(page == all, kept, "before={before}");
    }
    // Text a person typed is kept as typed, braces and all, and said back the same.
    k.post(&path(f, "notes"), &f.front, &json!({"title": "Braces {x}"}))
        .await;
    let said = k.get(&path(f, "timeline?limit=1"), &f.teacher).await.json();
    assert_eq!(
        said["activity"][0]["summary"],
        "added the note “Braces {x}”"
    );
    // A new institution kind reads old lines in new words: the template is said as it is read.
    sqlx::query("insert into record_activity (id, workspace_id, target_type, target_id, kind, summary, details, actor_name) values ('00000000-0000-4000-8000-0000000000c1', $1, 'student', $2, 'student.updated', 'changed the {group} of the {person}', '{\"changes\": [{\"label\": \"{Group}\", \"from\": \"{x}\"}]}', 'Someone')")
        .bind(A)
        .bind(&f.student)
        .execute(&f.kit.world.owner)
        .await
        .unwrap();
    let said = k.get(&path(f, "timeline?limit=1"), &f.teacher).await.json();
    assert_eq!(
        said["activity"][0]["summary"],
        "changed the class of the student"
    );
    assert_eq!(
        said["activity"][0]["details"]["changes"][0]["label"],
        "Class"
    );
}

async fn a_failed_timeline_write_undoes_the_change(f: &Fx) {
    let w = &f.kit.world;
    sqlx::raw_sql(
        "create function refuse_activity() returns trigger language plpgsql as $$ begin raise exception 'no timeline today'; end $$;
         create trigger refuse_activity before insert on record_activity for each row execute function refuse_activity();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let url = path(f, "notes");
    let failed = f.kit.post(&url, &f.front, &json!({"body": "x"})).await;
    assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!failed.text().contains("no timeline today"));
    assert_eq!(w.count("select count(*) from record_note").await, 0);
    let upload = f
        .kit
        .upload(
            &path(f, "files?name=a.pdf"),
            &f.front,
            "application/octet-stream",
            PDF,
        )
        .await;
    assert_eq!(upload.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        (
            w.count("select count(*) from record_file").await,
            f.kit.store.keys().len()
        ),
        (0, 0),
        "the stored bytes are taken back"
    );
}

async fn the_application_isolates_on_its_own(f: &Fx) {
    f.kit
        .post(&path(f, "notes"), &f.admin, &json!({"body": "secret"}))
        .await;
    let unprotected = f.kit.world.without_rls();
    let router = unprotected.router.clone();
    let theirs = f
        .kit
        .raw(
            &router,
            "GET",
            &path(f, "notes"),
            Some(&f.owner_b),
            &[],
            Vec::new(),
        )
        .await;
    assert_eq!(theirs.status, StatusCode::NOT_FOUND);
    let write = f
        .kit
        .raw(
            &router,
            "POST",
            &path(f, "notes"),
            Some(&f.owner_b),
            &[("content-type", "application/json")],
            br#"{"body":"x"}"#.to_vec(),
        )
        .await;
    assert_eq!(write.status, StatusCode::NOT_FOUND);
    assert!(!theirs.text().contains("secret"));
    assert_eq!(
        f.kit.world.count("select count(*) from record_note").await,
        1
    );
    let _ = (&f.owner, &f.front_member, &f.staff);
}

/// A note, a task, a meeting and a file on the student, as the front desk; returns their ids.
async fn something_of_each(f: &Fx) -> (String, String, String, String) {
    let k = &f.kit;
    let note = k
        .post(&path(f, "notes"), &f.front, &json!({"body": "secret note"}))
        .await
        .json()["note"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let task = k
        .post(
            &path(f, "tasks"),
            &f.front,
            &json!({"title": "secret task", "assigneeId": f.teacher_member}),
        )
        .await
        .json()["task"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let meeting = k
        .post(
            &path(f, "meetings"),
            &f.front,
            &json!({"title": "secret meeting", "heldOn": "2099-01-01", "startTime": "9:00", "endTime": "10:00"}),
        )
        .await
        .json()["meeting"]["id"].as_str().unwrap().to_owned();
    let file = k
        .upload(
            &path(f, "files?name=secret.pdf"),
            &f.front,
            "application/octet-stream",
            PDF,
        )
        .await
        .json()["file"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    (note, task, meeting, file)
}

/// Every route that names one thing on a record, as (method, tail, body).
fn routes_of(ids: &(String, String, String, String)) -> Vec<(&'static str, String, Option<Value>)> {
    let (note, task, meeting, file) = ids;
    vec![
        ("GET", "notes".into(), None),
        ("POST", "notes".into(), Some(json!({"body": "x"}))),
        ("PATCH", format!("notes/{note}"), Some(json!({"body": "x"}))),
        ("DELETE", format!("notes/{note}"), None),
        ("GET", "tasks".into(), None),
        ("POST", "tasks".into(), Some(json!({"title": "x"}))),
        (
            "PATCH",
            format!("tasks/{task}"),
            Some(json!({"status": "done"})),
        ),
        ("DELETE", format!("tasks/{task}"), None),
        ("GET", "meetings".into(), None),
        (
            "POST",
            "meetings".into(),
            Some(
                json!({"title": "x", "heldOn": "2099-01-01", "startTime": "9:00", "endTime": "10:00"}),
            ),
        ),
        (
            "PATCH",
            format!("meetings/{meeting}"),
            Some(json!({"status": "completed"})),
        ),
        ("DELETE", format!("meetings/{meeting}"), None),
        ("GET", "files".into(), None),
        ("GET", format!("files/{file}/download"), None),
        ("DELETE", format!("files/{file}"), None),
        ("GET", "summary".into(), None),
        ("GET", "timeline".into(), None),
    ]
}

async fn the_timeline_entries_carry_what_the_screen_links_with(f: &Fx) {
    let k = &f.kit;
    let note = k
        .post(
            &path(f, "notes"),
            &f.front,
            &json!({"title": "T {x}", "body": "b".repeat(200)}),
        )
        .await
        .json()["note"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let task = k
        .post(
            &path(f, "tasks"),
            &f.front,
            &json!({"title": "Call", "dueOn": "2026-05-01", "assigneeId": f.teacher_member}),
        )
        .await
        .json()["task"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    k.patch(
        &format!("{}/{task}", path(f, "tasks")),
        &f.front,
        &json!({"status": "done"}),
    )
    .await;
    let meeting = k
        .post(
            &path(f, "meetings"),
            &f.front,
            &json!({"title": "PTA", "heldOn": "2099-01-01", "startTime": "9:00", "endTime": "10:00"}),
        )
        .await
        .json()["meeting"]["id"].as_str().unwrap().to_owned();
    k.patch(
        &format!("{}/{meeting}", path(f, "meetings")),
        &f.front,
        &json!({"status": "cancelled"}),
    )
    .await;
    // A change that only touches the title is not a status change: nothing is logged for it.
    k.patch(
        &format!("{}/{meeting}", path(f, "meetings")),
        &f.front,
        &json!({"title": "PTA again"}),
    )
    .await;
    let file = k
        .upload(
            &path(f, "files?name=a.pdf"),
            &f.front,
            "application/octet-stream",
            PDF,
        )
        .await
        .json()["file"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for tail in [
        format!("notes/{note}"),
        format!("tasks/{task}"),
        format!("meetings/{meeting}"),
        format!("files/{file}"),
    ] {
        assert_eq!(
            k.delete(&path(f, &tail), &f.front).await.status,
            StatusCode::OK
        );
    }
    let rows: Vec<(String, String, Value, Option<String>, String)> = sqlx::query_as(
        "select kind, summary, details, actor_id, actor_name from record_activity
          where target_type = 'student' and target_id = $1 order by created_at, id",
    )
    .bind(&f.student)
    .fetch_all(&k.world.owner)
    .await
    .unwrap();
    let expected = [
        (
            "note.created",
            "added the note “T {{x}}”",
            json!({"noteId": note, "preview": "b".repeat(160)}),
        ),
        (
            "task.created",
            "added the task “Call” for Person teacher",
            json!({"taskId": task, "dueOn": "2026-05-01"}),
        ),
        (
            "task.completed",
            "completed the task “Call”",
            json!({"taskId": task}),
        ),
        (
            "meeting.scheduled",
            "scheduled the meeting “PTA”",
            json!({"meetingId": meeting, "heldOn": "2099-01-01", "startTime": "09:00"}),
        ),
        (
            "meeting.cancelled",
            "cancelled the meeting “PTA”",
            json!({"meetingId": meeting}),
        ),
        (
            "file.uploaded",
            "uploaded the file “a.pdf”",
            json!({"fileId": file, "size": PDF.len()}),
        ),
        ("note.deleted", "deleted the note “T {{x}}”", json!({})),
        ("task.deleted", "deleted the task “Call”", json!({})),
        (
            "meeting.deleted",
            "deleted the meeting “PTA again”",
            json!({}),
        ),
        ("file.deleted", "deleted the file “a.pdf”", json!({})),
    ];
    let seen: Vec<(&str, &str, &Value)> = rows
        .iter()
        .map(|r| (r.0.as_str(), r.1.as_str(), &r.2))
        .collect();
    let wanted: Vec<(&str, &str, &Value)> = expected.iter().map(|e| (e.0, e.1, &e.2)).collect();
    assert_eq!(seen, wanted);
    for row in &rows {
        assert_eq!(
            (row.3.as_deref(), row.4.as_str()),
            (Some(f.front_member.as_str()), "Person front"),
            "{}",
            row.0
        );
    }
}

async fn a_file_is_served_only_to_a_live_session_that_still_belongs(f: &Fx) {
    let k = &f.kit;
    let ids = something_of_each(f).await;
    let download = format!("{}/{}/download", path(f, "files"), ids.3);
    assert_eq!(k.get(&download, &f.front).await.status, StatusCode::OK);
    // A cookie nobody signed, and one with its signature cut.
    let forged = format!("{}x", f.front);
    assert_eq!(
        k.get(&download, &forged).await.status,
        StatusCode::UNAUTHORIZED
    );
    let cut = &f.front[..f.front.len() - 6];
    assert_eq!(k.get(&download, cut).await.status, StatusCode::UNAUTHORIZED);
    // A session that has run out is not served, whatever it was allowed a moment ago.
    sqlx::query("update session set expires_at = (now() at time zone 'utc') - interval '1 minute' where id = 's-front'")
        .execute(&k.world.owner)
        .await
        .unwrap();
    for (method, tail) in [
        ("GET", format!("files/{}/download", ids.3)),
        ("GET", "files".to_owned()),
        ("DELETE", format!("files/{}", ids.3)),
    ] {
        let reply = k.call(method, &path(f, &tail), &f.front, None).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{method} {tail}");
    }
    let expired = k
        .upload(
            &path(f, "files?name=late.pdf"),
            &f.front,
            "application/octet-stream",
            PDF,
        )
        .await;
    assert_eq!(expired.status, StatusCode::UNAUTHORIZED);
    assert_eq!(k.store.keys().len(), 1, "nothing new was kept");
    // Someone taken off the team loses the files at once; a colleague still has them.
    assert_eq!(k.get(&download, &f.admin).await.status, StatusCode::OK);
    sqlx::query("delete from workspace_member where id = $1")
        .bind(&f.admin_member)
        .execute(&k.world.owner)
        .await
        .unwrap();
    assert_eq!(
        k.get(&download, &f.admin).await.status,
        StatusCode::NOT_FOUND
    );
}

async fn another_institution_reaches_none_of_it(f: &Fx) {
    let k = &f.kit;
    let ids = something_of_each(f).await;
    let store_before = k.store.keys();
    let routers = [
        ("with row-level security", k.world.router.clone()),
        ("without it", k.without_rls()),
    ];
    for (label, router) in &routers {
        // The same record's address, the other institution's session.
        for (method, tail, body) in routes_of(&ids) {
            let reply = k
                .raw(
                    router,
                    method,
                    &path(f, &tail),
                    Some(&f.owner_b),
                    &[("content-type", "application/json")],
                    body.as_ref()
                        .map_or_default(|b| serde_json::to_vec(b).unwrap()),
                )
                .await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{label}: {method} {tail}: {}",
                reply.text()
            );
            assert_eq!(
                reply.detail(),
                "That record was not found.",
                "{label}: {method} {tail}"
            );
        }
        // Their own record, with the first institution's thing named in the address.
        for (method, tail, body) in routes_of(&ids).into_iter().filter(|r| r.1.contains('/')) {
            let own = format!("/v1/records/students/{}/{tail}", f.student_b);
            let reply = k
                .raw(
                    router,
                    method,
                    &own,
                    Some(&f.owner_b),
                    &[("content-type", "application/json")],
                    body.as_ref()
                        .map_or_default(|b| serde_json::to_vec(b).unwrap()),
                )
                .await;
            assert_eq!(
                reply.status,
                StatusCode::NOT_FOUND,
                "{label}: {method} {own}: {}",
                reply.text()
            );
        }
    }
    // Nothing changed or went.
    assert_eq!(k.store.keys(), store_before);
    let w = &k.world;
    assert_eq!(
        (
            w.count("select count(*) from record_note").await,
            w.count("select count(*) from record_task where status = 'todo'")
                .await,
            w.count("select count(*) from record_meeting where status = 'scheduled'")
                .await,
            w.count("select count(*) from record_file").await,
        ),
        (1, 1, 1, 1)
    );
    // The same institution, another record of it: a thing is found only on the record it hangs on.
    let other = w.student(A, 7).await;
    for (method, tail, _) in routes_of(&ids).into_iter().filter(|r| r.1.contains('/')) {
        let there = format!("/v1/records/students/{other}/{tail}");
        let reply = k
            .call(
                method,
                &there,
                &f.admin,
                Some(&json!({"title": "x", "body": "x", "status": "done"})),
            )
            .await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{method} {there}");
    }
    // A person who is on the other institution's team cannot be given a task here.
    let theirs: String =
        sqlx::query_scalar("select id from workspace_member where workspace_id = $1 limit 1")
            .bind(B)
            .fetch_one(&w.owner)
            .await
            .unwrap();
    let refused = k
        .post(
            &path(f, "tasks"),
            &f.front,
            &json!({"title": "x", "assigneeId": theirs}),
        )
        .await;
    assert_eq!(
        (refused.status, refused.detail()),
        (
            StatusCode::NOT_FOUND,
            "That person is not on your team.".into()
        )
    );
    // What a person has to do lists only their own institution's tasks.
    assert_eq!(
        k.get("/v1/tasks", &f.owner_b).await.json()["tasks"],
        json!([])
    );
}

async fn the_tasks_a_role_may_see_are_the_ones_on_records_it_may_see(f: &Fx) {
    let k = &f.kit;
    let on_student = k
        .post(
            &path(f, "tasks"),
            &f.admin,
            &json!({"title": "on a student", "assigneeId": f.front_member}),
        )
        .await;
    let on_applicant = k
        .post(
            &format!("/v1/records/applicants/{}/tasks", f.applicant),
            &f.admin,
            &json!({"title": "on an applicant", "assigneeId": f.teacher_member}),
        )
        .await;
    let on_staff = k
        .post(
            &format!("/v1/records/staff/{}/tasks", f.staff),
            &f.admin,
            &json!({"title": "on a colleague", "assigneeId": f.teacher_member, "dueOn": "2020-01-01"}),
        )
        .await;
    assert_eq!(
        (on_student.status, on_applicant.status, on_staff.status),
        (
            StatusCode::CREATED,
            StatusCode::CREATED,
            StatusCode::CREATED
        )
    );
    // The teacher may see students and staff but not applicants: that task is not theirs to see.
    let teacher = k.get("/v1/tasks", &f.teacher).await.json();
    let titles: Vec<&str> = teacher["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["on a colleague"]);
    assert_eq!(
        (
            teacher["tasks"][0]["overdue"].clone(),
            teacher["tasks"][0]["targetType"].clone(),
            teacher["tasks"][0]["recordName"].clone(),
            teacher["tasks"][0]["canEdit"].clone()
        ),
        (
            json!(true),
            json!("staff"),
            json!("Meera Das"),
            json!(false)
        )
    );
    // The front desk may see students and applicants: only the student task is assigned to them.
    let front = k.get("/v1/tasks", &f.front).await.json();
    assert_eq!(front["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(front["tasks"][0]["canEdit"], true);
    // Someone nothing is assigned to, and a role that may see no record at all, get nothing.
    assert_eq!(
        k.get("/v1/tasks", &f.admin).await.json()["tasks"],
        json!([])
    );
    assert_eq!(k.get("/v1/tasks", &f.gate).await.json()["tasks"], json!([]));
    // Handed to a role that may see no record at all, a task is not listed: an empty set of kinds
    // means no row, not every row.
    sqlx::query("update record_task set assignee_id = $1 where title = 'on a student'")
        .bind(&f.gate_member)
        .execute(&k.world.owner)
        .await
        .unwrap();
    assert_eq!(k.get("/v1/tasks", &f.gate).await.json()["tasks"], json!([]));
    assert_eq!(
        k.get("/v1/tasks", &f.front).await.json()["tasks"],
        json!([]),
        "and it is no longer the front desk's"
    );
    // A finished task leaves the list.
    let id = on_staff.json()["task"]["id"].as_str().unwrap().to_owned();
    k.patch(
        &format!("/v1/records/staff/{}/tasks/{id}", f.staff),
        &f.admin,
        &json!({"status": "done"}),
    )
    .await;
    assert_eq!(
        k.get("/v1/tasks", &f.teacher).await.json()["tasks"],
        json!([])
    );
}

async fn a_task_ticked_twice_at_once_is_completed_once(f: &Fx) {
    let k = &f.kit;
    let made = k
        .post(&path(f, "tasks"), &f.front, &json!({"title": "once"}))
        .await;
    let url = format!(
        "{}/{}",
        path(f, "tasks"),
        made.json()["task"]["id"].as_str().unwrap()
    );
    sqlx::raw_sql(
        "create function slow_task() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$;
         create trigger slow_task before update on record_task for each row execute function slow_task();",
    )
    .execute(&k.world.owner)
    .await
    .unwrap();
    let body = json!({"status": "done"});
    let replies = support::join_all(2, |_| async { k.patch(&url, &f.front, &body).await }).await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        replies.iter().map(Raw::text).collect::<Vec<_>>()
    );
    assert_eq!(
        k.world
            .count("select count(*) from record_activity where kind = 'task.completed'")
            .await,
        1,
        "finishing logs once, however many saves arrive together"
    );
    // A change and a deletion at once: one wins, nothing is resurrected, nothing is logged for the loser.
    let note = k
        .post(&path(f, "notes"), &f.front, &json!({"body": "x"}))
        .await
        .json()["note"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::raw_sql(
        "create function slow_note() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$;
         create trigger slow_note before update on record_note for each row execute function slow_note();",
    )
    .execute(&k.world.owner)
    .await
    .unwrap();
    let url = format!("{}/{note}", path(f, "notes"));
    let edit = json!({"body": "y"});
    let (changed, deleted) = tokio::join!(k.patch(&url, &f.front, &edit), async {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        k.delete(&url, &f.front).await
    });
    assert_eq!(
        (changed.status, deleted.status),
        (StatusCode::OK, StatusCode::OK)
    );
    assert_eq!(k.world.count("select count(*) from record_note").await, 0);
    assert_eq!(k.delete(&url, &f.front).await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        k.world
            .count("select count(*) from record_activity where kind = 'note.deleted'")
            .await,
        1
    );
}

async fn a_write_whose_timeline_entry_fails_changes_nothing(f: &Fx) {
    let k = &f.kit;
    let w = &k.world;
    let ids = something_of_each(f).await;
    let (note, task, meeting, file) = &ids;
    sqlx::raw_sql(
        "create function refuse_activity() returns trigger language plpgsql as $$ begin raise exception 'no timeline today'; end $$;
         create trigger refuse_activity before insert on record_activity for each row execute function refuse_activity();",
    )
    .execute(&w.owner)
    .await
    .unwrap();
    let before = (
        w.count("select count(*) from record_note").await,
        w.count("select count(*) from record_task").await,
        w.count("select count(*) from record_meeting").await,
        w.count("select count(*) from record_file").await,
        w.count("select count(*) from record_activity").await,
        k.store.keys(),
    );
    for (method, tail, body) in [
        ("POST", "tasks".to_owned(), json!({"title": "no"})),
        ("PATCH", format!("tasks/{task}"), json!({"status": "done"})),
        ("DELETE", format!("tasks/{task}"), json!({})),
        (
            "POST",
            "meetings".to_owned(),
            json!({"title": "no", "heldOn": "2099-01-01", "startTime": "9:00", "endTime": "10:00"}),
        ),
        (
            "PATCH",
            format!("meetings/{meeting}"),
            json!({"status": "completed"}),
        ),
        ("DELETE", format!("meetings/{meeting}"), json!({})),
        ("DELETE", format!("notes/{note}"), json!({})),
        ("DELETE", format!("files/{file}"), json!({})),
    ] {
        let reply = k.call(method, &path(f, &tail), &f.front, Some(&body)).await;
        assert_eq!(
            reply.status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "{method} {tail}: {}",
            reply.text()
        );
        assert!(
            !reply.text().contains("no timeline today"),
            "{method} {tail}"
        );
    }
    let after = (
        w.count("select count(*) from record_note").await,
        w.count("select count(*) from record_task").await,
        w.count("select count(*) from record_meeting").await,
        w.count("select count(*) from record_file").await,
        w.count("select count(*) from record_activity").await,
        k.store.keys(),
    );
    assert_eq!(before, after, "no row, no entry and no stored file changed");
    assert_eq!(
        w.count("select count(*) from record_task where status = 'todo' and completed_at is null")
            .await,
        1
    );
    assert_eq!(
        w.count("select count(*) from record_meeting where status = 'scheduled'")
            .await,
        1
    );
    // A change of a note writes no timeline entry (the legacy wrote none), so it still goes through.
    let changed = k
        .patch(
            &format!("{}/{note}", path(f, "notes")),
            &f.front,
            &json!({"body": "edited"}),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK);
}

async fn files_are_scanned_and_bounded(f: &Fx) {
    let k = &f.kit;
    let octet = "application/octet-stream";
    let named = |name: &str| path(f, &format!("files?name={name}"));
    // What a file must start with, whatever the sender says it is.
    for (name, bytes, said) in [
        (
            "a.png",
            b"%PDF-1.4 x".to_vec(),
            "That file is not what its name says it is.",
        ),
        (
            "a.pdf",
            b"\x89PNG\r\n\x1a\n".to_vec(),
            "That file is not what its name says it is.",
        ),
        (
            "a.docx",
            b"MZ\x90\0".to_vec(),
            "That file is not what its name says it is.",
        ),
        (
            "a.txt",
            b"line\0binary".to_vec(),
            "That file is not plain text.",
        ),
        ("a.html", b"<script>1</script>".to_vec(), ""),
        ("a.svg", b"<svg onload=x()/>".to_vec(), ""),
        ("a.exe", b"MZ".to_vec(), ""),
        ("noextension", b"%PDF-".to_vec(), ""),
    ] {
        let reply = k.upload(&named(name), &f.front, octet, &bytes).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{name}: {}",
            reply.text()
        );
        if !said.is_empty() {
            assert_eq!(reply.detail(), said, "{name}");
        }
    }
    assert!(k.store.keys().is_empty(), "nothing refused is kept");
    // The type it is served as is the name's, never the sender's.
    for (name, bytes, served) in [
        (
            "notes.txt",
            b"plain words".to_vec(),
            "text/plain; charset=utf-8",
        ),
        ("table.csv", b"a,b\n1,2".to_vec(), "text/csv; charset=utf-8"),
        (
            "page.docx",
            b"PK\x03\x04rest".to_vec(),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        ("scan.JPG", b"\xff\xd8\xff\xe0rest".to_vec(), "image/jpeg"),
    ] {
        let reply = k.upload(&named(name), &f.front, "text/html", &bytes).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{name} sent as html is not a file body"
        );
        let reply = k
            .upload(
                &named(name),
                &f.front,
                "application/octet-stream; charset=binary",
                &bytes,
            )
            .await;
        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "{name}: {}",
            reply.text()
        );
        assert_eq!(reply.json()["file"]["contentType"], served, "{name}");
    }
    // The whole body is the limit: 10 MB goes, one byte more does not, and far more is not read.
    let router = k.only(api::records::routes());
    let big = |len: usize| {
        let mut bytes = b"%PDF-".to_vec();
        bytes.resize(len, b'a');
        bytes
    };
    let ten = 10 * 1024 * 1024;
    let at = k
        .raw(
            &router,
            "POST",
            &named("ten.pdf"),
            Some(&f.front),
            &[("content-type", octet)],
            big(ten),
        )
        .await;
    assert_eq!(at.status, StatusCode::CREATED, "{}", at.text());
    let over = k
        .raw(
            &router,
            "POST",
            &named("over.pdf"),
            Some(&f.front),
            &[("content-type", octet)],
            big(ten + 1),
        )
        .await;
    assert_eq!(
        (over.status, over.detail()),
        (StatusCode::BAD_REQUEST, "Files can be up to 10 MB.".into())
    );
    let far = k
        .raw(
            &router,
            "POST",
            &named("far.pdf"),
            Some(&f.front),
            &[("content-type", octet)],
            big(api::records::FILE_BODY_LIMIT + 1),
        )
        .await;
    assert_eq!(far.status, StatusCode::PAYLOAD_TOO_LARGE);
    // Other bodies keep the ordinary limit even on the module's own router.
    let json_big = k
        .raw(
            &router,
            "POST",
            &path(f, "notes"),
            Some(&f.front),
            &[("content-type", "application/json")],
            vec![b' '; 3 * 1024 * 1024],
        )
        .await;
    assert_eq!(
        json_big.status,
        StatusCode::PAYLOAD_TOO_LARGE,
        "only a file may be as large as a file"
    );
    // A long name keeps its ending; names are cleaned.
    let long = format!("{}.pdf", "n".repeat(200));
    let reply = k.upload(&named(&long), &f.front, octet, PDF).await;
    let name = reply.json()["file"]["name"].as_str().unwrap().to_owned();
    assert_eq!((name.len(), name.ends_with(".pdf")), (120, true));
    let too_long_name = k
        .upload(&named(&"n".repeat(256)), &f.front, octet, PDF)
        .await;
    assert_eq!(
        too_long_name.detail(),
        "name must be shorter than or equal to 255 characters"
    );
    // Everything kept is under this institution and this record, and no address is ever given out.
    let prefix = format!("workspaces/{A}/records/student/{}/", f.student);
    assert!(
        k.store.keys().iter().all(|key| key.starts_with(&prefix)),
        "{:?}",
        k.store.keys()
    );
    assert!(!reply.text().contains("workspaces/") && !reply.text().contains("memory://"));
    let listed = k.get(&path(f, "files"), &f.teacher).await.text();
    assert!(
        !listed.contains("workspaces/")
            && !listed.contains("storageKey")
            && !listed.contains("memory://")
    );
}

async fn a_file_row_naming_a_key_outside_its_record_is_never_served_or_removed(f: &Fx) {
    let k = &f.kit;
    let octet = "application/octet-stream";
    // Another institution's stored object, and a row of ours that points at it.
    let theirs = format!("workspaces/{B}/records/student/{}/secret.pdf", f.student_b);
    let put = k.store.keys().len();
    assert_eq!(put, 0);
    let b_file = k
        .upload(
            &format!("/v1/records/students/{}/files?name=secret.pdf", f.student_b),
            &f.owner_b,
            octet,
            PDF,
        )
        .await;
    assert_eq!(b_file.status, StatusCode::CREATED);
    let their_key = k.store.keys()[0].clone();
    assert!(
        their_key.starts_with(&format!("workspaces/{B}/")),
        "{theirs} {their_key}"
    );
    let bad = "00000000-0000-4000-8000-0000000000f1";
    sqlx::query("insert into record_file (id, workspace_id, target_type, target_id, name, content_type, size, storage_key, created_by_name) values ($1, $2, 'student', $3, 'x.pdf', 'application/pdf', 10, $4, 'x')")
        .bind(bad)
        .bind(A)
        .bind(&f.student)
        .bind(&their_key)
        .execute(&k.world.owner)
        .await
        .unwrap();
    let down = k
        .get(&format!("{}/{bad}/download", path(f, "files")), &f.admin)
        .await;
    assert_eq!(down.status, StatusCode::NOT_FOUND, "{}", down.text());
    assert!(!down.bytes.starts_with(b"%PDF"));
    let removed = k
        .delete(&format!("{}/{bad}", path(f, "files")), &f.admin)
        .await;
    assert_eq!(removed.status, StatusCode::OK);
    assert!(
        k.store.keys().contains(&their_key),
        "another institution's object is left where it is"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn records_end_to_end() {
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
            case!(who_may_reach_what);
            case!(notes);
            case!(tasks);
            case!(meetings);
            case!(files);
            case!(timeline_and_summary);
            case!(a_failed_timeline_write_undoes_the_change);
            case!(the_application_isolates_on_its_own);
            case!(the_timeline_entries_carry_what_the_screen_links_with);
            case!(a_file_is_served_only_to_a_live_session_that_still_belongs);
            case!(another_institution_reaches_none_of_it);
            case!(the_tasks_a_role_may_see_are_the_ones_on_records_it_may_see);
            case!(a_task_ticked_twice_at_once_is_completed_once);
            case!(a_write_whose_timeline_entry_fails_changes_nothing);
            case!(files_are_scanned_and_bounded);
            case!(a_file_row_naming_a_key_outside_its_record_is_never_served_or_removed);
            failed
        })
        .await;
    assert!(failed.is_empty(), "cases that failed: {failed:?}");
}
