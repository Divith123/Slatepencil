//! A/B parity: `clean_text` against `cleanText` in `legacy/src/shared/utils/loose-text.ts`.
//!
//! The only difference is documented: where the legacy `slice` cut a surrogate pair in half the
//! fixture drops the stray half, which is what the Rust does on purpose.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use domain_core::text::clean_text;
use serde_json::{Value, json};

#[test]
fn clean_text_matches() {
    parity_kit::run("text_clean_text", 0.0, |i| {
        let max = usize::try_from(i["max"].as_u64().unwrap()).unwrap();
        let text = match &i["input"] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        json!(clean_text(&text, max))
    })
    .unwrap();
}
