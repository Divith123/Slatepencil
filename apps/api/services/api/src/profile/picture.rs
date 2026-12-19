//! The profile picture: set from a data URL, or taken away.

use axum::{Json, extract::State};
use domain_institution::profile::{key_of_own_picture, picture_key, read_picture};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::AppError,
    extract::kinds::SignedIn,
    http::JsonBody,
    state::AppState,
    storage::{Failure, Objects},
};
use api_contract::ApiError;

/// The picture that was set.
#[derive(Debug, Serialize, ToSchema)]
pub struct PictureSet {
    /// Its address.
    pub image: String,
}

/// The picture was taken away.
#[derive(Debug, Serialize, ToSchema)]
pub struct PictureRemoved {
    /// Always true.
    pub removed: bool,
}

async fn current_image(state: &AppState, user_id: &str) -> Result<Option<String>, sqlx::Error> {
    let found: Option<Option<String>> =
        sqlx::query_scalar(r#"select image from "user" where id = $1"#)
            .bind(user_id)
            .fetch_optional(&state.pool)
            .await?;
    Ok(found.flatten())
}

async fn store_image(
    state: &AppState,
    user_id: &str,
    image: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "user" set image = $2, updated_at = now() at time zone 'utc' where id = $1"#,
    )
    .bind(user_id)
    .bind(image)
    .execute(&state.pool)
    .await?;
    Ok(())
}

/// Set the profile picture, from a PNG, JPEG or WebP data URL up to 1 MB.
///
/// The old file goes only once the new one is the person's, so a failure never leaves them without
/// a picture. The sign-in library's session cookie is not refreshed (this API issues none), so a
/// screen that reads the picture from its cached session sees the new one on its next refresh.
#[utoipa::path(
    post,
    path = "/v1/profile/picture",
    tag = "profile",
    request_body(content = Value, description = "dataUrl: the picture as a base64 data URL"),
    responses(
        (status = 200, body = PictureSet),
        (status = 400, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 503, description = "No storage is set up", body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn set(
    State(state): State<AppState>,
    user: SignedIn,
    objects: Objects,
    JsonBody(body): JsonBody,
) -> Result<Json<PictureSet>, Failure> {
    let kept = super::input::picture_body(&body)?;
    let picture =
        read_picture(kept.text("dataUrl").unwrap_or_default()).map_err(ApiError::invalid)?;
    if !objects.configured() {
        return Err(Failure::not_set_up(
            "Pictures need file storage, which this installation does not have set up yet.",
        ));
    }
    let before = current_image(&state, &user.id)
        .await
        .map_err(AppError::from)?;
    let key = picture_key(&user.id, picture.content_type, &Uuid::new_v4().to_string());
    objects
        .put(&key, picture.bytes, picture.content_type, false)
        .await
        .map_err(|_| {
            tracing::error!("the object store refused a picture");
            ApiError::Internal
        })?;
    let url = objects.public_url(&key);
    if let Err(error) = store_image(&state, &user.id, Some(&url)).await {
        objects.delete(&[key]).await;
        return Err(AppError::from(error).into());
    }
    let old =
        before.and_then(|image| key_of_own_picture(&image, &user.id, &|k| objects.public_url(k)));
    if let Some(old) = old.filter(|old| *old != key) {
        objects.delete(&[old]).await;
    }
    Ok(Json(PictureSet { image: url }))
}

/// Remove the profile picture.
#[utoipa::path(
    delete,
    path = "/v1/profile/picture",
    tag = "profile",
    responses(
        (status = 200, body = PictureRemoved),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    user: SignedIn,
    objects: Objects,
) -> Result<Json<PictureRemoved>, AppError> {
    let before = current_image(&state, &user.id).await?;
    store_image(&state, &user.id, None).await?;
    let old =
        before.and_then(|image| key_of_own_picture(&image, &user.id, &|k| objects.public_url(k)));
    if let Some(old) = old {
        objects.delete(&[old]).await;
    }
    Ok(Json(PictureRemoved { removed: true }))
}
