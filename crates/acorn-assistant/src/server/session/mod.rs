//! In-memory sessions: the access exchange, idle expiry, the session cap and both rate limits.
//!
//! Bearers are held as SHA-256 digests. Every method takes the current time, so the rules can be tested without waiting.
use crate::{
    contract::{ErrorCode, ErrorReply},
    profile::Profile,
    util::constants::server::{BUSY_RETRY, MAX_APP_REQUESTS, MAX_RETRY, WINDOW},
};
use acorn_acre::AssistantLimits;
use acorn_core::util::constant_time_eq;
use alloc::{collections::VecDeque, sync::Arc};
use core::time::Duration;
use data_encoding::BASE64URL_NOPAD;
use ring::{
    digest::{digest, SHA256},
    rand::{SecureRandom, SystemRandom},
};
use secrecy::{ExposeSecret, SecretString};
use std::{collections::HashMap, time::Instant};

/// SHA-256 digest of a bearer.
pub(super) type BearerDigest = Vec<u8>;
/// Who a session answers, which decides the form of its requests.
#[derive(Clone, Debug)]
pub(super) enum Scope {
    /// Oakley, in the browser workspace.
    Oakley,
    /// An app that opened a profile.
    Profile(Arc<Profile>),
}
/// Times of recent requests, oldest first.
#[derive(Debug, Default)]
struct Hits(VecDeque<Instant>);
#[derive(Debug)]
struct Session {
    busy: bool,
    hits: Hits,
    scope: Scope,
    used: Instant,
}
/// Open sessions and the access bearer that creates them.
///
/// Oakley and the other apps share the bearer. Each has limits of its own, so that neither can lock the other out.
#[derive(Debug)]
pub(super) struct Sessions {
    access: BearerDigest,
    /// Sessions that apps asked for.
    app_hits: Hits,
    limits: AssistantLimits,
    /// Sessions that Oakley asked for.
    oakley_hits: Hits,
    open: HashMap<BearerDigest, Session>,
}
impl Hits {
    /// Record a request, or return the seconds to wait when `limit` requests were made in the last minute.
    fn admit(&mut self, limit: u32, now: Instant) -> Result<(), ErrorReply> {
        self.0.retain(|time| now.saturating_duration_since(*time) < WINDOW);
        let is_full = u32::try_from(self.0.len()).map_or(true, |count| count >= limit);
        let oldest = self.0.front().filter(|_| is_full);
        match oldest {
            | Some(oldest) => Err(rate_limited(WINDOW.saturating_sub(now.saturating_duration_since(*oldest)))),
            | None => {
                self.0.push_back(now);
                Ok(())
            }
        }
    }
}
impl Scope {
    /// Whether the session belongs to an app other than Oakley.
    const fn is_app(&self) -> bool {
        matches!(self, Self::Profile(_))
    }
}
impl Sessions {
    /// Count a request for a session of an app, or of Oakley, against the limit of its own.
    pub(super) fn admit(&mut self, is_app: bool, now: Instant) -> Result<(), ErrorReply> {
        let hits = if is_app { &mut self.app_hits } else { &mut self.oakley_hits };
        hits.admit(self.limits.access_rate, now)
    }
    /// Check the access bearer.
    pub(super) fn authorize(&mut self, bearer: Option<&str>, now: Instant) -> Result<(), ErrorReply> {
        self.prune(now);
        if bearer.is_some_and(|bearer| constant_time_eq(hash(bearer), &self.access)) {
            Ok(())
        } else {
            Err(ErrorReply::from(ErrorCode::Unauthenticated))
        }
    }
    /// Mark the bearer's session busy and say whom it answers, or say why it cannot answer.
    pub(super) fn begin(&mut self, bearer: Option<&str>, now: Instant) -> Result<(BearerDigest, Scope), ErrorReply> {
        self.prune(now);
        let limit = self.limits.session_rate;
        let asking = self.open.values().filter(|session| session.busy && session.scope.is_app()).count();
        let key = bearer.map(hash).unwrap_or_default();
        let busy = ErrorReply {
            error: ErrorCode::Busy,
            retry_after: Some(BUSY_RETRY),
        };
        match self.open.get_mut(&key) {
            | Some(session) if session.busy || (session.scope.is_app() && asking >= MAX_APP_REQUESTS) => Err(busy),
            | Some(session) => {
                let admitted = session.hits.admit(limit, now);
                session.busy = admitted.is_ok();
                admitted.map(|()| (key, session.scope.clone()))
            }
            | None => Err(ErrorReply::from(ErrorCode::Unauthenticated)),
        }
    }
    /// Release a session after its request ends and restart its idle time.
    pub(super) fn finish(&mut self, key: &BearerDigest, now: Instant) {
        if let Some(session) = self.open.get_mut(key) {
            session.busy = false;
            session.used = now;
        }
    }
    pub(super) fn new(access: &SecretString, limits: AssistantLimits) -> Self {
        Self {
            access: hash(access.expose_secret()),
            app_hits: Hits::default(),
            limits,
            oakley_hits: Hits::default(),
            open: HashMap::new(),
        }
    }
    /// Open a session for `bearer`. Oakley and the other apps each have the whole cap. At the cap, the session of the same kind that
    /// has been idle longest makes room.
    pub(super) fn open(&mut self, bearer: &str, scope: Scope, now: Instant) -> Result<(), ErrorReply> {
        let cap = usize::try_from(self.limits.max_sessions).unwrap_or(usize::MAX);
        let is_same = |session: &Session| session.scope.is_app() == scope.is_app();
        if self.open.values().filter(|session| is_same(session)).count() >= cap {
            let idle = self.open.iter().filter(|(_, session)| !session.busy && is_same(session));
            let oldest = idle.min_by_key(|(_, session)| session.used).map(|(key, _)| key.clone());
            oldest.and_then(|key| self.open.remove(&key));
        }
        if self.open.values().filter(|session| is_same(session)).count() >= cap {
            Err(rate_limited(Duration::ZERO))
        } else {
            self.open.insert(
                hash(bearer),
                Session {
                    busy: false,
                    hits: Hits::default(),
                    scope,
                    used: now,
                },
            );
            Ok(())
        }
    }
    fn prune(&mut self, now: Instant) {
        let idle = Duration::from_secs(self.limits.session_seconds.into());
        self.open
            .retain(|_, session| session.busy || now.saturating_duration_since(session.used) < idle);
    }
}
/// Create an opaque 256-bit bearer of 43 base64url characters
pub fn generate_bearer() -> Result<SecretString, ring::error::Unspecified> {
    let mut bytes = [0_u8; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map(|()| SecretString::from(BASE64URL_NOPAD.encode(&bytes)))
}
fn hash(bearer: &str) -> BearerDigest {
    digest(&SHA256, bearer.as_bytes()).as_ref().to_vec()
}
fn rate_limited(wait: Duration) -> ErrorReply {
    let seconds = u64::try_from(wait.as_millis().div_ceil(1000)).unwrap_or(MAX_RETRY);
    ErrorReply {
        error: ErrorCode::RateLimited,
        retry_after: Some(seconds.clamp(1, MAX_RETRY)),
    }
}

#[cfg(test)]
mod tests;
