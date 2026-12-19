//! A/B parity: the staff bodies and query string against the legacy validation pipe, which
//! `parity/gen/staff-dto.ts` ran on 1000 seeded inputs (wrong types, long and emoji text, an
//! invitation that is not an object, rows that are too many or none, bodies that are not objects).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::{
    http::Params,
    staff::input::{import_body, list_query, role_body, staff_body},
};
use serde_json::{Value, json};

#[test]
fn bodies_and_queries_are_accepted_and_refused_like_the_legacy_pipe() {
    parity_kit::run("staff_dto", 0.0, |i| {
        let body = i.get("body").unwrap_or(&Value::Null);
        let checked = match i["dto"].as_str().unwrap() {
            "staff" => staff_body(body, true).map(api::staff::input::StaffBody::into_value),
            "changes" => staff_body(body, false).map(api::staff::input::StaffBody::into_value),
            "role" => role_body(body).map(api::http::Checked::into_value),
            "import" => import_body(body).map(|run| {
                let mut kept = serde_json::Map::new();
                kept.insert("rows".into(), run.rows);
                for (name, set) in [("dryRun", run.dry_run), ("repeat", run.repeat)] {
                    match body.get(name) {
                        None => {}
                        Some(Value::Null) => {
                            kept.insert(name.into(), Value::Null);
                        }
                        Some(_) => {
                            kept.insert(name.into(), json!(set));
                        }
                    }
                }
                Value::Object(kept)
            }),
            _ => {
                let params = Params(
                    body.as_object()
                        .into_iter()
                        .flatten()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                        .collect(),
                );
                list_query(&params).map(api::http::Checked::into_value)
            }
        };
        match checked {
            Ok(kept) => json!({"ok": kept}),
            Err(error) => json!({"err": Value::String(error.problem("t").detail)}),
        }
    })
    .unwrap();
}
