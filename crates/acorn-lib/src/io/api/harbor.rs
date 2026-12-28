//! Focused Harbor v2 artifact discovery and metadata operations
use crate::io::api::{Endpoint, Environment, NoFallback, Param, Params};
use crate::io::config::RegistryProfile;
use crate::io::http::{HttpResponseError, HttpService, ReqwestHttpService};
use crate::io::ApiResult;
use crate::param;
use crate::With;
use acorn_core::prelude::{String, ToString, Vec};
use color_eyre::eyre::{eyre, Report};
use core::{fmt, iter::once};
use data_encoding::BASE64;
use futures::stream::{self, StreamExt, TryStreamExt};
use secrecy::ExposeSecret;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use urlencoding::encode;

const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 100;
/// Typed Harbor API failure without credential material.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HarborError {
    /// Authentication is required or invalid.
    Authentication,
    /// Authenticated identity lacks access.
    Forbidden,
    /// Project, repository, or artifact was not found.
    NotFound,
    /// Harbor rate limit was reached.
    RateLimited,
    /// Harbor or the transport returned an unexpected failure.
    Request(String),
}
/// Minimal Harbor artifact metadata used to enrich OCI model planning.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Artifact {
    /// Manifest digest.
    pub digest: String,
    /// Manifest media type.
    #[serde(default)]
    pub media_type: Option<String>,
    /// Declared artifact type.
    #[serde(default)]
    pub artifact_type: Option<String>,
    /// Artifact size in bytes.
    #[serde(default)]
    pub size: Option<u64>,
    /// Harbor push timestamp.
    #[serde(default)]
    pub push_time: Option<String>,
    /// Tags associated with the artifact.
    #[serde(default)]
    pub tags: Vec<Tag>,
    /// Harbor labels associated with the artifact.
    #[serde(default)]
    pub labels: Vec<Label>,
}
/// Aggregate health reported by a Harbor deployment.
#[derive(Clone, Debug, Deserialize)]
struct Health {
    status: String,
}
/// Harbor artifact tag metadata.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Tag {
    /// Tag name.
    pub name: String,
}
/// Harbor artifact label metadata.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Label {
    /// Label name.
    pub name: String,
    /// Label value, when configured.
    #[serde(default)]
    pub description: Option<String>,
}
/// Registry and artifact coordinates for Harbor service requests.
#[derive(Clone, Debug, With)]
pub struct Options<'a> {
    #[with(skip)]
    profile: &'a RegistryProfile,
    #[with(skip)]
    environment: &'a Environment,
    #[with(skip)]
    pub(crate) project: &'a str,
    #[with(skip)]
    pub(crate) repository: &'a str,
    #[with(public, some)]
    reference: Option<&'a str>,
}
impl fmt::Display for HarborError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::Authentication => write!(formatter, "Harbor authentication failed"),
            | Self::Forbidden => write!(formatter, "Harbor access is forbidden"),
            | Self::NotFound => write!(formatter, "Harbor artifact was not found"),
            | Self::RateLimited => write!(formatter, "Harbor request was rate limited"),
            | Self::Request(message) => write!(formatter, "Harbor request failed — {message}"),
        }
    }
}
impl core::error::Error for HarborError {}
impl HarborError {
    fn from_report(action: &str, why: &Report) -> Self {
        match why.downcast_ref::<HttpResponseError>().map(HttpResponseError::status_code) {
            | Some(401) => Self::Authentication,
            | Some(403) => Self::Forbidden,
            | Some(404) => Self::NotFound,
            | Some(429) => Self::RateLimited,
            | Some(_) | None => Self::Request(format!("Invalid response for '{action}' — {why}")),
        }
    }
}
impl<'a> Options<'a> {
    /// Coordinates every artifact request needs, encoded as single path segments
    fn coordinates(&self) -> Params {
        Params::new()
            .with_required_template("project", &encode(self.project))
            .with_required_template("repository", &encode(self.repository))
    }
    /// Parse a project-qualified repository for Harbor service requests.
    ///
    /// The credential the profile names comes from `environment`, never from the process at request time.
    pub fn from_repository(profile: &'a RegistryProfile, repository: &'a str, environment: &'a Environment) -> ApiResult<Self> {
        split_repository(repository).map(|(project, repository)| Self {
            profile,
            environment,
            project,
            repository,
            reference: None,
        })
    }
}
/// Probe a Harbor deployment's health endpoint. A deployment that reports any status but "healthy" is an error.
pub async fn health(profile: &RegistryProfile, environment: &Environment) -> ApiResult<()> {
    health_with(profile, environment, &ReqwestHttpService::default()).await
}
pub(crate) async fn health_with(profile: &RegistryProfile, environment: &Environment, service: &(impl HttpService + Sync)) -> ApiResult<()> {
    match fetch::<Health>(profile, environment, "health", Vec::new(), service).await {
        | Ok(Health { status }) if status.eq_ignore_ascii_case("healthy") => Ok(()),
        | Ok(Health { status }) => Err(eyre!(HarborError::Request(format!("Harbor reported status '{status}'")))),
        | Err(why) => Err(why),
    }
}
/// Retrieve one Harbor artifact by tag or digest.
pub async fn artifact(options: &Options<'_>) -> ApiResult<Artifact> {
    artifact_with(options, &ReqwestHttpService::default()).await
}
pub(crate) async fn artifact_with(options: &Options<'_>, service: &(impl HttpService + Sync)) -> ApiResult<Artifact> {
    match options.reference {
        | Some(reference) => {
            let values = options.coordinates().with_required_template("reference", &encode(reference)).build();
            fetch::<Artifact>(options.profile, options.environment, "artifact", values, service).await
        }
        | None => Err(eyre!("Harbor artifact request requires a tag or digest reference")),
    }
}
/// List all Harbor artifacts with deterministic bounded pagination.
pub async fn artifacts(options: &Options<'_>) -> ApiResult<Vec<Artifact>> {
    artifacts_with(options, &ReqwestHttpService::default()).await
}
pub(crate) async fn artifacts_with(options: &Options<'_>, service: &(impl HttpService + Sync)) -> ApiResult<Vec<Artifact>> {
    let page_size = PAGE_SIZE.to_string();
    let page_size = page_size.as_str();
    stream::iter(1..=MAX_PAGES + 1)
        .map(Ok)
        .try_fold((Vec::new(), false), |(artifacts, is_complete), page| async move {
            if is_complete {
                Ok((artifacts, is_complete))
            } else if page > MAX_PAGES {
                Err(eyre!("Harbor artifact pagination exceeded {MAX_PAGES} pages"))
            } else {
                let values = options
                    .coordinates()
                    .with_keyvalue("page", Some(&page.to_string()))
                    .with_keyvalue("page_size", Some(page_size))
                    .with_keyvalue("with_tag", Some("true"))
                    .with_keyvalue("with_label", Some("true"))
                    .build();
                fetch::<Vec<Artifact>>(options.profile, options.environment, "artifacts", values, service)
                    .await
                    .map(|values| {
                        let is_complete = values.len() < PAGE_SIZE;
                        (artifacts.into_iter().chain(values).collect(), is_complete)
                    })
            }
        })
        .await
        .map(|(artifacts, _)| artifacts)
}
pub(crate) fn endpoint(profile: &RegistryProfile) -> ApiResult<Endpoint> {
    let endpoint_uri = profile.endpoint.trim_end_matches('/');
    match endpoint_uri.starts_with("https://") || profile.plain_http && endpoint_uri.starts_with("http://") {
        | true => Endpoint::from_template("harbor::api").map(|endpoint| endpoint.with_domain(endpoint_uri)),
        | false => Err(eyre!("Harbor endpoint must use HTTPS (plain HTTP is restricted to loopback development)")),
    }
}
async fn fetch<T: DeserializeOwned>(
    profile: &RegistryProfile,
    environment: &Environment,
    action: &str,
    values: Vec<Param>,
    service: &(impl HttpService + Sync),
) -> ApiResult<T> {
    match (endpoint(profile), params(profile, environment, values)) {
        | (Ok(endpoint), Ok(params)) => {
            let response = endpoint.fetch::<T, NoFallback>(service, action, params).await;
            response.map_err(|why| eyre!(HarborError::from_report(action, &why)))
        }
        | (Err(why), _) | (_, Err(why)) => Err(why),
    }
}
pub(crate) fn params(profile: &RegistryProfile, environment: &Environment, params: Vec<Param>) -> ApiResult<Vec<Param>> {
    match (&profile.credential_env, &profile.username) {
        | (Some(name), username) => match environment.secret(&[name.as_str()]) {
            | Some(secret) => {
                let exposed = ExposeSecret::expose_secret(&secret);
                let authorization = match username {
                    | Some(username) => {
                        let credentials = format!("{username}:{exposed}");
                        format!("Basic {}", BASE64.encode(credentials.as_bytes()))
                    }
                    | None => format!("Bearer {exposed}"),
                };
                Ok(params
                    .into_iter()
                    .chain(once(param!(Header, "Authorization", authorization.as_str())))
                    .collect())
            }
            | None => Err(eyre!("Harbor credential environment variable '{name}' is not set")),
        },
        | (None, _) => Ok(params),
    }
}
fn split_repository(repository: &str) -> ApiResult<(&str, &str)> {
    repository
        .split_once('/')
        .filter(|(project, repository)| !project.is_empty() && !repository.is_empty())
        .ok_or_else(|| eyre!("Harbor repository must include a project and repository path"))
}

#[cfg(test)]
mod tests;
