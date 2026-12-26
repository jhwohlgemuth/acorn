//! In-memory sessions: the access exchange, idle expiry, the session cap and both rate limits.
//!
//! Bearers are held as SHA-256 digests. Every method takes the current time, so the rules can be tested without waiting.
use crate::contract::{ErrorCode, ErrorReply};
use acorn_acre::AssistantLimits;
use acorn_core::util::constant_time_eq;
use alloc::collections::VecDeque;
use core::time::Duration;
use data_encoding::BASE64URL_NOPAD;
use ring::{
    digest::{digest, SHA256},
    rand::{SecureRandom, SystemRandom},
};
use secrecy::{ExposeSecret, SecretString};
use std::{collections::HashMap, time::Instant};

/// Seconds a caller is told to wait while its session is answering.
const BUSY_RETRY: u64 = 5;
/// Longest wait reported to a caller, in seconds.
const MAX_RETRY: u64 = 3600;
/// Period over which requests are counted.
const WINDOW: Duration = Duration::from_secs(60);
/// SHA-256 digest of a bearer.
pub(super) type BearerDigest = Vec<u8>;
/// Times of recent requests, oldest first.
#[derive(Debug, Default)]
struct Hits(VecDeque<Instant>);
#[derive(Debug)]
struct Session {
    busy: bool,
    hits: Hits,
    used: Instant,
}
/// Open sessions and the access bearer that creates them.
#[derive(Debug)]
pub(super) struct Sessions {
    access: BearerDigest,
    access_hits: Hits,
    limits: AssistantLimits,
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
impl Sessions {
    /// Check the access bearer and count the attempt.
    pub(super) fn authorize(&mut self, bearer: Option<&str>, now: Instant) -> Result<(), ErrorReply> {
        self.prune(now);
        if bearer.is_some_and(|bearer| constant_time_eq(hash(bearer), &self.access)) {
            self.access_hits.admit(self.limits.access_rate, now)
        } else {
            Err(ErrorReply::from(ErrorCode::Unauthenticated))
        }
    }
    /// Mark the bearer's session busy, or say why it cannot answer.
    pub(super) fn begin(&mut self, bearer: Option<&str>, now: Instant) -> Result<BearerDigest, ErrorReply> {
        self.prune(now);
        let limit = self.limits.session_rate;
        let key = bearer.map(hash).unwrap_or_default();
        let busy = ErrorReply {
            error: ErrorCode::Busy,
            retry_after: Some(BUSY_RETRY),
        };
        match self.open.get_mut(&key) {
            | Some(session) if session.busy => Err(busy),
            | Some(session) => {
                let admitted = session.hits.admit(limit, now);
                session.busy = admitted.is_ok();
                admitted.map(|()| key)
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
            access_hits: Hits::default(),
            limits,
            open: HashMap::new(),
        }
    }
    /// Open a session for `bearer`. At the cap, the session that has been idle longest makes room.
    pub(super) fn open(&mut self, bearer: &str, now: Instant) -> Result<(), ErrorReply> {
        let cap = usize::try_from(self.limits.max_sessions).unwrap_or(usize::MAX);
        if self.open.len() >= cap {
            let idle = self.open.iter().filter(|(_, session)| !session.busy);
            let oldest = idle.min_by_key(|(_, session)| session.used).map(|(key, _)| key.clone());
            oldest.and_then(|key| self.open.remove(&key));
        }
        if self.open.len() >= cap {
            Err(rate_limited(Duration::ZERO))
        } else {
            self.open.insert(
                hash(bearer),
                Session {
                    busy: false,
                    hits: Hits::default(),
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
