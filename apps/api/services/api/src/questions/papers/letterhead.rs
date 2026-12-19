//! Who issued a paper: the name, address and ways to reach the institution, for its letterhead.

use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;

/// The letterhead of an institution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PaperLetterhead {
    /// The institution.
    pub name: String,
    /// Street address.
    pub address: String,
    /// City.
    pub city: String,
    /// State or region.
    pub state: String,
    /// Postal code.
    pub pin_code: String,
    /// Phone.
    pub phone: String,
    /// Contact email.
    pub email: String,
    /// The logo's URL, or `null`.
    pub logo: Option<String>,
}

impl PaperLetterhead {
    fn blank() -> Self {
        Self {
            name: String::new(),
            address: String::new(),
            city: String::new(),
            state: String::new(),
            pin_code: String::new(),
            phone: String::new(),
            email: String::new(),
            logo: None,
        }
    }
}

/// Reads the letterhead of an institution (blank fields for one that cannot be found).
///
/// # Errors
///
/// The database error.
pub(crate) async fn letterhead_of(
    conn: &mut PgConnection,
    workspace_id: &str,
) -> Result<PaperLetterhead, sqlx::Error> {
    let found: Option<PaperLetterhead> = sqlx::query_as(
        "select name, address, city, state, pin_code, phone, contact_email as email,
                branding->>'institutionLogo' as logo
           from workspace where id = $1",
    )
    .bind(workspace_id)
    .fetch_optional(conn)
    .await?;
    Ok(found.unwrap_or_else(PaperLetterhead::blank))
}
