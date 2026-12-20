//! Bounded authenticated JSON-RPC client for the canonical ACORN operations.
#[cfg(any(unix, windows))]
use acorn_service::Memory;
use acorn_service::{
    CheckReadabilityRequest, CheckReadabilityResponse, ProcessRepositoryRequest, ProcessRepositoryResponse, RequestId, RpcError,
    ValidateResearchActivityRequest, ValidateResearchActivityResponse, ValidateStandardRequest,
};
use alloc::sync::Arc;
use core::sync::atomic::{AtomicI64, Ordering};
use core::time::Duration;
use futures::{Stream, StreamExt};
use reqwest::{Client, Url};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
#[cfg(unix)]
use std::path::Path;

/// One entry in an ordered JSON-RPC batch.
#[derive(Clone, Debug)]
pub enum JsonRpcBatchItem {
    /// A call that expects a result.
    Call {
        /// Registered method name.
        method: String,
        /// Structured method parameters.
        params: Value,
    },
    /// A notification that produces no result.
    Notification {
        /// Registered method name.
        method: String,
        /// Structured method parameters.
        params: Value,
    },
}
/// Failures returned by the JSON-RPC client before or after remote dispatch.
#[derive(Debug, thiserror::Error)]
pub enum JsonRpcClientError {
    /// The endpoint is invalid or violates the plaintext policy.
    #[error("Invalid JSON-RPC endpoint: {0}")]
    Endpoint(String),
    /// The request or response exceeded the configured bound.
    #[error("JSON-RPC payload exceeds the configured {0}-byte bound")]
    PayloadBounds(usize),
    /// The remote endpoint returned a JSON-RPC error.
    #[error("JSON-RPC error {code}: {message}", code = .0.code, message = .0.message)]
    Remote(RpcError),
    /// The HTTP exchange failed.
    #[error("JSON-RPC transport failed: {0}")]
    Transport(#[from] reqwest::Error),
    /// The owner-verified local control channel could not be reached, verified, or completed.
    #[error("Local daemon control failed: {0}")]
    LocalTransport(String),
    /// The remote document was malformed or did not match the request.
    #[error("Invalid JSON-RPC response: {0}")]
    InvalidResponse(String),
    /// Request or response serialization failed.
    #[error("JSON-RPC codec failed: {0}")]
    Codec(#[from] serde_json::Error),
}
/// Where a client sends its requests.
#[derive(Clone)]
enum Transport {
    /// HTTP or HTTPS through `reqwest`, including a Unix socket.
    Http { endpoint: Url, http: Client },
    /// A Windows named pipe whose server proves the token before each request.
    #[cfg(windows)]
    Pipe { name: Arc<str>, timeout: Duration },
}
/// One call result from an ordered mixed batch.
#[derive(Clone, Debug, PartialEq)]
pub struct JsonRpcBatchResult {
    /// Identifier assigned by this client.
    pub id: RequestId,
    /// Successful value or public remote error.
    pub result: Result<Value, RpcError>,
}
/// Authenticated bounded JSON-RPC client.
#[derive(Clone)]
pub struct JsonRpcClient {
    max_payload_bytes: usize,
    next_id: Arc<AtomicI64>,
    token: Arc<str>,
    transport: Transport,
}
impl JsonRpcClient {
    /// Construct a client, allowing plaintext only for loopback endpoints.
    pub fn new(endpoint: &str, token: impl Into<Arc<str>>, timeout: Duration, max_payload_bytes: usize) -> Result<Self, JsonRpcClientError> {
        match max_payload_bytes {
            | 0 => Err(JsonRpcClientError::PayloadBounds(0)),
            | _ => Url::parse(endpoint)
                .map_err(|error| JsonRpcClientError::Endpoint(error.to_string()))
                .and_then(|endpoint| {
                    let supported = matches!(endpoint.scheme(), "http" | "https");
                    let loopback = endpoint.host_str().is_some_and(|host| {
                        host.eq_ignore_ascii_case("localhost") || host.parse::<core::net::IpAddr>().is_ok_and(|address| address.is_loopback())
                    });
                    match supported && (endpoint.scheme() != "http" || loopback) {
                        | false => Err(JsonRpcClientError::Endpoint(
                            "use HTTPS, or HTTP with an explicit loopback host".to_string(),
                        )),
                        | true => Client::builder()
                            .timeout(timeout)
                            .build()
                            .map_err(JsonRpcClientError::from)
                            .map(|http| Self {
                                max_payload_bytes,
                                next_id: Arc::new(AtomicI64::new(1)),
                                token: token.into(),
                                transport: Transport::Http { endpoint, http },
                            }),
                    }
                }),
        }
    }
    /// Construct a client that sends requests only through a Unix socket.
    /// The caller must verify ownership and write protection of the socket path before supplying a bearer token.
    #[cfg(unix)]
    pub fn new_unix_socket(socket: &Path, token: impl Into<Arc<str>>, timeout: Duration, max_payload: Memory) -> Result<Self, JsonRpcClientError> {
        payload_bound(&max_payload).and_then(|max_payload_bytes| {
            Url::parse("http://localhost/rpc")
                .map_err(|error| JsonRpcClientError::Endpoint(error.to_string()))
                .and_then(|endpoint| {
                    Client::builder()
                        .timeout(timeout)
                        .unix_socket(socket)
                        .redirect(reqwest::redirect::Policy::none())
                        .build()
                        .map_err(JsonRpcClientError::from)
                        .map(|http| Self {
                            max_payload_bytes,
                            next_id: Arc::new(AtomicI64::new(1)),
                            token: token.into(),
                            transport: Transport::Http { endpoint, http },
                        })
                })
        })
    }
    /// Construct a client that sends requests only through an owner-verified Windows named pipe.
    ///
    /// Each request connects to `pipe` and requires the server to prove it holds `token` (an HMAC of a fresh nonce) before
    /// the bearer is written on the same stream, so a pipe created by another account never receives the token.
    #[cfg(windows)]
    pub fn new_windows_pipe(pipe: &str, token: impl Into<Arc<str>>, timeout: Duration, max_payload: Memory) -> Result<Self, JsonRpcClientError> {
        payload_bound(&max_payload).map(|max_payload_bytes| Self {
            max_payload_bytes,
            next_id: Arc::new(AtomicI64::new(1)),
            token: token.into(),
            transport: Transport::Pipe {
                name: Arc::from(pipe),
                timeout,
            },
        })
    }
    /// Call one arbitrary method and decode its typed result.
    pub async fn call<I, O>(&self, method: &str, params: &I) -> Result<O, JsonRpcClientError>
    where
        I: Serialize + ?Sized,
        O: DeserializeOwned,
    {
        let id = self.id();
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
            .await
            .and_then(|response| response.ok_or_else(|| JsonRpcClientError::InvalidResponse("call returned no document".to_string())))
            .and_then(|response| decode_response(response, &id))
            .and_then(|response| serde_json::from_value(response).map_err(JsonRpcClientError::from))
    }
    /// Send one arbitrary notification.
    pub async fn notify<I>(&self, method: &str, params: &I) -> Result<(), JsonRpcClientError>
    where
        I: Serialize + ?Sized,
    {
        match self.send(json!({"jsonrpc":"2.0","method":method,"params":params})).await {
            | Err(error) => Err(error),
            | Ok(None) => Ok(()),
            | Ok(Some(_)) => Err(JsonRpcClientError::InvalidResponse("notification returned a document".to_string())),
        }
    }
    /// Send an ordered mixed batch and return call results in call order.
    pub async fn batch(&self, items: Vec<JsonRpcBatchItem>) -> Result<Vec<JsonRpcBatchResult>, JsonRpcClientError> {
        let mut ids = Vec::new();
        let documents = items
            .into_iter()
            .map(|item| match item {
                | JsonRpcBatchItem::Call { method, params } => {
                    let id = self.id();
                    ids.push(id.clone());
                    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
                }
                | JsonRpcBatchItem::Notification { method, params } => json!({"jsonrpc":"2.0","method":method,"params":params}),
            })
            .collect::<Vec<_>>();
        match self.send(Value::Array(documents)).await {
            | Err(error) => Err(error),
            | Ok(response) => {
                match ids.is_empty() {
                    | true => response.map_or(Ok(Vec::new()), |_| {
                        Err(JsonRpcClientError::InvalidResponse(
                            "notification-only batch returned a document".to_string(),
                        ))
                    }),
                    | false => response
                        .and_then(|value| value.as_array().cloned())
                        .ok_or_else(|| JsonRpcClientError::InvalidResponse("batch response must be an array".to_string()))
                        .and_then(|values| {
                            ids.into_iter()
                                .map(|id| {
                                    serde_json::to_value(&id)
                                        .map_err(JsonRpcClientError::from)
                                        .and_then(|expected| {
                                            values.iter().find(|value| value.get("id") == Some(&expected)).cloned().ok_or_else(|| {
                                                JsonRpcClientError::InvalidResponse("batch response omitted an identifier".to_string())
                                            })
                                        })
                                        .and_then(|value| match decode_response(value, &id) {
                                            | Ok(value) => Ok(JsonRpcBatchResult { id, result: Ok(value) }),
                                            | Err(JsonRpcClientError::Remote(error)) => Ok(JsonRpcBatchResult { id, result: Err(error) }),
                                            | Err(error) => Err(error),
                                        })
                                })
                                .collect()
                        }),
                }
            }
        }
    }
    /// Validate supplied research activity data.
    pub async fn validate_research_activity(
        &self,
        request: &ValidateResearchActivityRequest,
    ) -> Result<ValidateResearchActivityResponse, JsonRpcClientError> {
        self.call("acorn.research-activity.validate", request).await
    }
    /// Validate supplied data against a selected metadata standard.
    pub async fn validate_standard(&self, request: &ValidateStandardRequest) -> Result<ValidateResearchActivityResponse, JsonRpcClientError> {
        self.call("acorn.standard.validate", request).await
    }
    /// Check readability of supplied text.
    pub async fn check_readability(&self, request: &CheckReadabilityRequest) -> Result<CheckReadabilityResponse, JsonRpcClientError> {
        self.call("acorn.readability.check", request).await
    }
    /// Process a supplied repository snapshot.
    pub async fn process_repository(&self, request: &ProcessRepositoryRequest) -> Result<ProcessRepositoryResponse, JsonRpcClientError> {
        self.call("acorn.workflows.process", request).await
    }
    fn id(&self) -> RequestId {
        RequestId::Number(self.next_id.fetch_add(1, Ordering::Relaxed))
    }
    async fn send(&self, document: Value) -> Result<Option<Value>, JsonRpcClientError> {
        match serde_json::to_vec(&document).map_err(JsonRpcClientError::from) {
            | Err(error) => Err(error),
            | Ok(encoded) if encoded.len() > self.max_payload_bytes => Err(JsonRpcClientError::PayloadBounds(self.max_payload_bytes)),
            | Ok(encoded) => match &self.transport {
                | Transport::Http { endpoint, http } => self.send_http(http, endpoint, encoded).await,
                #[cfg(windows)]
                | Transport::Pipe { name, timeout } => self.send_pipe(name, *timeout, encoded).await,
            },
        }
    }
    async fn send_http(&self, http: &Client, endpoint: &Url, encoded: Vec<u8>) -> Result<Option<Value>, JsonRpcClientError> {
        let sent = http
            .post(endpoint.clone())
            .bearer_auth(self.token.as_ref())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(encoded)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(JsonRpcClientError::from);
        match sent {
            | Ok(response) => {
                let empty = response.status() == reqwest::StatusCode::NO_CONTENT;
                let length = response.content_length();
                let chunks = response.bytes_stream().map(|chunk| chunk.map_err(JsonRpcClientError::from));
                bounded_document(empty, length, chunks, self.max_payload_bytes).await
            }
            | Err(error) => Err(error),
        }
    }
    #[cfg(windows)]
    async fn send_pipe(&self, name: &str, timeout: Duration, encoded: Vec<u8>) -> Result<Option<Value>, JsonRpcClientError> {
        use http_body_util::{BodyDataStream, Full};
        use hyper::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, HOST};

        let request = hyper::Request::post("/rpc")
            .header(HOST, "localhost")
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .header(CONTENT_TYPE, "application/json")
            .body(Full::new(bytes::Bytes::from(encoded)))
            .map_err(local_error);
        let exchange = async {
            let response = match request {
                | Ok(request) => pipe_response(name, &self.token, request).await,
                | Err(error) => Err(error),
            };
            let accepted = response.and_then(|response| {
                let status = response.status();
                status
                    .is_success()
                    .then_some(response)
                    .ok_or_else(|| JsonRpcClientError::LocalTransport(format!("HTTP status {status}")))
            });
            match accepted {
                | Ok(response) => {
                    let empty = response.status() == hyper::StatusCode::NO_CONTENT;
                    let length = response
                        .headers()
                        .get(CONTENT_LENGTH)
                        .and_then(|value| value.to_str().ok())
                        .and_then(|value| value.parse::<u64>().ok());
                    let chunks = BodyDataStream::new(response.into_body()).map(|chunk| chunk.map_err(local_error));
                    bounded_document(empty, length, chunks, self.max_payload_bytes).await
                }
                | Err(error) => Err(error),
            }
        };
        tokio::time::timeout(timeout, exchange)
            .await
            .map_err(|_| JsonRpcClientError::LocalTransport(format!("no response within {} ms", timeout.as_millis())))
            .and_then(|result| result)
    }
}
/// Read a response body of at most `max` bytes as one JSON document, or none for an empty response.
async fn bounded_document<S, B>(empty: bool, length: Option<u64>, chunks: S, max: usize) -> Result<Option<Value>, JsonRpcClientError>
where
    S: Stream<Item = Result<B, JsonRpcClientError>>,
    B: AsRef<[u8]>,
{
    match (empty, length.is_some_and(|length| length > max as u64)) {
        | (true, _) => Ok(None),
        | (false, true) => Err(JsonRpcClientError::PayloadBounds(max)),
        | (false, false) => {
            let mut chunks = core::pin::pin!(chunks);
            let mut bytes = Vec::new();
            loop {
                match chunks.next().await {
                    | None => break serde_json::from_slice(&bytes).map(Some).map_err(JsonRpcClientError::from),
                    | Some(Err(error)) => break Err(error),
                    | Some(Ok(chunk)) if bytes.len().saturating_add(chunk.as_ref().len()) > max => break Err(JsonRpcClientError::PayloadBounds(max)),
                    | Some(Ok(chunk)) => bytes.extend_from_slice(chunk.as_ref()),
                }
            }
        }
    }
}
fn decode_response(value: Value, expected_id: &RequestId) -> Result<Value, JsonRpcClientError> {
    serde_json::to_value(expected_id).map_err(JsonRpcClientError::from).and_then(|expected| {
        match value.get("jsonrpc") == Some(&Value::String("2.0".to_string())) && value.get("id") == Some(&expected) {
            | false => Err(JsonRpcClientError::InvalidResponse("version or identifier mismatch".to_string())),
            | true => match (value.get("result"), value.get("error")) {
                | (Some(result), None) => Ok(result.clone()),
                | (None, Some(error)) => serde_json::from_value(error.clone())
                    .map(JsonRpcClientError::Remote)
                    .map_err(JsonRpcClientError::from)
                    .and_then(Err),
                | _ => Err(JsonRpcClientError::InvalidResponse(
                    "response must contain exactly one of result or error".to_string(),
                )),
            },
        }
    })
}
#[cfg(windows)]
fn local_error(error: impl core::fmt::Display) -> JsonRpcClientError {
    JsonRpcClientError::LocalTransport(error.to_string())
}
#[cfg(any(unix, windows))]
fn payload_bound(max_payload: &Memory) -> Result<usize, JsonRpcClientError> {
    max_payload
        .checked_bytes()
        .and_then(|bytes| usize::try_from(bytes).ok())
        .filter(|bytes| *bytes > 0)
        .ok_or(JsonRpcClientError::PayloadBounds(0))
}
/// Send one request on a pipe whose server has proven it holds `token`.
#[cfg(windows)]
async fn pipe_response(
    name: &str,
    token: &str,
    request: hyper::Request<http_body_util::Full<bytes::Bytes>>,
) -> Result<hyper::Response<hyper::body::Incoming>, JsonRpcClientError> {
    let stream = crate::pipe::connect_verified(name, token).await.map_err(local_error);
    let handshake = match stream {
        | Ok(stream) => {
            let io = hyper_util::rt::TokioIo::new(stream);
            hyper::client::conn::http1::handshake(io).await.map_err(local_error)
        }
        | Err(error) => Err(error),
    };
    match handshake {
        | Ok((mut sender, connection)) => {
            tokio::spawn(async move {
                let _ = connection.await;
            });
            sender.send_request(request).await.map_err(local_error)
        }
        | Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests;
