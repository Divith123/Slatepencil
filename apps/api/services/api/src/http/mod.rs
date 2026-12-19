//! Reading a request: the body, the query string and the page, each failing as a problem.

mod body;
mod declared;
mod done;
mod dto;
mod ids;
mod page;
mod params;
pub(crate) mod pipe;
mod search;

pub use body::JsonBody;
pub use declared::{Check, Declared, Test, judge, validator_length};
pub use done::Done;
pub use dto::{Checked, Field, Rule, check, query_object};
pub use ids::{ids_of, is_uuid, record_id};
pub use page::{LIMIT, OFFSET, PAGE_RULES, Page, PageBounds};
pub use params::Params;
pub use search::{SEARCH, SEARCH_RULE, like_pattern, search_text};
