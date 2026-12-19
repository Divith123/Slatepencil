//! `POST /v1/storage/upload`: an image sent as a data URL, kept under the person's own folder.

use axum::{Json, extract::State, http::StatusCode};
use domain_institution::files::read_image_data_url;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Failure, Objects, input};
use crate::{auth::Staffer, http::JsonBody, state::AppState};

/// The most bytes of data URL a request may carry before the router refuses it outright (the
/// legacy accepted 15,000,000 characters of text).
pub const UPLOAD_BODY_LIMIT: usize = 16 * 1024 * 1024;

const MAX_IMAGE_BYTES: f64 = 10.0 * 1024.0 * 1024.0;

/// Where the image can be read.
#[derive(Debug, Serialize, ToSchema)]
pub struct Uploaded {
    /// The public address of the stored image.
    pub url: String,
}

/// The folder name a person sent, reduced to letters, digits, `_` and `-`; `assets` when nothing is left.
fn folder_name(sent: Option<&str>) -> String {
    let kept: String = sent
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        .collect();
    if kept.is_empty() {
        "assets".to_owned()
    } else {
        kept
    }
}

/// Upload an image (PNG, JPEG, WebP, GIF or a plain SVG) to storage, under the signed-in person's own folder.
///
/// Any signed-in account that is not a parent may upload: the file lands under `users/{id}/` and
/// nowhere else.
#[utoipa::path(
    post,
    path = "/v1/storage/upload",
    tag = "storage",
    request_body(content = Value, description = "dataUrl: the image as a data URL (at most about 10 MB); folder?: a name to keep it under"),
    responses(
        (status = 201, body = Uploaded),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 403, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 413, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 503, description = "No storage is set up", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn upload(
    State(_state): State<AppState>,
    user: Staffer,
    objects: Objects,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<Uploaded>), Failure> {
    let sent = input::upload_body(&body)?;
    let data_url = sent
        .text("dataUrl")
        .filter(|text| !text.is_empty())
        .ok_or_else(|| api_contract::ApiError::invalid("dataUrl is required."))?;
    #[allow(clippy::cast_precision_loss)] // a text of 15 million units is far below 2^53
    if data_url.encode_utf16().count() as f64 > MAX_IMAGE_BYTES * 1.4 {
        return Err(Failure::too_large("File exceeds maximum allowed size."));
    }
    if !objects.configured() {
        return Err(Failure::not_set_up("S3 storage is not configured."));
    }
    let folder = format!(
        "users/{}/{}",
        user.user.id,
        folder_name(sent.text("folder"))
    );
    let image = read_image_data_url(data_url).map_err(api_contract::ApiError::invalid)?;
    let key = format!("{folder}/{}.{}", Uuid::new_v4(), image.extension);
    objects
        .put(
            &key,
            image.bytes,
            &image.content_type,
            image.extension == "svg",
        )
        .await
        .map_err(|_| {
            tracing::error!("the object store refused an upload");
            api_contract::ApiError::Internal
        })?;
    Ok((
        StatusCode::CREATED,
        Json(Uploaded {
            url: objects.public_url(&key),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_keeps_only_letters_digits_underscore_and_hyphen() {
        assert_eq!(folder_name(Some("../etc/passwd")), "etcpasswd");
        assert_eq!(folder_name(Some("logos_2025-a")), "logos_2025-a");
        assert_eq!(folder_name(Some("../..")), "assets");
        assert_eq!(folder_name(None), "assets");
    }
}
