//! Origin-scoped HTTP Basic credentials for explicit native requests.
use super::{is_credential_header, redact_url, request_error, HttpError, HttpPolicy};
use crate::netrc::{Credentials, Netrc};
use reqwest::header::{HeaderMap, LOCATION, RANGE};
use reqwest::{Client, Method, Response};
use url::Url;

#[derive(Clone, Debug)]
pub(super) struct NetrcHttp {
    credentials: Option<Credentials>,
    explicit_url_auth: bool,
    origin: url::Origin,
}
impl NetrcHttp {
    pub(super) fn new(netrc: &Netrc, initial_url: &str) -> Result<Self, HttpError> {
        Url::parse(initial_url)
            .map_err(|_| HttpError::InvalidUrl(redact_url(initial_url)))
            .and_then(|url| match (url.scheme(), url.host_str()) {
                | ("https", Some(host)) => Ok(Self {
                    credentials: netrc.credentials(host).cloned(),
                    explicit_url_auth: !url.username().is_empty() || url.password().is_some(),
                    origin: url.origin(),
                }),
                | _ => Err(HttpError::InvalidUrl(redact_url(initial_url))),
            })
    }
    pub(super) async fn response(
        &self,
        client: &Client,
        policy: &HttpPolicy,
        method: Method,
        url: Url,
        headers: &HeaderMap,
        range: Option<&str>,
    ) -> Result<Response, HttpError> {
        let suppress_netrc =
            self.explicit_url_auth || !url.username().is_empty() || url.password().is_some() || headers.keys().any(is_credential_header);
        let mut current = url;
        let mut redirects = 0_usize;
        loop {
            let diagnostic = redact_url(current.as_str());
            let response = self
                .request(client, method.clone(), current.clone(), headers, range, suppress_netrc)
                .send()
                .await
                .map_err(|error| request_error(error, &diagnostic));
            match response {
                | Ok(response) if response.status().is_redirection() => {
                    let next = response
                        .headers()
                        .get(LOCATION)
                        .and_then(|value| value.to_str().ok())
                        .and_then(|value| current.join(value).ok())
                        .map(|mut next| {
                            if suppress_netrc && next.origin() == current.origin() {
                                let _ = next.set_username("");
                                let _ = next.set_password(None);
                            }
                            next
                        });
                    match next {
                        | Some(next) if Self::allows_redirect(&next, policy, redirects) => {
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
    fn request(
        &self,
        client: &Client,
        method: Method,
        url: Url,
        headers: &HeaderMap,
        range: Option<&str>,
        suppress_netrc: bool,
    ) -> reqwest::RequestBuilder {
        let request = client.request(method, url.clone());
        let same_origin = url.origin() == self.origin;
        let headers =
            headers
                .iter()
                .filter(|(name, _)| same_origin || !is_credential_header(name))
                .fold(HeaderMap::new(), |mut retained, (name, value)| {
                    retained.append(name.clone(), value.clone());
                    retained
                });
        let explicit_auth = headers.keys().any(is_credential_header);
        let request = match (
            same_origin && !explicit_auth && !suppress_netrc && url.username().is_empty() && url.password().is_none(),
            self.credentials.as_ref(),
        ) {
            | (true, Some(credentials)) => request.basic_auth(credentials.login(), Some(credentials.password())),
            | _ => request,
        };
        let request = request.headers(headers);
        match range {
            | Some(range) => request.header(RANGE, range),
            | None => request,
        }
    }
    fn allows_redirect(next: &Url, policy: &HttpPolicy, redirects: usize) -> bool {
        redirects < policy.max_redirects
            && policy.allowed_authorities.allows(next)
            && next.scheme() == "https"
            && next.username().is_empty()
            && next.password().is_none()
    }
}
