use crate::io::http::{HttpRequest, HttpResponse, HttpService};
use crate::io::ApiResult;
use async_trait::async_trait;
use color_eyre::eyre::eyre;
use std::sync::Mutex;

/// Transport that gives every request the same outcome and records what was sent
pub(super) struct Transport {
    outcome: Option<(u16, String)>,
    requests: Mutex<Vec<HttpRequest>>,
}
#[async_trait]
impl HttpService for Transport {
    async fn execute(&self, request: HttpRequest) -> ApiResult<HttpResponse> {
        self.requests.lock().unwrap().push(request);
        self.outcome
            .clone()
            .map(|(status_code, body)| HttpResponse {
                body: body.into_bytes(),
                headers: http::HeaderMap::new(),
                status_code,
            })
            .ok_or_else(|| eyre!("connection refused"))
    }
}
impl Transport {
    /// Fail every request before a response exists
    pub(super) fn failing() -> Self {
        Self {
            outcome: None,
            requests: Mutex::new(Vec::new()),
        }
    }
    /// Answer every request with `status_code` and `body`
    pub(super) fn replying(status_code: u16, body: impl Into<String>) -> Self {
        Self {
            outcome: Some((status_code, body.into())),
            requests: Mutex::new(Vec::new()),
        }
    }
    /// Requests sent so far, in order
    pub(super) fn requests(&self) -> Vec<HttpRequest> {
        self.requests.lock().unwrap().clone()
    }
}
