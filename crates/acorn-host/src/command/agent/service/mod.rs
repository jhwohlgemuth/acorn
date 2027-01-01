//! Requests to a user-configured assistant service, sent for the Desktop page, whose own policy allows no other host.
use super::exact_origin;
use crate::http::{build_native_client, HttpPolicy};
use acorn_cmd::CancellationToken;
use core::time::Duration;
use reqwest::{
    header::{HeaderValue, AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE},
    RequestBuilder,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Largest request or reply body, in bytes. The service accepts no more, and eight actions with their text fit.
const LIMIT: usize = 1024 * 1024;
/// Longest wait for a reply; the service itself gives up after 60 seconds.
const TIMEOUT: Duration = Duration::from_secs(75);
/// Why a request got no reply from the assistant service.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ServiceError {
    /// The user cancelled the request.
    #[error("cancelled")]
    Cancelled,
    /// The origin, bearer or body is not one the service contract allows, so nothing was sent.
    #[error("invalid")]
    Invalid,
    /// The user is offline and the service is on another computer, so nothing was sent.
    #[error("offline")]
    Offline,
    /// The service could not be reached, redirected, or sent an oversized reply.
    #[error("unreachable")]
    Unavailable,
}
/// The two endpoints of the service contract. No other path can be requested.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum ServicePath {
    /// Send one chat message.
    #[serde(rename = "/v1/chat")]
    Chat,
    /// Exchange the access bearer for a session.
    #[serde(rename = "/v1/sessions")]
    Sessions,
}
/// The service's reply, for the page to check as it does in a browser.
#[derive(Debug, PartialEq, Serialize)]
pub struct ServiceReply {
    /// Reply body, or null when it is not JSON.
    pub body: Value,
    /// HTTP status.
    pub status: u16,
}
/// One request to the assistant service. It has no `Debug`, because it holds a bearer.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceRequest {
    bearer: String,
    body: Value,
    offline: bool,
    origin: String,
    path: ServicePath,
}
impl ServicePath {
    fn as_str(self) -> &'static str {
        match self {
            | Self::Chat => "/v1/chat",
            | Self::Sessions => "/v1/sessions",
        }
    }
}
impl ServiceRequest {
    /// Check the request and address it to the service.
    fn prepare(&self) -> Result<RequestBuilder, ServiceError> {
        let is_bearer = (32..=4096).contains(&self.bearer.len()) && self.bearer.bytes().all(|byte| byte.is_ascii_graphic());
        let authorization = HeaderValue::from_str(&format!("Bearer {}", self.bearer)).ok().filter(|_| is_bearer);
        let body = serde_json::to_vec(&self.body).ok().filter(|body| body.len() <= LIMIT);
        match (exact_origin(&self.origin), authorization, body) {
            | (Ok(origin), _, _) if self.offline && origin.is_non_loopback_http_or_https() => Err(ServiceError::Offline),
            | (Ok(origin), Some(mut authorization), Some(body)) => {
                authorization.set_sensitive(true);
                let policy = HttpPolicy::default().with_max_redirects(0).with_timeout(TIMEOUT);
                let is_remote = origin.is_non_loopback_http_or_https();
                let policy = if is_remote { policy } else { policy.without_proxy() };
                let client = build_native_client(policy, false).map_err(|_| ServiceError::Unavailable);
                client.map(|client| {
                    let request = client
                        .post(format!("{origin}{}", self.path.as_str()))
                        .header(AUTHORIZATION, authorization);
                    request
                        .header(CACHE_CONTROL, "no-store")
                        .header(CONTENT_TYPE, "application/json")
                        .body(body)
                })
            }
            | _ => Err(ServiceError::Invalid),
        }
    }
    /// Send the request. Redirects are refused, because they would carry the bearer elsewhere.
    pub async fn send(&self, cancellation: CancellationToken) -> Result<ServiceReply, ServiceError> {
        match self.prepare() {
            | Ok(request) => {
                tokio::select! {
                    reply = receive(request) => reply,
                    () = cancelled(cancellation) => Err(ServiceError::Cancelled),
                }
            }
            | Err(why) => Err(why),
        }
    }
}
async fn cancelled(cancellation: CancellationToken) {
    while !cancellation.is_cancelled() {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
async fn receive(request: RequestBuilder) -> Result<ServiceReply, ServiceError> {
    match request.send().await {
        | Ok(response) if response.status().is_redirection() => Err(ServiceError::Unavailable),
        | Ok(mut response) => {
            let status = response.status().as_u16();
            let mut bytes = Vec::new();
            loop {
                match response.chunk().await {
                    | Ok(Some(chunk)) if bytes.len().saturating_add(chunk.len()) <= LIMIT => bytes.extend_from_slice(&chunk),
                    | Ok(None) => {
                        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                        break Ok(ServiceReply { body, status });
                    }
                    | Ok(Some(_)) | Err(_) => break Err(ServiceError::Unavailable),
                }
            }
        }
        | Err(_) => Err(ServiceError::Unavailable),
    }
}

#[cfg(test)]
mod tests;
