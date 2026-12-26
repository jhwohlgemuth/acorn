//! HTTP boundary: exact-origin CORS, bearer sessions, bounds, the deadline and cancellation.
//!
//! A client that closes its connection drops the handler, which abandons the provider call and frees the session.
//! Logs hold the method, route, status and duration only.
//! A connection that sends no complete request headers in time is closed, and only so many may be open at once, because anyone who can reach the port can open one.
use crate::{
    config::ServiceConfig,
    contract::{ChatReply, ChatRequest, ErrorCode, ErrorReply, SessionReply, SessionRequest, BODY_LIMIT},
    provider::{Provider, ProviderError},
    readiness::Readiness,
};
use alloc::sync::Arc;
use axum::{
    body::{Body, BodyDataStream},
    extract::{Request, State},
    http::{
        header::{
            ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_MAX_AGE, ALLOW, AUTHORIZATION,
            CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, ORIGIN, RETRY_AFTER, VARY,
        },
        HeaderMap, HeaderValue, Method, StatusCode,
    },
    response::{IntoResponse, Response},
    Json, Router,
};
use core::{
    fmt,
    future::{ready, Future},
    pin::pin,
    time::Duration,
};
use futures::StreamExt;
use hyper::server::conn::http1;
use hyper_util::{
    rt::{TokioIo, TokioTimer},
    server::graceful::GracefulShutdown,
    service::TowerToHyperService,
};
use secrecy::ExposeSecret;
use session::{BearerDigest, Sessions};
use std::{
    io,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Instant,
};
use strum::Display;
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{OwnedSemaphorePermit, Semaphore},
    time,
};
use tracing::{debug, info, warn};
pub(crate) mod session;

/// Pause after the listener fails, for example because the process has no file descriptor left.
const ACCEPT_PAUSE: Duration = Duration::from_secs(1);
/// Most bytes read and dropped from a refused body.
const DISCARD_LIMIT: usize = 1024 * 1024;
/// Longest time spent on a refused body.
const DISCARD_TIME: Duration = Duration::from_secs(5);
/// Time that running requests get to finish after a shutdown signal.
const GRACE: Duration = Duration::from_secs(5);
/// Longest wait for complete request headers, also between two requests on one connection.
const HEADER_TIME: Duration = Duration::from_secs(10);
/// Longest bearer accepted, in characters.
const MAX_BEARER: usize = 4096;
/// Most connections open at once. macOS lets a process open 256 files by default. Later connections wait for a free place.
const MAX_CONNECTIONS: usize = 200;
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq)]
enum Route {
    #[strum(serialize = "/v1/chat")]
    Chat,
    #[strum(serialize = "other")]
    Other,
    #[strum(serialize = "/v1/sessions")]
    Sessions,
}
/// The assistant service. Clones share their sessions.
#[derive(Clone)]
pub struct Assistant(Arc<Inner>);
struct Inner {
    config: ServiceConfig,
    provider: Provider,
    sessions: Mutex<Sessions>,
}
/// One request's log line, written when the request ends or its connection closes.
struct LogEntry {
    method: Method,
    route: Route,
    started: Instant,
    status: Option<StatusCode>,
}
/// A session's right to one request at a time, given back on drop.
struct Slot {
    assistant: Assistant,
    session: BearerDigest,
}
impl Assistant {
    /// Create the service
    pub fn new(config: ServiceConfig) -> Result<Self, ProviderError> {
        Provider::new(&config).map(|provider| {
            let sessions = Mutex::new(Sessions::new(config.access(), config.limits));
            Self(Arc::new(Inner { config, provider, sessions }))
        })
    }
    /// Describe the running service in one line for the process that started it
    pub fn readiness(&self, listener: &TcpListener) -> io::Result<Readiness> {
        let provider = self.0.config.description.provenance.provider;
        listener.local_addr().map(|address| Readiness::new(address, provider))
    }
    /// Answer requests until `shutdown` resolves, then give running requests a few seconds to finish.
    pub async fn serve(self, listener: TcpListener, shutdown: impl Future<Output = ()>) {
        let router = Router::new().fallback(handle).with_state(self);
        let mut http = http1::Builder::new();
        http.timer(TokioTimer::new()).header_read_timeout(HEADER_TIME);
        let connections = GracefulShutdown::new();
        let places = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        let mut shutdown = pin!(shutdown);
        loop {
            let accepted = tokio::select! {
                accepted = accept(&listener, &places) => accepted,
                () = &mut shutdown => break,
            };
            if let Some((stream, place)) = accepted {
                let service = TowerToHyperService::new(router.clone());
                let connection = connections.watch(http.serve_connection(TokioIo::new(stream), service));
                tokio::spawn(async move {
                    if let Err(why) = connection.await {
                        debug!("Assistant connection ended early: {why}");
                    }
                    drop(place);
                });
            }
        }
        drop(listener);
        let _ = time::timeout(GRACE, connections.shutdown()).await;
    }
    async fn chat(&self, headers: &HeaderMap, body: Body) -> Response {
        let opened = self.sessions().begin(bearer(headers), Instant::now());
        match opened {
            | Ok(session) => {
                let _slot = Slot {
                    assistant: self.clone(),
                    session,
                };
                time::timeout(self.deadline(), self.reply(body))
                    .await
                    .unwrap_or_else(|_| ErrorReply::from(ErrorCode::Timeout).into_response())
            }
            | Err(refusal) => refuse(refusal, body),
        }
    }
    async fn create_session(&self, headers: &HeaderMap, body: Body) -> Response {
        let authorized = self.sessions().authorize(bearer(headers), Instant::now());
        match authorized {
            | Ok(()) => {
                let sent = time::timeout(self.deadline(), read(body)).await.ok().flatten();
                match sent.and_then(|body| SessionRequest::parse(&body)) {
                    | Some(SessionRequest {}) => self.open_session(),
                    | None => ErrorReply::from(ErrorCode::InvalidRequest).into_response(),
                }
            }
            | Err(refusal) => refuse(refusal, body),
        }
    }
    fn deadline(&self) -> Duration {
        Duration::from_millis(self.0.config.limits.deadline_ms.into())
    }
    fn open_session(&self) -> Response {
        match session::generate_bearer() {
            | Ok(session) => {
                let opened = self.sessions().open(session.expose_secret(), Instant::now());
                let reply = opened.map(|()| SessionReply {
                    expires_in: self.0.config.limits.session_seconds,
                    service: self.0.config.description.clone(),
                    session: session.expose_secret().to_string(),
                });
                match reply {
                    | Ok(reply) => (StatusCode::CREATED, Json(reply)).into_response(),
                    | Err(refusal) => refusal.into_response(),
                }
            }
            | Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
    async fn reply(&self, body: Body) -> Response {
        match read(body).await.and_then(|body| ChatRequest::parse(&body)) {
            | Some(request) => match self.0.provider.answer(&request).await {
                | Ok(answer) => {
                    let answer = answer.with_applicable_proposals(&request);
                    let provenance = self.0.config.description.provenance.clone();
                    Json(ChatReply { answer, provenance }).into_response()
                }
                | Err(why) => {
                    warn!("Assistant provider failed: {why}");
                    ErrorReply::from(ErrorCode::ProviderFailed).into_response()
                }
            },
            | None => ErrorReply::from(ErrorCode::InvalidRequest).into_response(),
        }
    }
    fn sessions(&self) -> MutexGuard<'_, Sessions> {
        self.0.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
impl fmt::Debug for Assistant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Assistant").field(&self.0.config).finish()
    }
}
impl From<ErrorCode> for ErrorReply {
    fn from(error: ErrorCode) -> Self {
        Self { error, retry_after: None }
    }
}
impl IntoResponse for ErrorReply {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.error.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let retry = self.retry_after.map(|seconds| [(RETRY_AFTER, HeaderValue::from(seconds))]);
        match retry {
            | Some(retry) => (status, retry, Json(self)).into_response(),
            | None => (status, Json(self)).into_response(),
        }
    }
}
impl Drop for LogEntry {
    fn drop(&mut self) {
        let status = self
            .status
            .map_or_else(|| "499 cancelled".to_string(), |status| status.as_u16().to_string());
        // Any token is a valid method name, so an unusual one could carry text into the log.
        let method = if self.method == Method::POST || self.method.is_safe() {
            self.method.as_str()
        } else {
            "other"
        };
        info!("{method} {} {status} {}ms", self.route, self.started.elapsed().as_millis());
    }
}
impl From<&str> for Route {
    fn from(path: &str) -> Self {
        match path {
            | "/v1/chat" => Self::Chat,
            | "/v1/sessions" => Self::Sessions,
            | _ => Self::Other,
        }
    }
}
impl Drop for Slot {
    fn drop(&mut self) {
        self.assistant.sessions().finish(&self.session, Instant::now());
    }
}
/// Wait for a free place, then for a connection. Returns nothing when the listener fails, which one client can cause.
async fn accept(listener: &TcpListener, places: &Arc<Semaphore>) -> Option<(TcpStream, OwnedSemaphorePermit)> {
    let place = Arc::clone(places).acquire_owned().await.ok();
    match listener.accept().await {
        | Ok((stream, _)) => place.map(|place| (stream, place)),
        | Err(why) => {
            let is_client = matches!(why.kind(), io::ErrorKind::ConnectionAborted | io::ErrorKind::ConnectionReset);
            if !is_client {
                warn!("Assistant service cannot accept a connection: {why}");
                time::sleep(ACCEPT_PAUSE).await;
            }
            None
        }
    }
}
/// Return the bearer token of a request.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|token| (1..=MAX_BEARER).contains(&token.len()) && token.bytes().all(|byte| byte.is_ascii_graphic()))
}
/// Read and drop the rest of a body in the background, within bounds.
///
/// Closing a connection with unread data resets it, and the client can lose the reply it was sent.
fn discard(body: BodyDataStream) {
    let dropped = body.scan(0_usize, |seen, chunk| {
        *seen = seen.saturating_add(chunk.map_or(usize::MAX, |chunk| chunk.len()));
        ready((*seen <= DISCARD_LIMIT).then_some(()))
    });
    tokio::spawn(time::timeout(DISCARD_TIME, dropped.for_each(|()| ready(()))));
}
async fn handle(State(assistant): State<Assistant>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let route = Route::from(parts.uri.path());
    let mut entry = LogEntry {
        method: parts.method.clone(),
        route,
        started: Instant::now(),
        status: None,
    };
    let origin = parts.headers.get(ORIGIN);
    let is_allowed = |origin: &HeaderValue| origin.to_str().is_ok_and(|origin| assistant.0.config.origins().contains(origin));
    let mut response = if !origin.is_none_or(is_allowed) {
        refuse(ErrorCode::OriginForbidden, body)
    } else if route == Route::Other {
        refuse(ErrorCode::NotFound, body)
    } else if parts.method == Method::OPTIONS {
        preflight()
    } else if parts.method != Method::POST {
        ([(ALLOW, "POST, OPTIONS")], refuse(ErrorCode::MethodNotAllowed, body)).into_response()
    } else if !has_bounded_length(&parts.headers) {
        refuse(ErrorCode::PayloadTooLarge, body)
    } else if !is_json(&parts.headers) {
        refuse(ErrorCode::UnsupportedMediaType, body)
    } else if route == Route::Sessions {
        assistant.create_session(&parts.headers, body).await
    } else {
        assistant.chat(&parts.headers, body).await
    };
    let headers = response.headers_mut();
    headers.insert(VARY, HeaderValue::from_static("Origin"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Some(origin) = origin.filter(|origin| is_allowed(origin)) {
        headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin.clone());
    }
    entry.status = Some(response.status());
    response
}
/// Whether the declared body length, if any, is within the limit.
fn has_bounded_length(headers: &HeaderMap) -> bool {
    headers.get(CONTENT_LENGTH).is_none_or(|value| {
        let length = value.to_str().ok().and_then(|value| value.parse::<usize>().ok());
        length.is_some_and(|length| length <= BODY_LIMIT)
    })
}
fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim_end().eq_ignore_ascii_case("application/json"))
}
fn preflight() -> Response {
    let headers = [
        (ACCESS_CONTROL_ALLOW_METHODS, "POST"),
        (ACCESS_CONTROL_ALLOW_HEADERS, "authorization, content-type"),
        (ACCESS_CONTROL_MAX_AGE, "600"),
    ];
    (StatusCode::NO_CONTENT, headers).into_response()
}
/// Read a whole body, or return `None` when it is over the limit or the connection fails.
async fn read(body: Body) -> Option<Vec<u8>> {
    let mut stream = body.into_data_stream();
    let mut bytes = Vec::new();
    loop {
        match stream.next().await {
            | Some(Ok(chunk)) if bytes.len().saturating_add(chunk.len()) > BODY_LIMIT => {
                discard(stream);
                break None;
            }
            | Some(Ok(chunk)) => bytes.extend_from_slice(&chunk),
            | None => break Some(bytes),
            | Some(Err(_)) => break None,
        }
    }
}
/// Refuse a request without waiting for its body.
fn refuse(reason: impl Into<ErrorReply>, body: Body) -> Response {
    discard(body.into_data_stream());
    reason.into().into_response()
}

#[cfg(test)]
mod tests;
