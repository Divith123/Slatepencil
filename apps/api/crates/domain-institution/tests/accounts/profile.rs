//! A/B parity: the rules for a person's devices and picture against `legacy/src/profile/*.ts`,
//! with the legacy functions run on seeded inputs (`parity/gen/profile.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::profile::{
    SessionLike, is_own_picture, key_of_own_picture, name_device, picture_key, read_picture,
    to_devices,
};
use serde_json::{Value, json};

fn hex_of(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .concat()
}

#[test]
fn a_device_is_named_like_the_legacy() {
    parity_kit::run("profile_device_name", 0.0, |i| {
        let name = name_device(i["agent"].as_str());
        json!({"browser": name.browser, "system": name.system, "label": name.label})
    })
    .unwrap();
}

#[test]
fn the_device_list_is_filtered_and_ordered_like_the_legacy() {
    parity_kit::run("profile_devices", 0.0, |i| {
        let sessions: Vec<SessionLike> = i["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| SessionLike {
                id: s["id"].as_str().unwrap().to_owned(),
                user_agent: s["userAgent"].as_str().map(str::to_owned),
                ip_address: s["ipAddress"].as_str().map(str::to_owned),
                created_at: s["createdAt"].as_str().unwrap().to_owned(),
                updated_at: s["updatedAt"].as_str().unwrap().to_owned(),
                expires_at_ms: s["expiresAt"].as_i64().unwrap(),
            })
            .collect();
        let list = to_devices(
            &sessions,
            i["current"].as_str().unwrap(),
            i["now"].as_i64().unwrap(),
        );
        json!({"devices": serde_json::to_value(list).unwrap()})
    })
    .unwrap();
}

#[test]
fn a_picture_is_taken_or_refused_in_the_same_words() {
    parity_kit::run("profile_picture", 0.0, |i| {
        match read_picture(i["dataUrl"].as_str().unwrap()) {
            Ok(p) => json!({"ok": {"contentType": p.content_type, "bytes": hex_of(&p.bytes)}}),
            Err(message) => json!({"err": message}),
        }
    })
    .unwrap();
}

#[test]
fn only_a_persons_own_pictures_are_theirs() {
    parity_kit::run("profile_own_picture", 0.0, |i| {
        let public = |key: &str| format!("https://files.example/bucket/{key}");
        let (user, url) = (i["user"].as_str().unwrap(), i["url"].as_str().unwrap());
        json!({
            "own": is_own_picture(url, user, &public),
            "key": key_of_own_picture(url, user, &public).map_or(Value::Null, Value::String),
            "made": picture_key(user, i["type"].as_str().unwrap(), "id-1"),
        })
    })
    .unwrap();
}
