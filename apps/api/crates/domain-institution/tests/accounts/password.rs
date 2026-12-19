//! A/B parity: the sign-in library's verdict on a password and its hash (60 hashes it made, the
//! password offered as it was, in another Unicode form, with a character changed or with one
//! added: `parity/gen/password.ts`) is reached here, and a hash made here has the library's shape.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_institution::password::{hash_password, verify_password};
use serde_json::json;

#[test]
fn a_hash_made_by_the_sign_in_library_verifies_here() {
    parity_kit::run("password", 0.0, |i| {
        let (hash, password) = (i["hash"].as_str().unwrap(), i["password"].as_str().unwrap());
        json!({"verified": verify_password(hash, password) == Some(true)})
    })
    .unwrap();
}

#[test]
fn a_hash_made_here_has_the_librarys_shape_and_verifies_against_itself() {
    let hash = hash_password("a long enough password", &[0xab; 16]).unwrap();
    let (salt, key) = hash.split_once(':').unwrap();
    assert_eq!((salt.len(), key.len()), (32, 128));
    assert!(
        salt.bytes()
            .chain(key.bytes())
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    assert_eq!(verify_password(&hash, "a long enough password"), Some(true));
}
