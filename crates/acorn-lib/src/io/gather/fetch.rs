//! Bounded asynchronous retrieval of original HTML responses for gather.
//!
//! [`Fetcher::fetch_all`] validates every source and the offline flag before
//! any I/O, then retrieves at most [`FetchPolicy::concurrency`] sources at a
//! time, returning documents in source order. Each hop is resolved and checked
//! against the destination policy, and the connection is pinned to the checked
//! addresses. Redirects are followed manually so every destination is checked.
//!
//! Requests carry no credentials, cookies, or caller headers and ask for an
//! identity encoding; compressed responses are rejected, so no decompression
//! is performed. Only UTF-8 HTML or XHTML responses within the byte limit are
//! accepted. Bodies are returned unmodified for deterministic extraction.
use crate::io::http::policy::{retry_delay, should_retry};
use crate::io::http::HttpMethod;
use crate::util::constants::app::ACORN_USER_AGENT;
use color_eyre::eyre::{eyre, Report};
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use core::num::NonZeroUsize;
use core::time::Duration;
use futures::{stream, StreamExt, TryStreamExt};
use http::header::{ACCEPT, ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_TYPE, ETAG, LAST_MODIFIED, LOCATION};
use http::HeaderMap;
use jiff::Timestamp;
use reqwest::{redirect, Client, Response, Url};
use tokio::net::lookup_host;
use tokio::time::{sleep, timeout};

/// Media types accepted as fetched HTML.
pub const ACCEPTED_MEDIA_TYPES: [&str; 2] = ["application/xhtml+xml", "text/html"];
/// Default largest accepted response body, in bytes.
pub const DEFAULT_MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
/// Which resolved addresses a gather request may connect to.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Destinations {
    /// Also allow loopback, private, link-local and other non-public addresses.
    ///
    /// Intended for local fixtures and explicitly trusted intranet sources.
    AllowPrivate,
    /// Allow only globally routable unicast addresses.
    #[default]
    PublicOnly,
}
/// The result of one request attempt.
enum Step {
    Done(Box<Received>),
    Fail(Report),
    Redirect(Url),
    Retry(Option<HeaderMap>, Report),
}
/// Original response and its retrieval provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FetchedDocument {
    attempts: usize,
    body: String,
    entity_tag: Option<String>,
    final_uri: String,
    last_modified: Option<String>,
    media_type: String,
    redirects: Vec<String>,
    retrieved_at: Timestamp,
    source_uri: String,
    status_code: u16,
}
/// Bounded gather fetcher; holds no credentials or cookies.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Fetcher {
    policy: FetchPolicy,
}
/// Limits applied to every gather fetch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FetchPolicy {
    /// Sources retrieved at the same time; independent of the global thread setting.
    pub concurrency: NonZeroUsize,
    /// Address classes a request may connect to.
    pub destinations: Destinations,
    /// Redirects followed per source.
    pub max_redirects: usize,
    /// Largest accepted response body, in bytes.
    pub max_response_bytes: usize,
    /// Retries per source after the first attempt, for transport errors, timeouts, 408, 429 and 5xx.
    pub max_retries: usize,
    /// Sources accepted by one [`Fetcher::fetch_all`] call.
    pub max_sources: usize,
    /// Connection timeout per attempt.
    pub connect_timeout: Duration,
    /// Total time per attempt, including reading the body.
    pub timeout: Duration,
}
/// One accepted response before provenance is attached.
struct Received {
    body: String,
    entity_tag: Option<String>,
    last_modified: Option<String>,
    media_type: String,
    status_code: u16,
}
impl Destinations {
    fn allows(self, address: IpAddr) -> bool {
        self == Self::AllowPrivate || is_public(address)
    }
    async fn resolve(self, url: &Url) -> Result<Vec<SocketAddr>, Report> {
        let port = url.port_or_known_default().unwrap_or(443);
        let literal = url
            .host_str()
            .map(|host| host.trim_start_matches('[').trim_end_matches(']'))
            .and_then(|host| host.parse::<IpAddr>().ok());
        let resolved = match (literal, url.domain()) {
            | (Some(address), _) => Ok(vec![SocketAddr::new(address, port)]),
            | (None, Some(domain)) => match lookup_host((domain, port)).await {
                | Ok(addresses) => Ok(addresses.collect::<Vec<_>>()),
                | Err(why) => Err(eyre!("Failed to resolve gather source host — {why}")),
            },
            | (None, None) => Err(eyre!("Gather source must name a host")),
        };
        resolved.and_then(|addresses| {
            if addresses.is_empty() {
                Err(eyre!("Gather source host resolved to no addresses"))
            } else if addresses.iter().all(|address| self.allows(address.ip())) {
                Ok(addresses)
            } else {
                Err(eyre!("Gather source resolves to a private or non-public address"))
            }
        })
    }
}
impl FetchedDocument {
    /// Attempts made across all hops, including retries.
    pub const fn attempts(&self) -> usize {
        self.attempts
    }
    /// Original response body, unmodified.
    pub fn body(&self) -> &str {
        &self.body
    }
    /// `ETag` response header, for cache revalidation.
    pub fn entity_tag(&self) -> Option<&str> {
        self.entity_tag.as_deref()
    }
    /// URI of the response that supplied the body.
    pub fn final_uri(&self) -> &str {
        &self.final_uri
    }
    /// `Last-Modified` response header, for cache revalidation.
    pub fn last_modified(&self) -> Option<&str> {
        self.last_modified.as_deref()
    }
    /// Lowercase media type without parameters.
    pub fn media_type(&self) -> &str {
        &self.media_type
    }
    /// Redirect destinations followed, in order.
    pub fn redirects(&self) -> &[String] {
        &self.redirects
    }
    /// Time the response body was fully read.
    pub const fn retrieved_at(&self) -> Timestamp {
        self.retrieved_at
    }
    /// URI the caller requested.
    pub fn source_uri(&self) -> &str {
        &self.source_uri
    }
    /// Final HTTP status code.
    pub const fn status_code(&self) -> u16 {
        self.status_code
    }
}
impl Fetcher {
    async fn attempt(&self, url: &Url, addresses: &[SocketAddr]) -> Step {
        let builder = Client::builder()
            .redirect(redirect::Policy::none())
            .connect_timeout(self.policy.connect_timeout)
            .user_agent(ACORN_USER_AGENT);
        let builder = match url.domain() {
            | Some(domain) => builder.resolve_to_addrs(domain, addresses),
            | None => builder,
        };
        match builder.build() {
            | Ok(client) => {
                let request = client
                    .get(url.clone())
                    .header(ACCEPT, "text/html, application/xhtml+xml")
                    .header(ACCEPT_ENCODING, "identity");
                let exchange = async {
                    match request.send().await {
                        | Ok(response) => self.receive(url, response).await,
                        | Err(why) => Step::Retry(None, eyre!("Gather request failed — {}", why.without_url())),
                    }
                };
                let outcome = timeout(self.policy.timeout, exchange).await;
                match outcome {
                    | Ok(step) => step,
                    | Err(_) => Step::Retry(None, eyre!("Gather request timed out after {} ms", self.policy.timeout.as_millis())),
                }
            }
            | Err(_) => Step::Fail(eyre!("Failed to construct gather HTTP client")),
        }
    }
    /// Retrieve one source; see [`Fetcher::fetch_all`].
    ///
    /// # Errors
    /// As [`Fetcher::fetch_all`] for a single source.
    pub async fn fetch(&self, source: &str, offline: bool) -> Result<FetchedDocument, Report> {
        self.fetch_all(&[source], offline)
            .await
            .and_then(|documents| documents.into_iter().next().ok_or_else(|| eyre!("Gather fetch returned no document")))
    }
    /// Retrieve every source under the policy, in source order.
    ///
    /// # Errors
    /// Fails before any I/O when offline, when no or too many sources are given,
    /// or when any source is not an `http`/`https` URL without credentials.
    /// Fails closed on a forbidden destination, a redirect limit, a status
    /// other than 2xx after retries, a compressed or non-HTML response, a
    /// non-UTF-8 charset or body, an oversized body, or a timeout. No partial
    /// result is returned.
    pub async fn fetch_all(&self, sources: &[impl AsRef<str>], offline: bool) -> Result<Vec<FetchedDocument>, Report> {
        let checked = if offline {
            Err(eyre!("Gather fetching is unavailable offline"))
        } else if sources.is_empty() {
            Err(eyre!("Gather fetching requires at least one source"))
        } else if sources.len() > self.policy.max_sources {
            Err(eyre!("Gather fetching accepts at most {} sources", self.policy.max_sources))
        } else {
            sources
                .iter()
                .map(|source| {
                    Url::parse(source.as_ref().trim())
                        .map_err(|_| eyre!("Invalid gather source URL"))
                        .and_then(checked_url)
                })
                .collect::<Result<Vec<_>, _>>()
        };
        match checked {
            | Ok(urls) => {
                stream::iter(urls)
                    .map(|url| self.fetch_source(url))
                    .buffered(self.policy.concurrency.get())
                    .try_collect()
                    .await
            }
            | Err(why) => Err(why),
        }
    }
    async fn fetch_source(&self, source: Url) -> Result<FetchedDocument, Report> {
        let mut current = source.clone();
        let mut redirects = Vec::new();
        let mut attempts = 0_usize;
        let mut retries = 0_usize;
        loop {
            attempts = attempts.saturating_add(1);
            let step = match self.policy.destinations.resolve(&current).await {
                | Ok(addresses) => self.attempt(&current, &addresses).await,
                | Err(why) => Step::Fail(why),
            };
            match step {
                | Step::Done(received) => {
                    break Ok(FetchedDocument {
                        attempts,
                        body: received.body,
                        entity_tag: received.entity_tag,
                        final_uri: current.to_string(),
                        last_modified: received.last_modified,
                        media_type: received.media_type,
                        redirects,
                        retrieved_at: Timestamp::now(),
                        source_uri: source.to_string(),
                        status_code: received.status_code,
                    })
                }
                | Step::Redirect(next) if redirects.len() < self.policy.max_redirects => {
                    redirects.push(next.to_string());
                    current = next;
                }
                | Step::Redirect(_) => break Err(eyre!("Gather source exceeded {} redirects", self.policy.max_redirects)),
                | Step::Retry(headers, _) if retries < self.policy.max_retries => {
                    retries = retries.saturating_add(1);
                    sleep(retry_delay(headers.as_ref(), retries, Timestamp::now()).unsigned_abs()).await;
                }
                | Step::Retry(_, why) | Step::Fail(why) => break Err(why),
            }
        }
    }
    /// Return the active policy.
    pub const fn policy(&self) -> FetchPolicy {
        self.policy
    }
    async fn receive(&self, url: &Url, mut response: Response) -> Step {
        let status = response.status();
        let headers = response.headers().clone();
        let text = |name| {
            headers
                .get(name)
                .and_then(|value: &http::HeaderValue| value.to_str().ok())
                .map(str::to_owned)
        };
        let encoding = text(CONTENT_ENCODING).map(|value| value.trim().to_ascii_lowercase());
        let media = text(CONTENT_TYPE).map_or_else(|| Err(eyre!("Gather response has no content type")), |value| media_type(&value));
        let declared_length = response.content_length().unwrap_or_default();
        let maximum = self.policy.max_response_bytes;
        if status.is_redirection() {
            match text(LOCATION) {
                | Some(location) => match url.join(&location) {
                    | Ok(next) => checked_url(next).map_or_else(Step::Fail, Step::Redirect),
                    | Err(_) => Step::Fail(eyre!("Gather redirect location is invalid")),
                },
                | None => Step::Fail(eyre!("Gather redirect has no location")),
            }
        } else if should_retry(&HttpMethod::Get, Some(status.as_u16())) {
            Step::Retry(Some(headers), eyre!("Gather source returned HTTP {status}"))
        } else if !status.is_success() {
            Step::Fail(eyre!("Gather source returned HTTP {status}"))
        } else if encoding.as_deref().is_some_and(|value| value != "identity") {
            Step::Fail(eyre!("Gather responses must not be content-encoded"))
        } else if u64::try_from(maximum).is_ok_and(|maximum| declared_length > maximum) {
            Step::Fail(eyre!("Gather response exceeds {maximum} bytes"))
        } else {
            match media {
                | Ok(media_type) => {
                    let mut body = Vec::new();
                    let read = loop {
                        match response.chunk().await {
                            | Ok(Some(chunk)) if body.len().saturating_add(chunk.len()) > maximum => {
                                break Err(eyre!("Gather response exceeds {maximum} bytes"))
                            }
                            | Ok(Some(chunk)) => body.extend_from_slice(&chunk),
                            | Ok(None) => break Ok(body),
                            | Err(_) => break Err(eyre!("Gather response body transport failed")),
                        }
                    };
                    let decoded = read.and_then(|body| String::from_utf8(body).map_err(|_| eyre!("Gather response body is not valid UTF-8")));
                    match decoded {
                        | Ok(body) => {
                            let received = Received {
                                body,
                                entity_tag: text(ETAG),
                                last_modified: text(LAST_MODIFIED),
                                media_type,
                                status_code: status.as_u16(),
                            };
                            Step::Done(Box::new(received))
                        }
                        | Err(why) => Step::Fail(why),
                    }
                }
                | Err(why) => Step::Fail(why),
            }
        }
    }
    /// Create a fetcher with explicit limits.
    pub const fn with_policy(policy: FetchPolicy) -> Self {
        Self { policy }
    }
}
impl Default for FetchPolicy {
    fn default() -> Self {
        Self {
            concurrency: NonZeroUsize::new(4).unwrap_or(NonZeroUsize::MIN),
            destinations: Destinations::PublicOnly,
            max_redirects: 5,
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
            max_retries: 2,
            max_sources: 64,
            connect_timeout: Duration::from_secs(10),
            timeout: Duration::from_secs(30),
        }
    }
}
fn checked_url(url: Url) -> Result<Url, Report> {
    if !matches!(url.scheme(), "http" | "https") {
        Err(eyre!("Gather sources must use http or https"))
    } else if !url.username().is_empty() || url.password().is_some() {
        Err(eyre!("Gather sources must not embed credentials"))
    } else if url.host_str().is_none_or(str::is_empty) {
        Err(eyre!("Gather source must name a host"))
    } else {
        Ok(url)
    }
}
fn is_public(address: IpAddr) -> bool {
    match address {
        | IpAddr::V4(address) => is_public_v4(address),
        | IpAddr::V6(address) => address.to_ipv4_mapped().map_or_else(|| is_public_v6(address), is_public_v4),
    }
}
fn is_public_v4(address: Ipv4Addr) -> bool {
    let [first, second, third, _] = address.octets();
    let reserved = first == 0
        || first >= 240
        || (first == 100 && (64..128).contains(&second))
        || (first == 192 && second == 0 && third == 0)
        || (first == 198 && (18..20).contains(&second));
    !(reserved
        || address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_broadcast()
        || address.is_documentation()
        || address.is_multicast())
}
fn is_public_v6(address: Ipv6Addr) -> bool {
    let [first, second, ..] = address.segments();
    let unique_local = (first & 0xfe00) == 0xfc00;
    let link_local = (first & 0xffc0) == 0xfe80;
    let documentation = first == 0x2001 && second == 0x0db8;
    !(address.is_unspecified() || address.is_loopback() || address.is_multicast() || unique_local || link_local || documentation)
}
fn media_type(content_type: &str) -> Result<String, Report> {
    let mut parts = content_type.split(';');
    let media_type = parts.next().unwrap_or_default().trim().to_ascii_lowercase();
    let charset = parts.find_map(|parameter| {
        parameter
            .split_once('=')
            .filter(|(name, _)| name.trim().eq_ignore_ascii_case("charset"))
            .map(|(_, value)| value.trim().trim_matches('"').to_ascii_lowercase())
    });
    if !ACCEPTED_MEDIA_TYPES.contains(&media_type.as_str()) {
        Err(eyre!("Gather responses must be HTML or XHTML"))
    } else if charset.is_some_and(|charset| !matches!(charset.as_str(), "utf-8" | "utf8" | "us-ascii")) {
        Err(eyre!("Gather responses must be UTF-8"))
    } else {
        Ok(media_type)
    }
}

#[cfg(test)]
mod tests;
