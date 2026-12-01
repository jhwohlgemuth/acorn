//! Authenticated, bounded bot observation without queue or management authority.
use super::{RouterState, StateSnapshot};
use crate::io::{api::Secret, ApiResult};
use acorn_core::util::constant_time_eq;
use alloc::sync::Arc;
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode, Uri},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    Json,
};
use color_eyre::eyre::eyre;
use core::{convert::Infallible, time::Duration};
use fluent_uri::Uri as ParsedUri;
use futures::stream;
use secrecy::ExposeSecret;
use tokio::{
    sync::Semaphore,
    time::{sleep, Instant},
};

#[derive(Clone)]
pub(super) struct Access {
    origins: Vec<String>,
    streams: Arc<Semaphore>,
    token: Option<Secret>,
}
impl Access {
    fn authorize(&self, headers: &HeaderMap, uri: &Uri) -> Result<HeaderMap, StatusCode> {
        self.origin(headers).and_then(|response| {
            let supplied = headers
                .get(header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.strip_prefix("Bearer "));

            let authorized_observation = headers.get_all(header::AUTHORIZATION).iter().count() == 1
                && self
                    .token
                    .as_ref()
                    .zip(supplied)
                    .is_some_and(|(expected, received)| constant_time_eq(expected.expose_secret().as_bytes(), received.as_bytes()));
            if uri.query().is_some() {
                Err(StatusCode::BAD_REQUEST)
            } else if authorized_observation {
                Ok(response)
            } else {
                Err(StatusCode::UNAUTHORIZED)
            }
        })
    }
    pub(super) fn new(token: Option<String>, origins: Vec<String>) -> ApiResult<Self> {
        let valid_origin = |origin: &String| {
            origin.len() <= 2048
                && ParsedUri::parse(origin.as_str()).is_ok_and(|uri| {
                    matches!(uri.scheme().as_str(), "https" | "http")
                        && uri.authority().is_some_and(|authority| !authority.as_str().contains('@'))
                        && uri.path().as_str().is_empty()
                        && uri.query().is_none()
                        && uri.fragment().is_none()
                })
        };

        let invalid_observation_token = token
            .as_ref()
            .is_some_and(|token| token.len() < 32 || token.len() > 4096 || !token.bytes().all(|byte| byte.is_ascii_graphic()));
        if invalid_observation_token {
            Err(eyre!("Bot observation token must contain 32–4096 non-whitespace ASCII characters"))
        } else if origins.len() > 16 || origins.iter().any(|origin| !valid_origin(origin)) || (token.is_none() && !origins.is_empty()) {
            Err(eyre!(
                "Configure a bot observation token and at most 16 exact HTTP(S) browser origins without paths"
            ))
        } else {
            Ok(Self {
                origins,
                token: token.map(Secret::from),
                ..Self::default()
            })
        }
    }
    fn origin(&self, headers: &HeaderMap) -> Result<HeaderMap, StatusCode> {
        let mut response = HeaderMap::new();
        response.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        response.insert(header::VARY, HeaderValue::from_static("Origin"));
        let origin = headers.get(header::ORIGIN);
        let allowed_origin = origin.is_some_and(|origin| {
            headers.get_all(header::ORIGIN).iter().count() == 1
                && origin
                    .to_str()
                    .ok()
                    .is_some_and(|origin| self.origins.iter().any(|allowed| allowed == origin))
        });
        match origin {
            | None => Ok(response),
            | Some(origin) if allowed_origin => {
                response.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin.clone());
                Ok(response)
            }
            | Some(_) => Err(StatusCode::FORBIDDEN),
        }
    }
}
impl Default for Access {
    fn default() -> Self {
        Self {
            origins: Vec::new(),
            streams: Arc::new(Semaphore::new(16)),
            token: None,
        }
    }
}
pub(super) async fn events(State(state): State<RouterState>, headers: HeaderMap, uri: Uri) -> Response {
    let authorized_stream = state.observation.authorize(&headers, &uri).and_then(|headers| {
        Arc::clone(&state.observation.streams)
            .try_acquire_owned()
            .map(|permit| (headers, permit))
            .map_err(|_| StatusCode::TOO_MANY_REQUESTS)
    });
    match authorized_stream {
        | Ok((headers, permit)) => {
            let events = stream::unfold(
                (state, permit, None::<String>, Instant::now()),
                |(state, permit, previous, started)| async move {
                    let mut first = previous.is_none();
                    loop {
                        if !first {
                            sleep(Duration::from_secs(1)).await;
                        }
                        first = false;
                        if started.elapsed() >= Duration::from_secs(900) {
                            break None;
                        }

                        let snapshot_event = snapshot(&state)
                            .ok()
                            .and_then(|value| serde_json::to_string(&value).ok())
                            .filter(|value| value.len() <= 16 * 1024);
                        match snapshot_event {
                            | Some(value) if previous.as_ref() != Some(&value) => {
                                let event = Event::default().event("state").data(value.clone());
                                break Some((Ok::<_, Infallible>(event), (state, permit, Some(value), started)));
                            }
                            | Some(_) => {}
                            | None => break None,
                        }
                    }
                },
            );
            (
                headers,
                Sse::new(events).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("heartbeat")),
            )
                .into_response()
        }
        | Err(status) => refusal(&state, &headers, status),
    }
}
pub(super) async fn preflight(State(state): State<RouterState>, headers: HeaderMap, uri: Uri) -> Response {
    let origin_headers = state.observation.origin(&headers);
    let valid_preflight = origin_headers.is_ok()
        && state.observation.token.is_some()
        && uri.query().is_none()
        && headers.contains_key(header::ORIGIN)
        && headers.get(header::ACCESS_CONTROL_REQUEST_METHOD).is_some_and(|value| value == "GET")
        && headers.get(header::ACCESS_CONTROL_REQUEST_HEADERS).is_none_or(|value| {
            value.to_str().ok().is_some_and(|value| {
                value
                    .split(',')
                    .all(|name| matches!(name.trim().to_ascii_lowercase().as_str(), "authorization" | "accept"))
            })
        });
    match origin_headers {
        | Ok(mut response) if valid_preflight => {
            response.insert(header::ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static("GET"));
            response.insert(header::ACCESS_CONTROL_ALLOW_HEADERS, HeaderValue::from_static("Authorization, Accept"));
            (StatusCode::NO_CONTENT, response).into_response()
        }
        | Ok(_) => StatusCode::FORBIDDEN.into_response(),
        | Err(status) => refusal(&state, &headers, status),
    }
}
fn refusal(state: &RouterState, headers: &HeaderMap, status: StatusCode) -> Response {
    (status, state.observation.origin(headers).unwrap_or_default()).into_response()
}
fn snapshot(state: &RouterState) -> Result<StateSnapshot, StatusCode> {
    state.bot.lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE).and_then(|bot| {
        state.webhook.state().map_err(|_| StatusCode::SERVICE_UNAVAILABLE).map(|webhook| {
            let value = bot.snapshot(webhook);
            StateSnapshot {
                after: value.after.chars().take(128).collect(),
                last_error: value.last_error.map(|_| "Bot operation failed; inspect local logs".into()),
                ..value
            }
        })
    })
}
pub(super) async fn state(State(state): State<RouterState>, headers: HeaderMap, uri: Uri) -> Response {
    let authorized_snapshot = state
        .observation
        .authorize(&headers, &uri)
        .and_then(|headers| snapshot(&state).map(|snapshot| (headers, snapshot)));
    match authorized_snapshot {
        | Ok((headers, snapshot)) => (headers, Json(snapshot)).into_response(),
        | Err(status) => refusal(&state, &headers, status),
    }
}
