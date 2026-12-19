//! The Resend HTTP API (`POST https://api.resend.com/emails`), as the legacy called it.

use std::{fmt, time::Duration};

use observability::Secret;
use reqwest::{
    Client, StatusCode,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderName},
    redirect::Policy,
};
use serde_json::{Value, json};

use super::{MailError, Mailer, Message, SendFuture, Sent};

const ENDPOINT: &str = "https://api.resend.com/emails";
const TIMEOUT: Duration = Duration::from_secs(20);
const IDEMPOTENCY_KEY: HeaderName = HeaderName::from_static("idempotency-key");
const DETAIL_CHARS: usize = 160;

/// Sends through Resend.
pub struct Resend {
    client: Client,
    endpoint: String,
    api_key: Secret,
    from: String,
}

impl fmt::Debug for Resend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Resend")
            .field("endpoint", &self.endpoint)
            .field("api_key", &self.api_key)
            .field("from", &self.from)
            .finish_non_exhaustive()
    }
}

impl Resend {
    /// A driver that posts to Resend's address, with the API key `api_key`, from `from`
    /// (`Slatepencil <no-reply@example.test>`).
    ///
    /// # Errors
    ///
    /// The HTTP client could not be built.
    pub fn new(api_key: Secret, from: String) -> Result<Self, reqwest::Error> {
        Self::at(ENDPOINT, api_key, from)
    }

    /// The same against another address. For tests that listen on this machine; a deployment
    /// never reads an address from its environment.
    ///
    /// # Errors
    ///
    /// The HTTP client could not be built.
    pub fn at(endpoint: &str, api_key: Secret, from: String) -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: Client::builder()
                .timeout(TIMEOUT)
                .redirect(Policy::none())
                .user_agent("Slatepencil-Worker/1")
                .build()?,
            endpoint: endpoint.to_owned(),
            api_key,
            from,
        })
    }

    fn body(&self, message: &Message) -> String {
        json!({
            "from": self.from,
            "to": [message.to],
            "subject": message.subject,
            "html": message.html,
            "text": message.text,
            "attachments": message.inline.iter().map(|image| json!({
                "filename": image.filename,
                "content": image.base64,
                "content_type": image.content_type,
                "content_id": image.cid,
            })).collect::<Vec<_>>(),
        })
        .to_string()
    }

    async fn post(&self, message: &Message) -> Result<Sent, MailError> {
        let mut request = self
            .client
            .post(&self.endpoint)
            .header(AUTHORIZATION, format!("Bearer {}", self.api_key.expose()))
            .header(CONTENT_TYPE, "application/json")
            .body(self.body(message));
        if let Some(key) = &message.idempotency_key {
            request = request.header(IDEMPOTENCY_KEY, key);
        }
        let response = request.send().await.map_err(|error| {
            MailError::Transient(if error.is_timeout() {
                "The mail provider did not answer in time.".to_owned()
            } else {
                "The mail provider could not be reached.".to_owned()
            })
        })?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        if status.is_success() {
            let id = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|body| body.get("id").and_then(Value::as_str).map(str::to_owned));
            return Ok(Sent {
                id: id.unwrap_or_else(|| "resend".to_owned()),
                driver: "resend",
            });
        }
        Err(refusal(status, &text))
    }
}

/// What a non-success answer means for the message.
fn refusal(status: StatusCode, body: &str) -> MailError {
    let detail = detail_of(body);
    let said = if detail.is_empty() {
        format!("Resend answered {}.", status.as_u16())
    } else {
        format!("Resend answered {}: {detail}", status.as_u16())
    };
    let busy = matches!(
        status,
        StatusCode::TOO_MANY_REQUESTS | StatusCode::REQUEST_TIMEOUT | StatusCode::CONFLICT
    );
    let ours = matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN);
    if busy || ours || status.is_server_error() {
        MailError::Transient(said)
    } else {
        MailError::Permanent(said)
    }
}

/// The provider's own sentence, short and without anything that looks like an address.
fn detail_of(body: &str) -> String {
    let sentence = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|body| {
            body.get("message")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_default();
    sentence
        .split_whitespace()
        .map(|word| if word.contains('@') { "***" } else { word })
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(DETAIL_CHARS)
        .collect()
}

impl Mailer for Resend {
    fn send<'a>(&'a self, message: &'a Message) -> SendFuture<'a> {
        Box::pin(self.post(message))
    }
}
