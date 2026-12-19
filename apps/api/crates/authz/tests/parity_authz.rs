//! A/B parity: roles, permissions, header and cookie handling against the legacy implementation
//! (`workspace/roles.ts`, `workspace/request-context.ts` and better-auth's own cookie reader).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use authz::{
    can,
    cookie::session_token,
    policy::workspace_from_header,
    roles::{ROLES, is_assignable_role, role_label},
};
use serde_json::{Value, json};

const EXACT: f64 = 0.0;

fn s<'a>(i: &'a Value, key: &str) -> &'a str {
    i[key].as_str().unwrap_or_default()
}

#[test]
fn can_matches_for_every_role_and_permission() {
    parity_kit::run("authz_can", EXACT, |i| {
        json!(can(s(i, "role"), s(i, "permission")))
    })
    .unwrap();
}

#[test]
fn role_label_matches() {
    parity_kit::run("authz_role_label", EXACT, |i| json!(role_label(s(i, "id")))).unwrap();
}

#[test]
fn assignable_matches() {
    parity_kit::run("authz_is_assignable", EXACT, |i| {
        json!(is_assignable_role(s(i, "id")))
    })
    .unwrap();
}

#[test]
fn the_whole_role_table_is_identical() {
    parity_kit::run("authz_role_table", EXACT, |_| {
        Value::Array(
            ROLES
                .iter()
                .map(|r| {
                    json!({
                        "id": r.id, "label": r.label, "description": r.description,
                        "icon": r.icon, "assignable": r.assignable, "permissions": r.permissions,
                    })
                })
                .collect(),
        )
    })
    .unwrap();
}

#[test]
fn workspace_header_matches() {
    parity_kit::run("authz_workspace_from_header", EXACT, |i| {
        json!(workspace_from_header(i["value"].as_str()))
    })
    .unwrap();
}

#[test]
fn session_cookie_matches_better_auth_for_valid_tampered_and_odd_headers() {
    parity_kit::run("authz_session_token", EXACT, |i| {
        json!(session_token(
            s(i, "cookie"),
            s(i, "secret"),
            i["secure"].as_bool().unwrap_or(false)
        ))
    })
    .unwrap();
}
