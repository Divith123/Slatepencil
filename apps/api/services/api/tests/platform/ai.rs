//! The assistant end to end: the real router and SQL on a private PostgreSQL, as the unprivileged
//! role. The provider is a scripted stand-in installed beside the router: the API calls no model
//! provider on its own. Each case repeats something the legacy `ai` module promises, or a risk of
//! calling a model: what is sent to it, that nothing is held open while it answers, and that a
//! conversation belongs to one person.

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

use std::sync::{Arc, Mutex};

use api::{
    ai::{AiProvider, ProviderError, Role, Turn},
    storage::Boxed,
};
use http::StatusCode;
use io_kit::Rig;
use persistence::testing::TempPostgres;
use serde_json::json;
use sqlx::PgPool;

const A: &str = "w-ai-alpha";
const B: &str = "w-ai-bravo";
const SECRET_CHILD: &str = "Zq-Secret-Child";
const SECRET_PHONE: &str = "9876500001";
const SECRET_MAIL: &str = "secret-parent@example.test";

/// The legacy controller's system prompt, word for word.
const SYSTEM_PROMPT: &str = "You are the assistant inside Slatepencil, school and college administration software. Answer briefly and plainly, using Markdown only when it helps. You cannot see the institution's records or change anything in the product yet, so never invent data or claim to have done something. When asked how to do something in Slatepencil, explain the steps instead.";

struct Fx {
    rig: Rig,
    teacher: String,
    teacher_id: String,
    colleague: String,
    admin: String,
    guardian: String,
    loner: String,
    both: String,
    owner_b: String,
}

async fn fixture(server: &TempPostgres) -> Fx {
    let rig = Rig::new(server).await;
    let w = &rig.world;
    let (founder, _) = w.person("founder-a").await;
    w.workspace(A, &founder).await;
    let (founder_b, owner_b) = w.person("founder-b").await;
    w.workspace(B, &founder_b).await;
    w.member(B, &founder_b, "owner").await;
    let (teacher_id, teacher) = w.person("teacher").await;
    w.member(A, &teacher_id, "teacher").await;
    let (_, colleague) = w.staff_member(A, "colleague", "teacher").await;
    let (_, admin) = w.staff_member(A, "admin", "admin").await;
    let (_, guardian) = w.staff_member(A, "guardian", "guardian").await;
    let (_, loner) = w.person("loner").await;
    let (both_id, both) = w.person("both").await;
    w.member(A, &both_id, "teacher").await;
    w.member(B, &both_id, "teacher").await;
    sqlx::query("update workspace_member set last_active_at = now() + interval '1 hour' where user_id = $1 and workspace_id = $2")
        .bind(&both_id)
        .bind(B)
        .execute(&w.owner)
        .await
        .unwrap();
    // Personal data of a student and their parent, in the institution the teacher works in.
    let student = w.student(A, 1).await;
    sqlx::query("update student set first_name = $2, address = '12 Secret Lane' where id = $1")
        .bind(&student)
        .bind(SECRET_CHILD)
        .execute(&w.owner)
        .await
        .unwrap();
    sqlx::query("insert into guardian (id, student_id, name, phone, email) values ('g-secret', $1, 'Secret Parent', $2, $3)")
        .bind(&student)
        .bind(SECRET_PHONE)
        .bind(SECRET_MAIL)
        .execute(&w.owner)
        .await
        .unwrap();
    Fx {
        rig,
        teacher,
        teacher_id,
        colleague,
        admin,
        guardian,
        loner,
        both,
        owner_b,
    }
}

async fn new_thread(f: &Fx, cookie: &str) -> String {
    let made = f.rig.post("/v1/ai/threads", cookie, &json!({})).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.text());
    made.json()["id"].as_str().unwrap().to_owned()
}

fn say(id: &str) -> String {
    format!("/v1/ai/threads/{id}/messages")
}

async fn send(f: &Fx, cookie: &str, id: &str, content: &str) -> io_kit::Raw {
    f.rig
        .post(&say(id), cookie, &json!({"content": content}))
        .await
}

async fn rows_of(f: &Fx, id: &str) -> Vec<(String, String)> {
    sqlx::query_as(
        "select role, content from ai_message where thread_id = $1 order by created_at, id",
    )
    .bind(id)
    .fetch_all(&f.rig.world.owner)
    .await
    .unwrap()
}

async fn who_may_use_it(f: &Fx) {
    let k = &f.rig;
    let id = new_thread(f, &f.teacher).await;
    let routes = [
        ("GET", "/v1/ai/status".to_owned(), None),
        ("GET", "/v1/ai/threads".to_owned(), None),
        ("POST", "/v1/ai/threads".to_owned(), None),
        ("GET", format!("/v1/ai/threads/{id}"), None),
        (
            "PATCH",
            format!("/v1/ai/threads/{id}"),
            Some(json!({"title": "x"})),
        ),
        ("POST", say(&id), Some(json!({"content": "hello"}))),
        ("DELETE", format!("/v1/ai/threads/{id}"), None),
    ];
    for (method, path, body) in &routes {
        let signed_out = k.call_as(None, method, path, body.as_ref()).await;
        assert_eq!(
            signed_out.status,
            StatusCode::UNAUTHORIZED,
            "{method} {path}"
        );
        let parent = k.call(method, path, &f.guardian, body.as_ref()).await;
        assert_eq!(
            (parent.status, parent.code()),
            (StatusCode::FORBIDDEN, "forbidden".into()),
            "a parent in the portal is turned away: {method} {path}"
        );
        let stale = k
            .raw(
                &k.bare(),
                method,
                path,
                Some(&f.teacher),
                &[("x-workspace-id", B), ("content-type", "application/json")],
                body.as_ref()
                    .map_or_default(|b| serde_json::to_vec(b).unwrap()),
            )
            .await;
        assert_eq!(
            (stale.status, stale.code()),
            (StatusCode::CONFLICT, "workspace-changed".into()),
            "a tab showing another institution is refused: {method} {path}"
        );
    }
    // Staff, an administrator and someone with no institution yet may all use it.
    for cookie in [&f.teacher, &f.admin, &f.loner] {
        assert_eq!(k.get("/v1/ai/status", cookie).await.status, StatusCode::OK);
        assert_eq!(k.get("/v1/ai/threads", cookie).await.status, StatusCode::OK);
    }
    assert_eq!(
        k.world.count("select count(*) from ai_message").await,
        0,
        "nothing was sent"
    );
}

async fn status_says_whether_a_provider_is_set_up(f: &Fx) {
    let k = &f.rig;
    let on = k.get("/v1/ai/status", &f.teacher).await.json();
    assert_eq!(on, json!({"configured": true, "model": "test-model"}));
    let bare = k
        .raw(
            &k.bare(),
            "GET",
            "/v1/ai/status",
            Some(&f.teacher),
            &[],
            Vec::new(),
        )
        .await;
    assert_eq!(
        bare.json(),
        json!({"configured": false, "model": null}),
        "no provider unless one is installed"
    );
}

async fn a_conversation_from_start_to_end(f: &Fx) {
    let k = &f.rig;
    let empty = k.get("/v1/ai/threads", &f.teacher).await.json();
    assert_eq!(empty["threads"], json!([]));
    let first = new_thread(f, &f.teacher).await;
    let second = new_thread(f, &f.teacher).await;
    let list = k.get("/v1/ai/threads", &f.teacher).await.json();
    let ids: Vec<&str> = list["threads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [second.as_str(), first.as_str()], "the latest first");
    assert_eq!(list["threads"][0]["title"], "");
    let stamp = list["threads"][0]["updatedAt"].as_str().unwrap();
    assert!(stamp.ends_with('Z') && stamp.len() == 24, "{stamp}");
    let read = k
        .get(&format!("/v1/ai/threads/{first}"), &f.teacher)
        .await
        .json();
    assert_eq!(read["thread"]["id"], first);
    assert_eq!(read["messages"], json!([]));

    // Sending names the conversation and moves it to the top.
    let reply = send(f, &f.teacher, &first, "  How   do I\n add a   student?  ").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert_eq!(reply.text(), "It is a **test** reply.");
    assert_eq!(
        reply.header("content-type").as_deref(),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(reply.header("cache-control").as_deref(), Some("no-store"));
    assert_eq!(reply.header("x-accel-buffering").as_deref(), Some("no"));
    let read = k
        .get(&format!("/v1/ai/threads/{first}"), &f.teacher)
        .await
        .json();
    assert_eq!(read["thread"]["title"], "How do I add a student?");
    let messages = read["messages"].as_array().unwrap();
    assert_eq!(
        messages
            .iter()
            .map(|m| (m["role"].as_str().unwrap(), m["content"].as_str().unwrap()))
            .collect::<Vec<_>>(),
        [
            ("user", "How   do I\n add a   student?"),
            ("assistant", "It is a **test** reply.")
        ],
        "what was said is kept as said, trimmed"
    );
    assert!(
        messages[0]["id"].is_string() && messages[0]["createdAt"].as_str().unwrap().ends_with('Z')
    );
    let list = k.get("/v1/ai/threads", &f.teacher).await.json();
    assert_eq!(list["threads"][0]["id"], first, "moved to the top");
    // The second message does not rename it.
    send(f, &f.teacher, &first, "And a teacher?").await;
    let read = k
        .get(&format!("/v1/ai/threads/{first}"), &f.teacher)
        .await
        .json();
    assert_eq!(read["thread"]["title"], "How do I add a student?");
    assert_eq!(read["messages"].as_array().unwrap().len(), 4);

    // A long first message names the conversation with its first 80 characters.
    let long = format!("{} tail", "word ".repeat(30));
    send(f, &f.teacher, &second, &long).await;
    let title = k
        .get(&format!("/v1/ai/threads/{second}"), &f.teacher)
        .await
        .json()["thread"]["title"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(title.chars().count(), 80);
    assert!(long.starts_with(&title));

    // Renaming trims, keeps 80 characters, and no title clears it.
    let renamed = k
        .patch(
            &format!("/v1/ai/threads/{first}"),
            &f.teacher,
            &json!({"title": format!("  {}  ", "x".repeat(100))}),
        )
        .await;
    assert_eq!(
        (renamed.status, renamed.json()),
        (StatusCode::OK, json!({"status": "ok"}))
    );
    let read = k
        .get(&format!("/v1/ai/threads/{first}"), &f.teacher)
        .await
        .json();
    assert_eq!(read["thread"]["title"], "x".repeat(80));
    let too_long = k
        .patch(
            &format!("/v1/ai/threads/{first}"),
            &f.teacher,
            &json!({"title": "x".repeat(401)}),
        )
        .await;
    assert_eq!(
        (too_long.status, too_long.detail()),
        (
            StatusCode::BAD_REQUEST,
            "title must be shorter than or equal to 400 characters".into()
        )
    );
    k.patch(&format!("/v1/ai/threads/{first}"), &f.teacher, &json!({}))
        .await;
    let read = k
        .get(&format!("/v1/ai/threads/{first}"), &f.teacher)
        .await
        .json();
    assert_eq!(read["thread"]["title"], "");

    // Deleting takes the messages with it.
    assert_eq!(
        k.delete(&format!("/v1/ai/threads/{first}"), &f.teacher)
            .await
            .json(),
        json!({"status": "ok"})
    );
    assert_eq!(
        k.world
            .count(&format!(
                "select count(*) from ai_message where thread_id = '{first}'"
            ))
            .await,
        0
    );
    let gone = k.get(&format!("/v1/ai/threads/{first}"), &f.teacher).await;
    assert_eq!(
        (gone.status, gone.detail()),
        (StatusCode::NOT_FOUND, "Conversation not found.".into())
    );
    assert_eq!(
        k.delete(&format!("/v1/ai/threads/{first}"), &f.teacher)
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    // The list holds the latest fifty.
    sqlx::query(
        "insert into ai_thread (id, user_id, title, updated_at)
         select '00000000-0000-4000-8000-' || lpad(n::text, 12, '0'), $1, 'T' || n, timestamp '2026-01-01' + n * interval '1 minute'
           from generate_series(1, 60) n",
    )
    .bind(&f.teacher_id)
    .execute(&k.world.owner)
    .await
    .unwrap();
    let list = k.get("/v1/ai/threads", &f.teacher).await.json();
    assert_eq!(list["threads"].as_array().unwrap().len(), 50);
}

async fn a_conversation_belongs_to_one_person(f: &Fx) {
    let k = &f.rig;
    let mine = new_thread(f, &f.teacher).await;
    send(f, &f.teacher, &mine, "private question").await;
    for (who, cookie) in [
        ("a colleague", &f.colleague),
        ("an administrator", &f.admin),
        ("another institution", &f.owner_b),
        ("someone with no institution", &f.loner),
    ] {
        let path = format!("/v1/ai/threads/{mine}");
        for (method, body) in [
            ("GET", None),
            ("PATCH", Some(json!({"title": "stolen"}))),
            ("DELETE", None),
        ] {
            let reply = k.call(method, &path, cookie, body.as_ref()).await;
            assert_eq!(
                (reply.status, reply.detail()),
                (StatusCode::NOT_FOUND, "Conversation not found.".into()),
                "{who}: {method}"
            );
        }
        let sent = send(f, cookie, &mine, "hello").await;
        assert_eq!(
            (sent.status, sent.detail()),
            (StatusCode::NOT_FOUND, "Conversation not found.".into()),
            "{who}: send"
        );
        assert!(
            !k.get("/v1/ai/threads", cookie).await.text().contains(&mine),
            "{who}: list"
        );
    }
    // Nothing changed and the provider was never asked on their behalf.
    let read = k
        .get(&format!("/v1/ai/threads/{mine}"), &f.teacher)
        .await
        .json();
    assert_eq!(read["thread"]["title"], "private question");
    assert_eq!(read["messages"].as_array().unwrap().len(), 2);
    assert_eq!(k.provider.seen().len(), 1);
    // An id that cannot be a conversation is answered as one that is not there.
    let odd = k.get("/v1/ai/threads/nope", &f.teacher).await;
    assert_eq!(
        (odd.status, odd.detail()),
        (StatusCode::NOT_FOUND, "That record was not found.".into())
    );
}

async fn the_provider_is_sent_the_conversation_and_nothing_else(f: &Fx) {
    let k = &f.rig;
    let id = new_thread(f, &f.teacher).await;
    send(f, &f.teacher, &id, "first question").await;
    send(f, &f.teacher, &id, "second question").await;
    let seen = k.provider.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(
        seen[0].0,
        format!("{SYSTEM_PROMPT} The institution is Synthetic {A}.")
    );
    assert_eq!(
        seen[0].1,
        [Turn {
            role: Role::User,
            content: "first question".into()
        }]
    );
    assert_eq!(
        seen[1].1,
        [
            Turn {
                role: Role::User,
                content: "first question".into()
            },
            Turn {
                role: Role::Assistant,
                content: "It is a **test** reply.".into()
            },
            Turn {
                role: Role::User,
                content: "second question".into()
            },
        ],
        "the earlier turns, oldest first, then what was just said"
    );
    // The institution in the prompt is the one the person worked in last.
    let both = new_thread(f, &f.both).await;
    send(f, &f.both, &both, "which school?").await;
    assert_eq!(
        k.provider.seen()[2].0,
        format!("{SYSTEM_PROMPT} The institution is Synthetic {B}.")
    );
    // Someone with no institution is sent the bare prompt.
    let loner = new_thread(f, &f.loner).await;
    send(f, &f.loner, &loner, "hi").await;
    assert_eq!(k.provider.seen()[3].0, SYSTEM_PROMPT);
    // Of everything the provider was ever sent, none is a record of the institution.
    let everything = format!("{:?}", k.provider.seen());
    for secret in [
        SECRET_CHILD,
        SECRET_PHONE,
        SECRET_MAIL,
        "Secret Parent",
        "12 Secret Lane",
        "Student1",
    ] {
        assert!(
            !everything.contains(secret),
            "the provider was sent {secret}"
        );
    }
}

async fn only_the_last_forty_turns_go_with_a_question(f: &Fx) {
    let k = &f.rig;
    let id = new_thread(f, &f.teacher).await;
    sqlx::query(
        "insert into ai_message (id, thread_id, role, content, created_at)
         select 'm' || n, $1, case when n % 2 = 1 then 'user' else 'assistant' end, 'm' || n,
                timestamp '2026-01-01' + n * interval '1 second'
           from generate_series(1, 60) n",
    )
    .bind(&id)
    .execute(&k.world.owner)
    .await
    .unwrap();
    send(f, &f.teacher, &id, "now").await;
    let turns = k.provider.seen().remove(0).1;
    assert_eq!(turns.len(), 41);
    assert_eq!(turns[0].content, "m21", "the oldest of the last forty");
    assert_eq!(turns[39].content, "m60");
    assert_eq!(
        turns[40],
        Turn {
            role: Role::User,
            content: "now".into()
        }
    );
    assert_eq!(turns[0].role, Role::User);
}

async fn a_message_is_judged_before_anything_is_sent(f: &Fx) {
    let k = &f.rig;
    let id = new_thread(f, &f.teacher).await;
    for (body, detail) in [
        (json!({}), "Write a message first."),
        (json!({"content": 5}), "Write a message first."),
        (json!({"content": null}), "Write a message first."),
        (json!({"content": ""}), "Write a message first."),
        (
            json!({"content": " \n\t\u{a0}\u{2028} "}),
            "Write a message first.",
        ),
    ] {
        let reply = k.post(&say(&id), &f.teacher, &body).await;
        assert_eq!(
            (reply.status, reply.detail()),
            (StatusCode::BAD_REQUEST, detail.into()),
            "{body}"
        );
    }
    let big = send(f, &f.teacher, &id, &"x".repeat(8001)).await;
    assert_eq!(
        (big.status, big.code(), big.detail()),
        (
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload-too-large".into(),
            "That message is too long.".into()
        )
    );
    let pairs = send(f, &f.teacher, &id, &"😀".repeat(4001)).await;
    assert_eq!(
        pairs.status,
        StatusCode::PAYLOAD_TOO_LARGE,
        "an emoji counts as two, as the legacy counted"
    );
    assert!(
        k.provider.seen().is_empty(),
        "a refused message is never sent"
    );
    assert_eq!(rows_of(f, &id).await, []);
    // At the limit it goes.
    assert_eq!(
        send(f, &f.teacher, &id, &"x".repeat(8000)).await.status,
        StatusCode::OK
    );
    assert_eq!(
        send(f, &f.teacher, &id, &"😀".repeat(4000)).await.status,
        StatusCode::OK
    );
    assert_eq!(rows_of(f, &id).await.len(), 4);
}

async fn nothing_is_kept_when_there_is_no_provider_or_it_fails(f: &mut Fx) {
    let id = new_thread(f, &f.teacher).await;
    let before: String = sqlx::query_scalar("select updated_at::text from ai_thread where id = $1")
        .bind(&id)
        .fetch_one(&f.rig.world.owner)
        .await
        .unwrap();
    // No provider is installed: the assistant says so and keeps nothing.
    let bare = f
        .rig
        .raw(
            &f.rig.bare(),
            "POST",
            &say(&id),
            Some(&f.teacher),
            &[("content-type", "application/json")],
            br#"{"content":"hello"}"#.to_vec(),
        )
        .await;
    assert_eq!(
        (bare.status, bare.code(), bare.detail()),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "not-set-up".into(),
            "No AI provider is configured on this instance.".into()
        )
    );
    for (error, sentence) in [
        (
            ProviderError::Rejected,
            "The AI provider rejected the API key.",
        ),
        (
            ProviderError::RateLimited,
            "The AI provider is rate limiting requests. Try again shortly.",
        ),
        (ProviderError::Stopped, "The AI provider stopped the reply."),
        (
            ProviderError::Failed,
            "The AI provider could not answer. Try again.",
        ),
    ] {
        f.rig.answering(Err(error));
        let reply = send(f, &f.teacher, &id, "hello").await;
        assert_eq!(
            (reply.status, reply.code(), reply.detail()),
            (
                StatusCode::BAD_GATEWAY,
                "bad-gateway".into(),
                sentence.into()
            )
        );
    }
    assert_eq!(rows_of(f, &id).await, [], "not even what the person said");
    let (title, after): (String, String) =
        sqlx::query_as("select title, updated_at::text from ai_thread where id = $1")
            .bind(&id)
            .fetch_one(&f.rig.world.owner)
            .await
            .unwrap();
    assert_eq!(
        (title.as_str(), after),
        ("", before),
        "the conversation is untouched"
    );
    // An empty answer is a reply of nothing: the person's message is kept, the empty reply is not.
    f.rig.answering(Ok("  \n".to_owned()));
    let empty = send(f, &f.teacher, &id, "anyone there?").await;
    assert_eq!(
        (empty.status, empty.text().trim().is_empty()),
        (StatusCode::OK, true)
    );
    assert_eq!(
        rows_of(f, &id).await,
        [("user".to_owned(), "anyone there?".to_owned())]
    );
}

/// A provider that looks at the database while it is being asked.
struct Probe {
    owner: PgPool,
    app: PgPool,
    seen: Mutex<Vec<(i64, u32)>>,
}

impl AiProvider for Probe {
    fn model(&self) -> Option<&str> {
        Some("probe")
    }

    fn reply<'a>(&'a self, _: &'a str, _: &'a [Turn]) -> Boxed<'a, Result<String, ProviderError>> {
        Box::pin(async move {
            let open: i64 = sqlx::query_scalar(
                "select count(*) from pg_stat_activity
                  where datname = current_database() and pid <> pg_backend_pid()
                    and (state like 'idle in transaction%' or (state = 'active' and xact_start is not null and query not like 'select count(*) from pg_stat_activity%'))",
            )
            .fetch_one(&self.owner)
            .await
            .unwrap();
            let held = self.app.size() - u32::try_from(self.app.num_idle()).unwrap();
            self.seen.lock().unwrap().push((open, held));
            Ok("answered".to_owned())
        })
    }
}

async fn nothing_is_held_open_while_the_provider_answers(f: &mut Fx) {
    let probe = Arc::new(Probe {
        owner: f.rig.world.owner.clone(),
        app: f.rig.world.app_pool.clone(),
        seen: Mutex::new(Vec::new()),
    });
    f.rig.with_provider(probe.clone());
    let id = new_thread(f, &f.teacher).await;
    let reply = send(f, &f.teacher, &id, "are you holding a transaction?").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text());
    assert_eq!(reply.text(), "answered");
    let seen = probe.seen.lock().unwrap().clone();
    assert_eq!(
        seen,
        [(0, 0)],
        "no open transaction and no connection checked out during the call"
    );
    assert_eq!(rows_of(f, &id).await.len(), 2);
}

async fn two_questions_at_once_are_both_kept(f: &Fx) {
    let id = new_thread(f, &f.teacher).await;
    sqlx::raw_sql(
        "create function slow_message() returns trigger language plpgsql as $$ begin perform pg_sleep(0.2); return new; end $$;
         create trigger slow_message before insert on ai_message for each row execute function slow_message();",
    )
    .execute(&f.rig.world.owner)
    .await
    .unwrap();
    let words = ["first at once", "second at once"];
    let replies = support::join_all(2, |n| send(f, &f.teacher, &id, words[n])).await;
    assert!(
        replies.iter().all(|r| r.status == StatusCode::OK),
        "{:?}",
        replies.iter().map(io_kit::Raw::text).collect::<Vec<_>>()
    );
    let rows = rows_of(f, &id).await;
    assert_eq!(rows.iter().filter(|r| r.0 == "user").count(), 2);
    assert_eq!(rows.iter().filter(|r| r.0 == "assistant").count(), 2);
    let title: String = sqlx::query_scalar("select title from ai_thread where id = $1")
        .bind(&id)
        .fetch_one(&f.rig.world.owner)
        .await
        .unwrap();
    assert!(words.contains(&title.as_str()), "{title}");
}

async fn a_conversation_deleted_during_a_send_is_not_resurrected(f: &Fx) {
    let id = new_thread(f, &f.teacher).await;
    sqlx::raw_sql(
        "create function slow_reply() returns trigger language plpgsql as $$ begin perform pg_sleep(0.3); return new; end $$;
         create trigger slow_reply before insert on ai_message for each row execute function slow_reply();",
    )
    .execute(&f.rig.world.owner)
    .await
    .unwrap();
    let path = format!("/v1/ai/threads/{id}");
    let (sent, deleted) = tokio::join!(send(f, &f.teacher, &id, "hello"), async {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        f.rig.delete(&path, &f.teacher).await
    });
    // Either order is allowed; what is not allowed is a message with no conversation.
    assert!(
        matches!(deleted.status, StatusCode::OK | StatusCode::NOT_FOUND),
        "{}",
        deleted.text()
    );
    assert!(
        sent.status.is_success() || sent.status.is_client_error(),
        "{}",
        sent.text()
    );
    assert_eq!(f.rig.world.count("select count(*) from ai_message m where not exists (select 1 from ai_thread t where t.id = m.thread_id)").await, 0);
}

async fn a_failed_save_undoes_the_send(f: &Fx) {
    let id = new_thread(f, &f.teacher).await;
    sqlx::raw_sql(
        "create function refuse_reply() returns trigger language plpgsql as $$ begin if new.role = 'assistant' then raise exception 'no replies today'; end if; return new; end $$;
         create trigger refuse_reply before insert on ai_message for each row execute function refuse_reply();",
    )
    .execute(&f.rig.world.owner)
    .await
    .unwrap();
    let reply = send(f, &f.teacher, &id, "hello").await;
    assert_eq!(
        (reply.status, reply.code()),
        (StatusCode::INTERNAL_SERVER_ERROR, "internal".into())
    );
    assert!(!reply.text().contains("no replies today"));
    assert_eq!(
        rows_of(f, &id).await,
        [],
        "the person's message is not kept without the reply"
    );
    let title: String = sqlx::query_scalar("select title from ai_thread where id = $1")
        .bind(&id)
        .fetch_one(&f.rig.world.owner)
        .await
        .unwrap();
    assert_eq!(title, "");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_assistant_end_to_end() {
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
                    let f = fixture(&server).await;
                    if tokio::task::spawn_local(async move {
                        #[allow(unused_mut)]
                        let mut f = f;
                        $name(&mut f).await
                    })
                    .await
                    .is_err()
                    {
                        failed.push(stringify!($name));
                    }
                }};
            }
            macro_rules! shared {
                ($name:ident) => {{
                    let f = fixture(&server).await;
                    if tokio::task::spawn_local(async move { $name(&f).await })
                        .await
                        .is_err()
                    {
                        failed.push(stringify!($name));
                    }
                }};
            }
            shared!(who_may_use_it);
            shared!(status_says_whether_a_provider_is_set_up);
            shared!(a_conversation_from_start_to_end);
            shared!(a_conversation_belongs_to_one_person);
            shared!(the_provider_is_sent_the_conversation_and_nothing_else);
            shared!(only_the_last_forty_turns_go_with_a_question);
            shared!(a_message_is_judged_before_anything_is_sent);
            case!(nothing_is_kept_when_there_is_no_provider_or_it_fails);
            case!(nothing_is_held_open_while_the_provider_answers);
            shared!(two_questions_at_once_are_both_kept);
            shared!(a_conversation_deleted_during_a_send_is_not_resurrected);
            shared!(a_failed_save_undoes_the_send);
            failed
        })
        .await;
    assert!(failed.is_empty(), "cases that failed: {failed:?}");
}
