//! Browser authorization-code, PKCE and refresh authentication.
use super::{
    config::{GrantFlow, Persistence},
    entra::Profile,
    identity::{verify_core_with, BoundedHttp},
    AuthError, AuthResult, InteractionNeeded, TokenGrant, TokenRequest,
};
use core::{fmt, time::Duration};
use oauth2::{AsyncHttpClient, AuthorizationCode, CsrfToken, PkceCodeChallenge, PkceCodeVerifier, RefreshToken};
use openidconnect::{
    core::{CoreAuthenticationFlow, CoreClient, CoreJsonWebKeySet, CoreTokenResponse},
    AuthUrl, ClientId, EndpointNotSet, EndpointSet, IssuerUrl, Nonce, OAuth2TokenResponse, RedirectUrl, Scope, TokenUrl,
};
use secrecy::{ExposeSecret, SecretString};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::watch,
    time::{self, Instant},
};
use url::Url;

const CALLBACK_PATH: &str = "/oauth/callback";
const CALLBACK_READ_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_BROWSER_LIFETIME: Duration = Duration::from_secs(300);
const MAX_CALLBACK_LINE: usize = 4096;
type BrowserClient = CoreClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet, EndpointNotSet>;

/// Browser grant implementation owned by the native host.
pub struct BrowserAuthorization;
/// Non-secret browser launch data produced only after the caller confirms sign-in.
pub struct BrowserChallenge {
    authorization_url: String,
    expires_in: Duration,
    redirect_uri: String,
}
/// A verified access grant with optional refresh material retained only in protected memory.
pub struct BrowserGrant {
    grant: TokenGrant,
    refresh_token: Option<SecretString>,
}
/// Pending browser state whose private PKCE, state, nonce, and listener data are never rendered.
pub struct PendingBrowserAuthorization {
    challenge: BrowserChallenge,
    deadline: Instant,
    listener: TcpListener,
    nonce: Nonce,
    pkce_verifier: PkceCodeVerifier,
    profile: Profile,
    redirect_uri: Url,
    request: TokenRequest,
    state: CsrfToken,
}
impl BrowserAuthorization {
    /// Describe required browser interaction before any listener or provider request starts.
    pub fn interaction(profile_name: &str, profile: &Profile, request: &TokenRequest) -> AuthResult<InteractionNeeded> {
        validate_request(profile, request).and_then(|()| {
            (!profile_name.trim().is_empty())
                .then(|| InteractionNeeded {
                    authority: profile.authority().to_string(),
                    flow: GrantFlow::Browser,
                    profile: profile_name.to_string(),
                    resource: request.resource.clone(),
                })
                .ok_or_else(|| AuthError::InvalidConfiguration("Authentication profile name is empty".to_string()))
        })
    }
    /// Refuse a fresh browser grant when the caller cannot present interaction.
    pub fn noninteractive(&self, profile: &Profile, request: &TokenRequest) -> AuthResult<TokenGrant> {
        validate_request(profile, request).and(Err(AuthError::InteractionRequired))
    }
    /// Preserve the original one-step API for callers unable to handle a browser challenge.
    /// Use [Self::prepare] after confirming [Self::interaction], then call [Self::complete].
    pub async fn begin(&self, profile: &Profile, request: &TokenRequest) -> AuthResult<TokenGrant> {
        self.noninteractive(profile, request)
    }
    /// Prepare an exact loopback redirect and PKCE challenge after caller confirmation.
    pub async fn prepare(&self, profile: &Profile, request: &TokenRequest) -> AuthResult<PendingBrowserAuthorization> {
        match validate_request(profile, request) {
            | Ok(()) => TcpListener::bind(("127.0.0.1", 0))
                .await
                .map_err(|_| AuthError::Provider("browser callback listener"))
                .and_then(|listener| {
                    listener
                        .local_addr()
                        .map_err(|_| AuthError::Provider("browser callback listener"))
                        .map(|address| (listener, format!("http://127.0.0.1:{}{CALLBACK_PATH}", address.port())))
                })
                .and_then(|(listener, redirect)| {
                    Url::parse(&redirect)
                        .map_err(|_| AuthError::Provider("browser callback URL"))
                        .map(|redirect_uri| (listener, redirect_uri))
                })
                .and_then(|(listener, redirect_uri)| browser_client(profile, &redirect_uri).map(|client| (client, listener, redirect_uri)))
                .and_then(|(client, listener, redirect_uri)| {
                    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
                    let request_builder = client
                        .authorize_url(CoreAuthenticationFlow::AuthorizationCode, CsrfToken::new_random, Nonce::new_random)
                        .set_pkce_challenge(pkce_challenge);
                    let request_builder = resource_scopes(request).fold(request_builder, |builder, scope| builder.add_scope(scope));
                    let request_builder = match profile.persistence() {
                        | Persistence::Disabled => request_builder,
                        | Persistence::Preferred | Persistence::Required => request_builder.add_scope(Scope::new("offline_access".to_string())),
                    };
                    let (authorization_url, state, nonce) = request_builder.url();
                    Instant::now()
                        .checked_add(MAX_BROWSER_LIFETIME)
                        .ok_or(AuthError::Expired)
                        .map(|deadline| {
                            let challenge = BrowserChallenge {
                                authorization_url: authorization_url.to_string(),
                                expires_in: MAX_BROWSER_LIFETIME,
                                redirect_uri: redirect_uri.to_string(),
                            };
                            PendingBrowserAuthorization {
                                challenge,
                                deadline,
                                listener,
                                nonce,
                                pkce_verifier,
                                profile: profile.clone(),
                                redirect_uri,
                                request: request.clone(),
                                state,
                            }
                        })
                }),
            | Err(error) => Err(error),
        }
    }
    /// Wait for one callback and exchange its code before the monotonic deadline.
    pub async fn complete(&self, pending: PendingBrowserAuthorization, cancellation: &mut watch::Receiver<bool>) -> AuthResult<BrowserGrant> {
        match BoundedHttp::new(&pending.profile) {
            | Ok(http) => self.complete_with(pending, cancellation, &http).await,
            | Err(error) => Err(error),
        }
    }
    pub(crate) async fn complete_with<C>(
        &self,
        pending: PendingBrowserAuthorization,
        cancellation: &mut watch::Receiver<bool>,
        http: &C,
    ) -> AuthResult<BrowserGrant>
    where
        C: for<'a> AsyncHttpClient<'a>,
    {
        let PendingBrowserAuthorization {
            deadline,
            listener,
            nonce,
            pkce_verifier,
            profile,
            redirect_uri,
            request,
            state,
            ..
        } = pending;
        match wait_for_callback(listener, &redirect_uri, &state, deadline, cancellation).await {
            | Ok(code) => match browser_client(&profile, &redirect_uri) {
                | Ok(client) => {
                    let exchange = client.exchange_code(code).set_pkce_verifier(pkce_verifier).request_async(http);
                    let token = tokio::select! {
                        result = time::timeout_at(deadline, exchange) => result
                            .map_err(|_| AuthError::Expired)
                            .and_then(|result| result.map_err(|_| AuthError::Provider("browser token request"))),
                        _ = cancellation.changed() => Err(AuthError::Cancelled),
                    };
                    match token {
                        | Ok(token) => grant_from_token(&profile, &request, Some(nonce.secret()), token, cancellation, deadline, http).await,
                        | Err(error) => Err(error),
                    }
                }
                | Err(error) => Err(error),
            },
            | Err(error) => Err(error),
        }
    }
    /// Exchange retained refresh material for another verified, resource-compatible grant.
    pub async fn refresh(
        &self,
        profile: &Profile,
        request: &TokenRequest,
        refresh_token: &SecretString,
        cancellation: &mut watch::Receiver<bool>,
    ) -> AuthResult<BrowserGrant> {
        match BoundedHttp::new(profile) {
            | Ok(http) => self.refresh_with(profile, request, refresh_token, cancellation, &http).await,
            | Err(error) => Err(error),
        }
    }
    pub(crate) async fn refresh_with<C>(
        &self,
        profile: &Profile,
        request: &TokenRequest,
        refresh_token: &SecretString,
        cancellation: &mut watch::Receiver<bool>,
        http: &C,
    ) -> AuthResult<BrowserGrant>
    where
        C: for<'a> AsyncHttpClient<'a>,
    {
        let cancelled = *cancellation.borrow();
        match validate_request(profile, request) {
            | Ok(()) if cancelled => Err(AuthError::Cancelled),
            | Ok(()) => match token_client(profile) {
                | Ok(client) => {
                    let refresh = RefreshToken::new(refresh_token.expose_secret().to_string());
                    let exchange = resource_scopes(request)
                        .fold(
                            client.exchange_refresh_token(&refresh).add_scope(Scope::new("openid".to_string())),
                            |builder, scope| builder.add_scope(scope),
                        )
                        .request_async(http);
                    let deadline = Instant::now().checked_add(MAX_BROWSER_LIFETIME).ok_or(AuthError::Expired);
                    match deadline {
                        | Ok(deadline) => {
                            let token = tokio::select! {
                                result = time::timeout_at(deadline, exchange) => result
                                    .map_err(|_| AuthError::Expired)
                                    .and_then(|result| result.map_err(|_| AuthError::Provider("refresh token request"))),
                                _ = cancellation.changed() => Err(AuthError::Cancelled),
                            };
                            match token {
                                | Ok(token) => grant_from_token(profile, request, None, token, cancellation, deadline, http).await,
                                | Err(error) => Err(error),
                            }
                        }
                        | Err(error) => Err(error),
                    }
                }
                | Err(error) => Err(error),
            },
            | Err(error) => Err(error),
        }
    }
}
impl fmt::Debug for BrowserAuthorization {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("BrowserAuthorization")
    }
}
impl BrowserChallenge {
    /// Return the validated authorization URL for explicit caller-controlled launch.
    pub fn authorization_url(&self) -> &str {
        &self.authorization_url
    }
    /// Return the maximum duration for completing this browser interaction.
    pub fn expires_in(&self) -> Duration {
        self.expires_in
    }
    /// Return the exact loopback redirect registered for this interaction.
    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }
}
impl fmt::Debug for BrowserChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BrowserChallenge")
            .field("expires_in", &self.expires_in)
            .field("redirect_uri", &self.redirect_uri)
            .finish_non_exhaustive()
    }
}
impl BrowserGrant {
    /// Borrow the verified resource-scoped access grant.
    pub fn grant(&self) -> &TokenGrant {
        &self.grant
    }
    /// Consume the result into its access grant and optional protected refresh material.
    pub fn into_parts(self) -> (TokenGrant, Option<SecretString>) {
        (self.grant, self.refresh_token)
    }
}
impl fmt::Debug for BrowserGrant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BrowserGrant")
            .field("grant", &self.grant)
            .field("has_refresh_token", &self.refresh_token.is_some())
            .finish()
    }
}
impl fmt::Debug for PendingBrowserAuthorization {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PendingBrowserAuthorization")
            .field("challenge", &self.challenge)
            .finish_non_exhaustive()
    }
}
impl PendingBrowserAuthorization {
    /// Return only the launch data intended for the interactive presenter.
    pub fn challenge(&self) -> &BrowserChallenge {
        &self.challenge
    }
}
fn authorization_endpoint(profile: &Profile) -> AuthResult<AuthUrl> {
    profile
        .authority()
        .join("oauth2/v2.0/authorize")
        .map_err(|_| AuthError::InvalidConfiguration("Invalid authorization endpoint".to_string()))
        .and_then(|endpoint| {
            AuthUrl::new(endpoint.to_string()).map_err(|_| AuthError::InvalidConfiguration("Invalid authorization endpoint".to_string()))
        })
}
fn browser_client(profile: &Profile, redirect_uri: &Url) -> AuthResult<BrowserClient> {
    token_client(profile).and_then(|client| {
        authorization_endpoint(profile).and_then(|authorization| {
            RedirectUrl::new(redirect_uri.to_string())
                .map_err(|_| AuthError::InvalidConfiguration("Invalid browser redirect".to_string()))
                .map(|redirect| client.set_auth_uri(authorization).set_redirect_uri(redirect))
        })
    })
}
async fn grant_from_token<C>(
    profile: &Profile,
    request: &TokenRequest,
    expected_nonce: Option<&str>,
    token: CoreTokenResponse,
    cancellation: &mut watch::Receiver<bool>,
    deadline: Instant,
    http: &C,
) -> AuthResult<BrowserGrant>
where
    C: for<'a> AsyncHttpClient<'a>,
{
    match token.extra_fields().id_token() {
        | Some(id_token) => {
            let verification = verify_core_with(profile, id_token, expected_nonce, http);
            let account = tokio::select! {
                result = time::timeout_at(deadline, verification) => result
                    .map_err(|_| AuthError::Expired)
                    .and_then(core::convert::identity),
                _ = cancellation.changed() => Err(AuthError::Cancelled),
            };
            account.and_then(|account| {
                let audience = request.resource.audience().as_str();
                let granted = token.scopes().map_or_else(
                    || {
                        request
                            .resource
                            .scopes()
                            .iter()
                            .map(|s| s.strip_prefix(audience).unwrap_or(s).to_string())
                            .collect::<Vec<_>>()
                    },
                    |scopes| {
                        scopes
                            .iter()
                            .map(|scope| scope.strip_prefix(audience).unwrap_or(scope).to_string())
                            .filter(|scope| scope != "openid" && scope != "offline_access")
                            .collect()
                    },
                );
                let refresh_token = token
                    .refresh_token()
                    .filter(|_| profile.persistence() != Persistence::Disabled)
                    .map(|refresh| SecretString::from(refresh.secret().to_string()));
                let wrong_account = request.account.as_ref().is_some_and(|selector| selector != &account.selector());
                let authorized = request
                    .resource
                    .scopes()
                    .iter()
                    .all(|scope| granted.iter().any(|value| value == scope.strip_prefix(audience).unwrap_or(scope)));
                match (*cancellation.borrow(), wrong_account, authorized) {
                    | (true, _, _) => Err(AuthError::Cancelled),
                    | (_, true, _) => Err(AuthError::InvalidIdentity),
                    | (_, _, false) => Err(AuthError::Provider("unexpected scope")),
                    | (false, false, true) if token.access_token().secret().is_empty() => Err(AuthError::Provider("empty access token")),
                    | (false, false, true) => Ok(BrowserGrant {
                        grant: TokenGrant {
                            access_token: SecretString::from(token.access_token().secret().to_string()),
                            account,
                            audience: request.resource.audience().to_string(),
                            scopes: granted,
                        },
                        refresh_token,
                    }),
                }
            })
        }
        | None => Err(AuthError::InvalidIdentity),
    }
}
fn parse_callback(target: &str, redirect_uri: &Url, expected_state: &CsrfToken) -> AuthResult<AuthorizationCode> {
    match target.split_once('?') {
        | Some((path, query)) if path == redirect_uri.path() && !query.contains('#') => {
            let values: Vec<_> = url::form_urlencoded::parse(query.as_bytes()).into_owned().collect();
            let code = single_query_value(&values, "code");
            let state = single_query_value(&values, "state");
            let error = single_query_value(&values, "error");
            match (state, code, error) {
                | (Ok(Some(state)), Ok(Some(code)), Ok(None)) if state == expected_state.secret().as_str() && !code.is_empty() => {
                    Ok(AuthorizationCode::new(code))
                }
                | (Ok(Some(state)), Ok(None), Ok(Some(error))) if state == expected_state.secret().as_str() && error == "access_denied" => {
                    Err(AuthError::Denied)
                }
                | _ => Err(AuthError::Provider("authorization callback")),
            }
        }
        | _ => Err(AuthError::Provider("authorization redirect")),
    }
}
/// Read one loopback request; `None` means it was not a callback (unreadable, malformed or another path) and the flow keeps waiting.
async fn read_callback(stream: TcpStream, redirect_uri: &Url, expected_state: &CsrfToken) -> Option<AuthResult<AuthorizationCode>> {
    let reader = BufReader::new(stream);
    let mut limited = reader.take((MAX_CALLBACK_LINE + 1) as u64);
    let mut request_line = String::new();
    let read = limited.read_line(&mut request_line).await;
    let complete = read.ok().filter(|bytes| *bytes <= MAX_CALLBACK_LINE && request_line.ends_with("\r\n"));
    let callback = complete.and_then(|_| {
        let parts: Vec<&str> = request_line.trim_end_matches(['\r', '\n']).split_whitespace().collect();
        match parts.as_slice() {
            | ["GET", target, "HTTP/1.1"] if targets_callback(target, redirect_uri) => Some(parse_callback(target, redirect_uri, expected_state)),
            | _ => None,
        }
    });
    let (status, message) = match &callback {
        | Some(Ok(_)) => ("200 OK", "Response received. Return to ACORN."),
        | None => ("404 Not Found", "Waiting for the ACORN sign-in response."),
        | Some(Err(_)) => ("400 Bad Request", "Sign-in could not be completed. Return to ACORN."),
    };
    let response = format!(
        "HTTP/1.1 {status}\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{message}",
        message.len()
    );
    let written = limited.get_mut().get_mut().write_all(response.as_bytes()).await;
    match (callback, written) {
        | (Some(Ok(code)), Ok(())) => Some(Ok(code)),
        | (Some(Ok(_)), Err(_)) => Some(Err(AuthError::Provider("browser callback response"))),
        | (other, _) => other,
    }
}
fn resource_scopes(request: &TokenRequest) -> impl Iterator<Item = Scope> + '_ {
    let audience = request.resource.audience().as_str();
    request.resource.scopes().iter().map(move |scope| {
        let name = scope.strip_prefix(audience).unwrap_or(scope);
        Scope::new(format!("{audience}{name}"))
    })
}
fn single_query_value(values: &[(String, String)], name: &str) -> AuthResult<Option<String>> {
    let matched: Vec<&str> = values.iter().filter(|(key, _)| key == name).map(|(_, value)| value.as_str()).collect();
    match matched.as_slice() {
        | [] => Ok(None),
        | [value] => Ok(Some((*value).to_string())),
        | _ => Err(AuthError::Provider("authorization callback")),
    }
}
/// Whether a request target names the redirect path, so its query decides the flow.
fn targets_callback(target: &str, redirect_uri: &Url) -> bool {
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    path == redirect_uri.path()
}
fn token_client(profile: &Profile) -> AuthResult<CoreClient<EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>> {
    IssuerUrl::new(profile.issuer().to_string())
        .map_err(|_| AuthError::InvalidConfiguration("Invalid issuer".to_string()))
        .and_then(|issuer| {
            TokenUrl::new(profile.token_url().to_string())
                .map_err(|_| AuthError::InvalidConfiguration("Invalid token endpoint".to_string()))
                .map(|token| {
                    CoreClient::new(ClientId::new(profile.client_id().to_string()), issuer, CoreJsonWebKeySet::new(vec![])).set_token_uri(token)
                })
        })
}
fn validate_request(profile: &Profile, request: &TokenRequest) -> AuthResult<()> {
    let audience = request.resource.audience().as_str();
    let valid_scopes = request.resource.scopes().iter().all(|scope| {
        let name = scope.strip_prefix(audience).unwrap_or(scope);
        !name.is_empty() && !name.contains(['/', ':'])
    });
    (profile.flow() == GrantFlow::Browser && profile.allows(request) && valid_scopes)
        .then_some(())
        .ok_or_else(|| AuthError::InvalidConfiguration("Requested resource is outside the selected profile".to_string()))
}
async fn wait_for_callback(
    listener: TcpListener,
    redirect_uri: &Url,
    expected_state: &CsrfToken,
    deadline: Instant,
    cancellation: &mut watch::Receiver<bool>,
) -> AuthResult<AuthorizationCode> {
    let cancelled = *cancellation.borrow();
    match cancelled {
        | false => {
            // Serve connections one at a time; preconnects, stray requests and stalled sockets are answered and skipped.
            let callback = async {
                loop {
                    let accepted = listener.accept().await;
                    let decided = match accepted {
                        | Ok((stream, peer)) if peer.ip().is_loopback() => {
                            time::timeout(CALLBACK_READ_TIMEOUT, read_callback(stream, redirect_uri, expected_state))
                                .await
                                .ok()
                                .flatten()
                        }
                        | Ok(_) => None,
                        | Err(_) => Some(Err(AuthError::Provider("browser callback listener"))),
                    };
                    if let Some(result) = decided {
                        break result;
                    }
                }
            };
            tokio::select! {
                result = time::timeout_at(deadline, callback) => result
                    .map_err(|_| AuthError::Expired)
                    .and_then(core::convert::identity),
                _ = cancellation.changed() => Err(AuthError::Cancelled),
            }
        }
        | true => Err(AuthError::Cancelled),
    }
}

#[cfg(test)]
mod tests;
