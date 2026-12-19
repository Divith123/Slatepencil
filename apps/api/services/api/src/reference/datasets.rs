use std::{collections::HashMap, io::Read, sync::LazyLock};

use axum::{body::Bytes, extract::Path, response::IntoResponse};
use http::{StatusCode, header};

const PACK: &[u8] = include_bytes!("data/reference.pack");

static INDEX: LazyLock<Result<HashMap<String, [usize; 2]>, serde_json::Error>> =
    LazyLock::new(|| serde_json::from_str(include_str!("data/index.json")));

fn compressed(name: &str) -> Result<Option<&'static [u8]>, StatusCode> {
    let index = INDEX
        .as_ref()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let Some(&[start, size]) = index.get(name) else {
        return Ok(None);
    };
    PACK.get(start..start.saturating_add(size))
        .map(Some)
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
}

pub(crate) async fn get(Path(name): Path<String>) -> Result<impl IntoResponse, StatusCode> {
    let data = compressed(&name)?.ok_or(StatusCode::NOT_FOUND)?;
    let json = tokio::task::spawn_blocking(move || {
        let mut decoded = Vec::new();
        flate2::read::GzDecoder::new(data).read_to_end(&mut decoded)?;
        Ok::<_, std::io::Error>(Bytes::from(decoded))
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        json,
    ))
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;
    use http::StatusCode;

    #[tokio::test]
    async fn embedded_country_and_postal_data_are_available_without_a_web_build() {
        for name in ["countries.json", "postal/IN.json"] {
            let response = super::get(axum::extract::Path(name.to_owned()))
                .await
                .expect("published dataset")
                .into_response();
            assert_eq!(response.status(), StatusCode::OK);
            let body = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
                .await
                .expect("dataset body");
            assert!(serde_json::from_slice::<serde_json::Value>(&body).is_ok());
        }
        assert_eq!(super::compressed("../countries.json").unwrap(), None);
    }
}
