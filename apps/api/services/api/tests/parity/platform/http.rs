//! A/B parity: `Page::read` against the legacy `readPage` (`legacy/src/shared/utils/paging.ts`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use api::http::{Page, PageBounds};
use serde_json::json;

#[test]
fn page_bounds_are_read_exactly_as_the_legacy_read_them() {
    parity_kit::run("http_read_page", 0.0, |i| {
        let bounds = PageBounds {
            size: i["size"].as_i64().unwrap(),
            max: i["max"].as_i64().unwrap(),
        };
        let page = Page::read(i["limit"].as_str(), i["offset"].as_str(), bounds);
        json!({"limit": page.limit, "offset": page.offset})
    })
    .unwrap();
}
