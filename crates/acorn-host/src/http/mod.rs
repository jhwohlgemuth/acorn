//! Policy-aware asynchronous HTTP transport.
use core::time::Duration;
use futures::StreamExt;
#[cfg(feature = "netrc")]
use reqwest::header::{HeaderMap, HeaderName, AUTHORIZATION, COOKIE, LOCATION, PROXY_AUTHORIZATION};
use reqwest::{Method, Response, StatusCode};
use thiserror::Error;
use url::Url;

#[cfg(feature = "netrc")]
mod netrc;

/// HTTP transport failure with credential-safe diagnostics.
#[derive(Debug, Error)]
pub enum HttpError {
    /// An allow-list entry is malformed.
    #[error("invalid allowed authority: {0}")]
    InvalidAuthority(String),
    /// A request URL is malformed.
    #[error("invalid URL: {0}")]
    InvalidUrl(String),
    /// The request authority is not allowed.
    #[error("remote authority is not allowed: {0}")]
    AuthorityDenied(String),
    /// The native HTTP client could not be constructed.
    #[error("failed to construct HTTP client")]
    ClientBuild,
    /// A request failed before a response was available.
    #[error("HTTP request failed for {url}: {kind}")]
    Request {
        /// Redacted request URL.
        url: String,
        /// Stable failure category.
        kind: &'static str,
    },
    /// A response used a non-success status.
    #[error("HTTP {status} for {url}")]
    Status {
        /// HTTP response status.
        status: StatusCode,
        /// Redacted request URL.
        url: String,
    },
    /// A response exceeded its configured byte limit.
    #[error("HTTP response exceeded {maximum} bytes for {url}")]
    ResponseTooLarge {
        /// Maximum response size.
        maximum: usize,
        /// Redacted request URL.
        url: String,
    },
}
/// HTTP method used by a successful reachability probe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProbeMethod {
    /// The server accepted a HEAD request.
    Head,
    /// The server required a bounded GET fallback.
    Get,
}
/// Exact normalized remote-authority allow list.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AllowedAuthorities(Vec<Authority>);
#[derive(Clone, Debug, Eq, PartialEq)]
struct Authority {
    host: String,
    port: Option<u16>,
}
/// Reqwest-backed HTTP client with immutable request policy.
#[derive(Clone, Debug)]
pub struct HttpClient {
    client: reqwest::Client,
    #[cfg(feature = "netrc")]
    manual_redirect_client: reqwest::Client,
    policy: HttpPolicy,
    #[cfg(feature = "netrc")]
    netrc: Option<netrc::NetrcHttp>,
}
/// Bounded HTTP transport policy.
#[derive(Clone, Debug)]
pub struct HttpPolicy {
    allowed_authorities: AllowedAuthorities,
    connect_timeout: Duration,
    decompressed: bool,
    max_redirects: usize,
    max_response_bytes: usize,
    proxied: bool,
    root_certificates: Vec<reqwest::Certificate>,
    roots_only: bool,
    timeout: Option<Duration>,
    user_agent: String,
}
/// Successful bounded reachability probe result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Probe {
    /// Probe method that produced the successful response.
    pub method: ProbeMethod,
    /// Successful response status.
    pub status: StatusCode,
}
impl AllowedAuthorities {
    /// Parse `HOST` and `HOST:PORT` allow-list entries.
    pub fn parse<I, S>(entries: I) -> Result<Self, HttpError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        entries
            .into_iter()
            .map(|entry| parse_authority(entry.as_ref()))
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }
    /// Return an unrestricted allow list.
    pub fn unrestricted() -> Self {
        Self::default()
    }
    /// Return whether a URL has an exactly allowed authority.
    pub fn allows(&self, url: &Url) -> bool {
        match (self.0.is_empty(), url.host_str().map(normalize_host)) {
            | (true, _) => true,
            | (false, Some(host)) => self.0.iter().any(|allowed| {
                allowed.host == host
                    && match allowed.port {
                        | Some(port) => url.port_or_known_default() == Some(port),
                        | None => url.port().is_none(),
                    }
            }),
            | (false, None) => false,
        }
    }
}
impl HttpClient {
    /// Construct a policy-aware HTTP client.
    pub fn new(policy: HttpPolicy) -> Result<Self, HttpError> {
        #[cfg(feature = "netrc")]
        {
            build_native_client(policy.clone(), true).and_then(|client| {
                build_native_client(policy.clone(), false).map(|manual_redirect_client| Self {
                    client,
                    manual_redirect_client,
                    policy,
                    netrc: None,
                })
            })
        }
        #[cfg(not(feature = "netrc"))]
        {
            build_native_client(policy.clone(), true).map(|client| Self { client, policy })
        }
    }
    /// Construct a client that may send one selected entry to the initial HTTPS origin.
    #[cfg(feature = "netrc")]
    pub fn with_netrc(policy: HttpPolicy, credentials: &crate::netrc::Netrc, initial_url: &str) -> Result<Self, HttpError> {
        netrc::NetrcHttp::new(credentials, initial_url).and_then(|netrc| {
            build_native_client(policy.clone(), false).map(|client| Self {
                manual_redirect_client: client.clone(),
                client,
                policy,
                netrc: Some(netrc),
            })
        })
    }
    /// Download a bounded response body into memory.
    pub async fn get_bytes(&self, url: &str) -> Result<Vec<u8>, HttpError> {
        match self.parse_and_authorize(url) {
            | Ok(parsed) => {
                let diagnostic = redact_url(parsed.as_str());
                match self.response(Method::GET, parsed).await {
                    | Ok(response) => collect_response_bytes(response, diagnostic, self.policy.max_response_bytes).await,
                    | Err(error) => Err(error),
                }
            }
            | Err(error) => Err(error),
        }
    }
    /// Send a request with caller headers while retaining the selected origin's credential policy.
    ///
    /// The caller owns the response body and its streaming limit. Explicit credential headers
    /// take precedence over netrc, and credential headers are removed on origin changes.
    #[cfg(feature = "netrc")]
    pub async fn request_with_headers(&self, method: Method, url: &str, headers: reqwest::header::HeaderMap) -> Result<Response, HttpError> {
        match self.parse_and_authorize(url) {
            | Ok(parsed) => match self.netrc.as_ref() {
                | Some(netrc) => netrc.response(&self.client, &self.policy, method, parsed, &headers, None).await,
                | None => self.response_with_headers(method, parsed, headers).await,
            },
            | Err(error) => Err(error),
        }
    }
    /// Probe a URL with HEAD and a one-byte GET fallback for unsupported HEAD requests.
    pub async fn probe(&self, url: &str) -> Result<Probe, HttpError> {
        match self.parse_and_authorize(url) {
            | Ok(parsed) => {
                let diagnostic = redact_url(parsed.as_str());
                match self.response(Method::HEAD, parsed.clone()).await {
                    | Ok(response) if response.status().is_success() => Ok(Probe {
                        method: ProbeMethod::Head,
                        status: response.status(),
                    }),
                    | Ok(response) if matches!(response.status(), StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED) => {
                        match self.response_with_range(Method::GET, parsed, Some("bytes=0-0")).await {
                            | Ok(response) if response.status().is_success() => Ok(Probe {
                                method: ProbeMethod::Get,
                                status: response.status(),
                            }),
                            | Ok(response) => Err(HttpError::Status {
                                status: response.status(),
                                url: diagnostic,
                            }),
                            | Err(error) => Err(error),
                        }
                    }
                    | Ok(response) => Err(HttpError::Status {
                        status: response.status(),
                        url: diagnostic,
                    }),
                    | Err(error) => Err(error),
                }
            }
            | Err(error) => Err(error),
        }
    }
    pub(crate) fn parse_and_authorize(&self, url: &str) -> Result<Url, HttpError> {
        Url::parse(url)
            .map_err(|_| HttpError::InvalidUrl(redact_url(url)))
            .and_then(|parsed| match parsed.scheme() {
                | "http" | "https" if self.policy.allowed_authorities.allows(&parsed) => Ok(parsed),
                | "http" | "https" => Err(HttpError::AuthorityDenied(redact_url(url))),
                | _ => Err(HttpError::InvalidUrl(redact_url(url))),
            })
    }
    pub(crate) async fn response(&self, method: Method, url: Url) -> Result<Response, HttpError> {
        self.response_with_range(method, url, None).await
    }
    #[cfg(feature = "netrc")]
    async fn response_with_headers(&self, method: Method, url: Url, headers: HeaderMap) -> Result<Response, HttpError> {
        let mut current = url;
        let mut headers = headers;
        let mut method = method;
        let mut redirects = 0_usize;
        loop {
            let diagnostic = redact_url(current.as_str());
            let response = self
                .manual_redirect_client
                .request(method.clone(), current.clone())
                .headers(headers.clone())
                .send()
                .await
                .map_err(|error| request_error(error, &diagnostic));
            match response {
                | Ok(response) if response.status().is_redirection() => {
                    let next = response
                        .headers()
                        .get(LOCATION)
                        .and_then(|value| value.to_str().ok())
                        .and_then(|value| current.join(value).ok());
                    match next {
                        | Some(next)
                            if redirects < self.policy.max_redirects
                                && matches!(next.scheme(), "http" | "https")
                                && self.policy.allowed_authorities.allows(&next) =>
                        {
                            if next.origin() != current.origin() {
                                headers = headers.iter().filter(|(name, _)| !is_credential_header(name)).fold(
                                    HeaderMap::new(),
                                    |mut retained, (name, value)| {
                                        retained.append(name.clone(), value.clone());
                                        retained
                                    },
                                );
                            }
                            method = match (response.status(), &method) {
                                | (StatusCode::SEE_OTHER, _) | (StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND, &Method::POST) => Method::GET,
                                | _ => method,
                            };
                            current = next;
                            redirects = redirects.saturating_add(1);
                        }
                        | _ => {
                            break Err(HttpError::Request {
                                url: diagnostic,
                                kind: "redirect rejected",
                            })
                        }
                    }
                }
                | outcome => break outcome,
            }
        }
    }
    async fn response_with_range(&self, method: Method, url: Url, range: Option<&str>) -> Result<Response, HttpError> {
        let diagnostic = redact_url(url.as_str());
        #[cfg(feature = "netrc")]
        {
            match self.netrc.as_ref() {
                | Some(netrc) => {
                    netrc
                        .response(&self.client, &self.policy, method, url, &reqwest::header::HeaderMap::new(), range)
                        .await
                }
                | None => {
                    let request = self.client.request(method, url);
                    let request = match range {
                        | Some(range) => request.header(reqwest::header::RANGE, range),
                        | None => request,
                    };
                    request.send().await.map_err(|error| request_error(error, &diagnostic))
                }
            }
        }
        #[cfg(not(feature = "netrc"))]
        {
            let request = self.client.request(method, url);
            let request = match range {
                | Some(range) => request.header(reqwest::header::RANGE, range),
                | None => request,
            };
            request.send().await.map_err(|error| request_error(error, &diagnostic))
        }
    }
}
impl Default for HttpPolicy {
    fn default() -> Self {
        Self {
            allowed_authorities: AllowedAuthorities::unrestricted(),
            connect_timeout: Duration::from_secs(10),
            decompressed: true,
            max_redirects: 5,
            max_response_bytes: 8 * 1024 * 1024,
            proxied: true,
            root_certificates: Vec::new(),
            roots_only: false,
            timeout: Some(Duration::from_secs(30)),
            user_agent: format!("acorn-host/{}", env!("CARGO_PKG_VERSION")),
        }
    }
}
impl HttpPolicy {
    /// Create the default bounded, unrestricted policy.
    pub fn new() -> Self {
        Self::default()
    }
    /// Return whether requests may go through a proxy set in the environment or, where built in, the system.
    pub fn uses_proxy(&self) -> bool {
        self.proxied
    }
    /// Set the exact allowed authorities.
    pub fn with_allowed_authorities(mut self, allowed: AllowedAuthorities) -> Self {
        self.allowed_authorities = allowed;
        self
    }
    /// Set the connection-establishment timeout.
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }
    /// Set the maximum number of redirects.
    pub fn with_max_redirects(mut self, maximum: usize) -> Self {
        self.max_redirects = maximum;
        self
    }
    /// Set the maximum response body size.
    pub fn with_max_response_bytes(mut self, maximum: usize) -> Self {
        self.max_response_bytes = maximum;
        self
    }
    /// Trust an additional root certificate for this client's HTTPS connections.
    pub fn with_root_certificate(mut self, certificate: reqwest::Certificate) -> Self {
        self.root_certificates.push(certificate);
        self
    }
    /// Trust only the root certificates supplied to this policy.
    pub fn with_root_certificates_only(mut self) -> Self {
        self.roots_only = true;
        self
    }
    /// Set the total request timeout.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
    /// Set the request user-agent value.
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }
    /// Return bodies exactly as sent, for a caller that decodes them itself.
    ///
    /// Any crate in a build can enable reqwest's automatic decompression for every client, so leaving its features off here is not enough.
    pub fn without_decompression(mut self) -> Self {
        self.decompressed = false;
        self
    }
    /// Connect directly, ignoring any configured proxy, for services on this computer.
    pub fn without_proxy(mut self) -> Self {
        self.proxied = false;
        self
    }
    /// Disable the total request timeout for a caller that enforces its own streaming deadline.
    pub fn without_timeout(mut self) -> Self {
        self.timeout = None;
        self
    }
}
/// Construct the native client used by higher-level ACORN HTTP services.
pub fn build_native_client(policy: HttpPolicy, follow_redirects: bool) -> Result<reqwest::Client, HttpError> {
    let allowed = policy.allowed_authorities.clone();
    let max_redirects = policy.max_redirects;
    let redirect = match follow_redirects {
        | true => reqwest::redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() >= max_redirects {
                attempt.error("redirect limit exceeded")
            } else if allowed.allows(attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("redirect authority is not allowed")
            }
        }),
        | false => reqwest::redirect::Policy::none(),
    };
    let builder = match policy.roots_only {
        | true => reqwest::Client::builder().tls_certs_only(policy.root_certificates),
        | false => policy
            .root_certificates
            .into_iter()
            .fold(reqwest::Client::builder(), |builder, certificate| {
                builder.add_root_certificate(certificate)
            }),
    };
    let builder = if policy.proxied { builder } else { builder.no_proxy() };
    let builder = if policy.decompressed {
        builder
    } else {
        builder.no_brotli().no_deflate().no_gzip().no_zstd()
    };
    let builder = builder
        .redirect(redirect)
        .connect_timeout(policy.connect_timeout)
        .user_agent(&policy.user_agent);
    match policy.timeout {
        | Some(timeout) => builder.timeout(timeout),
        | None => builder,
    }
    .build()
    .map_err(|_| HttpError::ClientBuild)
}
async fn collect_response_bytes(response: Response, diagnostic: String, maximum: usize) -> Result<Vec<u8>, HttpError> {
    match response.status().is_success() {
        | false => Err(HttpError::Status {
            status: response.status(),
            url: diagnostic,
        }),
        | true => {
            let mut bytes = Vec::new();
            let mut stream = response.bytes_stream();
            loop {
                match stream.next().await {
                    | Some(Ok(chunk)) if bytes.len().saturating_add(chunk.len()) > maximum => {
                        break Err(HttpError::ResponseTooLarge { maximum, url: diagnostic });
                    }
                    | Some(Ok(chunk)) => bytes.extend_from_slice(&chunk),
                    | Some(Err(error)) => break Err(request_error(error, &diagnostic)),
                    | None => break Ok(bytes),
                }
            }
        }
    }
}
#[cfg(feature = "netrc")]
fn is_credential_header(name: &HeaderName) -> bool {
    let name = name.as_str();
    name == AUTHORIZATION.as_str()
        || name == COOKIE.as_str()
        || name == PROXY_AUTHORIZATION.as_str()
        || name.ends_with("-token")
        || name.ends_with("-key")
        || name == "apikey"
}
fn normalize_host(host: &str) -> String {
    host.trim_matches(['[', ']']).to_ascii_lowercase()
}
fn parse_authority(value: &str) -> Result<Authority, HttpError> {
    let value = value.trim();
    let invalid = || HttpError::InvalidAuthority(redact_unparsed(value));
    match value.is_empty() || value.contains("://") || value.contains(['/', '?', '#', '@']) {
        | true => Err(invalid()),
        | false => Url::parse(&format!("http://{value}/")).map_err(|_| invalid()).and_then(|parsed| {
            parsed
                .host_str()
                .map(normalize_host)
                .filter(|host| !host.is_empty())
                .ok_or_else(invalid)
                .map(|host| Authority { host, port: parsed.port() })
        }),
    }
}
fn redact_unparsed(value: &str) -> String {
    let bounded = value.split(['?', '#']).next().unwrap_or_default();
    match bounded.split_once("://") {
        | Some((scheme, rest)) => format!("{scheme}://{}", rest.rsplit_once('@').map_or(rest, |(_, safe)| safe)),
        | None => bounded.rsplit_once('@').map_or(bounded, |(_, safe)| safe).to_string(),
    }
}
/// Remove credentials, query parameters, and fragments from a URL diagnostic.
pub fn redact_url(value: &str) -> String {
    Url::parse(value).map_or_else(
        |_| redact_unparsed(value),
        |mut url| {
            let _ = url.set_username("");
            let _ = url.set_password(None);
            url.set_query(None);
            url.set_fragment(None);
            url.to_string()
        },
    )
}
fn request_error(error: reqwest::Error, url: &str) -> HttpError {
    let kind = if error.is_timeout() {
        "request timed out"
    } else if error.is_redirect() {
        "redirect rejected"
    } else if error.is_connect() {
        "connection failed"
    } else {
        "transport failed"
    };
    HttpError::Request { url: url.to_string(), kind }
}
