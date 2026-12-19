//! The fields a notice request changes, checked (`readNoticeFields`).

use api_contract::ApiError;
use domain_academic::timetable::parse_iso_date;
use domain_core::text::clean_text;
use domain_institution::notices::{AUDIENCES, BODY_MAX, CLASSES_MAX, TITLE_MAX, clean_body};
use sqlx::PgConnection;

use crate::notices::model::Notice;
use crate::{
    error::AppError,
    http::{Field, pipe::Kept},
    shared::workspace_now,
};

/// What a request says about a field that can be cleared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::notices) enum Change<T> {
    /// Not mentioned: leave it as it is.
    Keep,
    /// Sent as `null` (or empty): clear it.
    Clear,
    /// Sent with this value.
    Set(T),
}

/// The fields a request changes.
#[derive(Debug)]
pub(in crate::notices) struct Fields {
    pub(in crate::notices) title: Option<String>,
    pub(in crate::notices) body: Option<String>,
    pub(in crate::notices) audience: Option<String>,
    pub(in crate::notices) pinned: Option<bool>,
    pub(in crate::notices) require_acknowledgement: Option<bool>,
    pub(in crate::notices) expires_on: Change<String>,
    pub(in crate::notices) class_ids: Change<Vec<String>>,
}

fn text_of(field: Field<'_>, tidy: impl Fn(&str) -> String) -> Option<String> {
    match field {
        Field::Missing => None,
        Field::Null => Some(String::new()),
        Field::Set(value) => Some(tidy(value.as_str().unwrap_or_default())),
    }
}

fn flag_of(field: Field<'_>, said: &str) -> Result<Option<bool>, ApiError> {
    match field {
        Field::Missing => Ok(None),
        Field::Set(value) => value
            .as_bool()
            .map(Some)
            .ok_or_else(|| ApiError::invalid(said)),
        Field::Null => Err(ApiError::invalid(said)),
    }
}

async fn end_day(
    conn: &mut PgConnection,
    workspace: &str,
    field: Field<'_>,
    current: Option<&Notice>,
) -> Result<Change<String>, AppError> {
    let text = match field {
        Field::Missing => return Ok(Change::Keep),
        Field::Null => return Ok(Change::Clear),
        Field::Set(value) => value.as_str().unwrap_or_default(),
    };
    if text.is_empty() {
        return Ok(Change::Clear);
    }
    let day =
        parse_iso_date(text).ok_or_else(|| ApiError::invalid("Choose a real date to end on."))?;
    let today = workspace_now::today(conn, workspace).await?;
    if day < today.as_str() && current.and_then(|c| c.expires_on.as_deref()) != Some(day) {
        return Err(ApiError::invalid("Choose today or a later day to end on.").into());
    }
    Ok(Change::Set(day.to_owned()))
}

async fn classes(
    conn: &mut PgConnection,
    workspace: &str,
    field: Field<'_>,
) -> Result<Change<Vec<String>>, AppError> {
    let value = match field {
        Field::Missing => return Ok(Change::Keep),
        Field::Null => return Ok(Change::Clear),
        Field::Set(value) => value,
    };
    let Some(items) = value.as_array() else {
        return Err(ApiError::invalid("Choose {group.many} from the list.").into());
    };
    let mut ids: Vec<String> = Vec::new();
    for id in items.iter().filter_map(|v| v.as_str()) {
        if !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_owned());
        }
    }
    if ids.len() > CLASSES_MAX {
        return Err(ApiError::invalid("Choose fewer {group.many}.").into());
    }
    if ids.is_empty() {
        return Ok(Change::Clear);
    }
    let found: i64 = sqlx::query_scalar(
        "select count(*) from school_class where workspace_id = $1 and id = any($2)",
    )
    .bind(workspace)
    .bind(&ids)
    .fetch_one(conn)
    .await?;
    if usize::try_from(found).ok() != Some(ids.len()) {
        return Err(ApiError::not_found("One of those {group.many} was not found.").into());
    }
    Ok(Change::Set(ids))
}

/// The fields a request changes, checked. `class_ids` is [`Change::Keep`] when left alone,
/// [`Change::Clear`] for every class, and a list of ids for those classes only.
///
/// # Errors
///
/// 400 for a field that is not understood, 404 for a class that is not the institution's.
pub(in crate::notices) async fn read_fields(
    conn: &mut PgConnection,
    workspace: &str,
    kept: &Kept,
    current: Option<&Notice>,
) -> Result<Fields, AppError> {
    let title = text_of(kept.field("title"), |t| clean_text(t, TITLE_MAX));
    let body = text_of(kept.field("body"), |t| clean_body(t, BODY_MAX));
    let audience = match kept.field("audience") {
        Field::Missing => None,
        Field::Set(value) => Some(
            value
                .as_str()
                .and_then(|a| AUDIENCES.iter().find(|known| **known == a))
                .map(|a| (*a).to_owned())
                .ok_or_else(|| ApiError::invalid("Choose who the {notice} is for."))?,
        ),
        Field::Null => return Err(ApiError::invalid("Choose who the {notice} is for.").into()),
    };
    let pinned = flag_of(kept.field("pinned"), "Say whether to pin it.")?;
    let require_acknowledgement = flag_of(
        kept.field("requireAcknowledgement"),
        "Say whether to ask readers to confirm it.",
    )?;
    let expires_on = end_day(conn, workspace, kept.field("expiresOn"), current).await?;
    let class_ids = classes(conn, workspace, kept.field("classIds")).await?;
    Ok(Fields {
        title,
        body,
        audience,
        pinned,
        require_acknowledgement,
        expires_on,
        class_ids,
    })
}
