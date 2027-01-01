//! HTTP boundary: exact-origin CORS, bearer sessions, bounds, the deadline and cancellation.
//!
//! A client that closes its connection drops the handler, which abandons the provider call and frees the session.
//! Logs hold the method, route, status and duration only.
//! A connection that sends no complete request headers in time is closed, and only so many may be open at once, because anyone who can reach the port can open one.
use crate::{
    config::ServiceConfig,
    contract::{profile, ChatReply, ChatRequest, ErrorCode, ErrorReply, ServiceDescription, SessionReply, SessionRequest},
    profile::{Profile, Profiles},
    provider::{Oakley, Provider, ProviderError},
    readiness::Readiness,
    util::constants::{
        server::{ACCEPT_PAUSE, DISCARD_TIME, GRACE, HEADER_TIME, MAX_BEARER, MAX_CONNECTIONS},
        tool::LOOKUP_NOTICE,
    },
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
use session::{BearerDigest, Scope, Sessions};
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
    oakley: Oakley,
    profiles: Profiles,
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
        let oakley = Provider::new(&config, config.agent.clone()).and_then(Oakley::new);
        let answering = oakley.and_then(|oakley| Profiles::new(&config).map(|profiles| (oakley, profiles)));
        answering.map(|(oakley, profiles)| {
            let sessions = Mutex::new(Sessions::new(config.access(), config.limits));
            Self(Arc::new(Inner {
                config,
                oakley,
                profiles,
                sessions,
            }))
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
            | Ok((session, Scope::Oakley)) => self.within(self.deadline(), session, self.reply(body)).await,
            | Ok((session, Scope::Profile(profile))) => self.within(profile.deadline(), session, self.profile_reply(&profile, body)).await,
            | Err(refusal) => self.refuse(refusal, body),
        }
    }
    async fn create_session(&self, headers: &HeaderMap, body: Body) -> Response {
        let authorized = self.sessions().authorize(bearer(headers), Instant::now());
        match authorized {
            | Ok(()) => {
                let sent = time::timeout(HEADER_TIME, self.read(body)).await.ok().flatten();
                let request = sent.and_then(|body| SessionRequest::parse(&body));
                let is_app = request.as_ref().is_none_or(|request| request.profile.is_some());
                let admitted = self.sessions().admit(is_app, Instant::now());
                match (admitted, request) {
                    | (Ok(()), Some(SessionRequest { profile: None })) => self.open_session(Scope::Oakley),
                    | (Ok(()), Some(SessionRequest { profile: Some(name) })) => match self.0.profiles.find(&name) {
                        | Some(profile) => self.open_session(Scope::Profile(profile)),
                        | None => ErrorReply::from(ErrorCode::UnknownProfile).into_response(),
                    },
                    | (Ok(()), None) => ErrorReply::from(ErrorCode::InvalidRequest).into_response(),
                    | (Err(refusal), _) => refusal.into_response(),
                }
            }
            | Err(refusal) => self.refuse(refusal, body),
        }
    }
    /// Return the deadline of Oakley. Each profile has its own.
    fn deadline(&self) -> Duration {
        Duration::from_millis(self.0.config.limits.deadline_ms.into())
    }
    /// Read and drop the rest of a body in the background, within bounds.
    ///
    /// Closing a connection with unread data resets it, and the client can lose the reply it was sent. Twice the largest body is
    /// read, so a client that sends a little too much can read why.
    fn discard(&self, body: BodyDataStream) {
        let limit = self.0.config.body_limit().saturating_mul(2);
        let dropped = body.scan(0_usize, move |seen, chunk| {
            *seen = seen.saturating_add(chunk.map_or(usize::MAX, |chunk| chunk.len()));
            ready((*seen <= limit).then_some(()))
        });
        tokio::spawn(time::timeout(DISCARD_TIME, dropped.for_each(|()| ready(()))));
    }
    fn open_session(&self, scope: Scope) -> Response {
        let profile = match &scope {
            | Scope::Oakley => None,
            | Scope::Profile(profile) => Some(profile.description.clone()),
        };
        let configured = self.0.config.description.clone();
        let service = if profile.as_ref().is_some_and(|profile| profile.lookups) {
            ServiceDescription {
                data_handling: format!("{} {LOOKUP_NOTICE}", configured.data_handling),
                ..configured
            }
        } else {
            configured
        };
        match session::generate_bearer() {
            | Ok(session) => {
                let opened = self.sessions().open(session.expose_secret(), scope, Instant::now());
                match opened {
                    | Ok(()) => {
                        let reply = SessionReply {
                            expires_in: self.0.config.limits.session_seconds,
                            profile,
                            service,
                            session: session.expose_secret().to_string(),
                        };
                        (StatusCode::CREATED, Json(reply)).into_response()
                    }
                    | Err(refusal) => refusal.into_response(),
                }
            }
            | Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
    async fn profile_reply(&self, profile: &Profile, body: Body) -> Response {
        let sent = self.read(body).await;
        match sent.and_then(|body| profile::ChatRequest::parse(&body, &profile.description)) {
            | Some(request) => match profile.answer(&request).await {
                | Ok(answer) => {
                    let provenance = self.0.config.description.provenance.clone();
                    Json(profile::ChatReply { answer, provenance }).into_response()
                }
                | Err(why) => {
                    warn!("Assistant profile gave no answer: {why}");
                    ErrorReply::from(ErrorCode::from(&why)).into_response()
                }
            },
            | None => ErrorReply::from(ErrorCode::InvalidRequest).into_response(),
        }
    }
    /// Read a whole body, or return `None` when it is over the limit or the connection fails.
    async fn read(&self, body: Body) -> Option<Vec<u8>> {
        let limit = self.0.config.body_limit();
        let mut stream = body.into_data_stream();
        let mut bytes = Vec::new();
        loop {
            match stream.next().await {
                | Some(Ok(chunk)) if bytes.len().saturating_add(chunk.len()) > limit => {
                    self.discard(stream);
                    break None;
                }
                | Some(Ok(chunk)) => bytes.extend_from_slice(&chunk),
                | None => break Some(bytes),
                | Some(Err(_)) => break None,
            }
        }
    }
    /// Refuse a request without waiting for its body.
    fn refuse(&self, reason: impl Into<ErrorReply>, body: Body) -> Response {
        self.discard(body.into_data_stream());
        reason.into().into_response()
    }
    async fn reply(&self, body: Body) -> Response {
        let sent = self.read(body).await;
        match sent.and_then(|body| ChatRequest::parse(&body)) {
            | Some(request) => match self.0.oakley.answer(&request).await {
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
    /// Wait for `reply` until `deadline`, and free `session` afterwards, also when the client is gone.
    async fn within(&self, deadline: Duration, session: BearerDigest, reply: impl Future<Output = Response>) -> Response {
        let _slot = Slot {
            assistant: self.clone(),
            session,
        };
        time::timeout(deadline, reply)
            .await
            .unwrap_or_else(|_| ErrorReply::from(ErrorCode::Timeout).into_response())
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
        assistant.refuse(ErrorCode::OriginForbidden, body)
    } else if route == Route::Other {
        assistant.refuse(ErrorCode::NotFound, body)
    } else if parts.method == Method::OPTIONS {
        preflight()
    } else if parts.method != Method::POST {
        ([(ALLOW, "POST, OPTIONS")], assistant.refuse(ErrorCode::MethodNotAllowed, body)).into_response()
    } else if !has_bounded_length(&parts.headers, assistant.0.config.body_limit()) {
        assistant.refuse(ErrorCode::PayloadTooLarge, body)
    } else if !is_json(&parts.headers) {
        assistant.refuse(ErrorCode::UnsupportedMediaType, body)
    } else {
        match route {
            | Route::Chat => assistant.chat(&parts.headers, body).await,
            | Route::Other | Route::Sessions => assistant.create_session(&parts.headers, body).await,
        }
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
/// Whether the declared body length, if any, is within `limit`.
fn has_bounded_length(headers: &HeaderMap, limit: usize) -> bool {
    headers.get(CONTENT_LENGTH).is_none_or(|value| {
        let length = value.to_str().ok().and_then(|value| value.parse::<usize>().ok());
        length.is_some_and(|length| length <= limit)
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

#[cfg(test)]
mod tests;
