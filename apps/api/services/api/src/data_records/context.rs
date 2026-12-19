//! What every list needs to know about the institution it is read for.

use domain_institution::vocabulary::{Terms, say, terms_of_workspace};
use sqlx::PgConnection;

/// Who is asking and what they bill in. Every query is scoped to `workspace_id` and nothing else.
#[derive(Debug)]
pub struct Context {
    /// The institution every query is scoped to.
    pub workspace_id: String,
    /// The currency its money is written in.
    pub currency: String,
    /// The institution's words, for the headings of its download.
    pub terms: Terms,
}

impl Context {
    /// A heading in the institution's words: `heading("{IdNumber}")` is "Roll no." at a college.
    pub(super) fn heading(&self, text: &str) -> String {
        say(text, &self.terms)
    }
}

/// How the institution writes money and the words its downloads are headed in; a USD school with
/// the default words when the row is not found (it always is).
pub(super) async fn settings(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<Context, sqlx::Error> {
    let row: Option<(String, String, String, String, serde_json::Value)> = sqlx::query_as(
        "select currency, type, institution_kind, country_code, registration from workspace where id = $1",
    )
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    let (currency, kind, institution_kind, country, registration) = row.unwrap_or_else(|| {
        (
            "USD".to_owned(),
            String::new(),
            String::new(),
            String::new(),
            serde_json::Value::Null,
        )
    });
    Ok(Context {
        workspace_id: workspace_id.to_owned(),
        terms: terms_of_workspace(&kind, &institution_kind, &country, &registration),
        currency,
    })
}
