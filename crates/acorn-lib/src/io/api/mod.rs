//! Module for working with remote and local application programming interfaces (APIs)
//!
//! Interact with RESTful APIs, handling requests and responses, authentication, and data serialization.
//! Also supports communicating with interfaces like large language model (LLM) interfaces like Ollama.
use crate::io::http::{HttpRequest, HttpService, ReqwestHttpService};
use crate::{
    io::{
        config::ApplicationConfiguration,
        database::{schema::Table, Database},
        http::{HttpMethod, HttpResponse, HttpResponseError},
        ApiResult,
    },
    param,
    util::{
        constants::{URL_ENCODED_CARAT, URL_ENCODED_SPACE},
        Constant,
    },
};
use acorn_core::OneOrMany;
use acorn_core::{
    options::{ApiExtension, ApiOptions as CoreApiOptions},
    util::{assets::EmbeddedAssets, detect_json, detect_xml, redact_sensitive_text, Searchable},
    Location, Repository, Scheme,
};
use acorn_host::terminal::Label;
use acorn_schema::{agent::AuthenticationScheme, validation::Validate};
use alloc::collections::BTreeMap;
use async_trait::async_trait;
use bon::Builder;
use color_eyre::eyre::{self, eyre};
use core::{fmt, iter::once, marker::PhantomData};
use derive_more::Display;
use fluent_uri::{Uri, UriRef};
use http::header::CONTENT_TYPE;
use http::{
    header::{HeaderName, HeaderValue},
    HeaderMap,
};
use itertools::Itertools;
use lazy_static::lazy_static;
use owo_colors::OwoColorize;
use schemars::JsonSchema;
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;
use std::env::vars_os;
use strum::EnumIs;
use tera::{Context, Tera};
use tracing::{debug, trace, warn};
use veil::Redact;

/// Secret string stored as `SecretBox<String>` (`SecretString`) with `ZeroizeOnDrop` and `Debug=[REDACTED]`.
/// Uses `SecretString` (alias for `SecretBox<String>`) for ergonomic `From<String>` with `bon` builders
/// while preserving `SecretBox` semantics (`SecretBox<str>` would be equivalent but lacks `From<String>`).
pub type Secret = secrecy::SecretString;

pub mod citeas;
pub mod geonames;
pub mod github;
pub mod gitlab;
#[cfg(feature = "auth")]
pub mod graph;
pub mod handle;
pub mod harbor;
pub mod huggingface;
pub mod isni;
#[cfg(feature = "agentic")]
pub mod json_rpc;
pub mod localhost;
pub mod models_dev;
pub mod needle;
pub mod openai;
pub mod openalex;
pub mod openapi;
pub mod operation;
pub mod orcid;
pub mod osti;
#[cfg(feature = "agentic")]
pub mod powerautomate;
pub mod raid;
pub mod ror;
#[cfg(feature = "auth")]
pub mod sharepoint;
pub mod spdx;
pub mod swhid;
/// Provider-neutral webhook verification and callback transport contracts.
#[cfg(feature = "agentic")]
pub mod webhooks;

const MAXIMUM_DIAGNOSTIC_CHARACTERS: usize = 4096;
const SENSITIVE_KEY_SUFFIXES: [&str; 7] = ["apikey", "authorization", "cookie", "password", "privatekey", "secret", "token"];
lazy_static! {
    /// Vector of API endpoints used during the endeavor of scientific research, communication, and collaboration
    pub static ref INCLUDED_ENDPOINTS: Vec<Endpoint> = Constant::json::<ApplicationConfiguration>("application")
        .endpoints
        .unwrap_or_default()
        .into_vec();
}
/// Resolves an API credential from ordered environment-variable and header pairs
pub trait Authenticator {
    /// Read the process environment and return the first configured non-empty credential in `variables` precedence order
    fn from_env(variables: &[(&str, &'static str)]) -> Option<Self>
    where
        Self: Sized,
    {
        Self::from_environment(&Environment::from_process(), variables)
    }
    /// Return the first configured non-empty credential in `variables` precedence order
    fn from_environment(environment: &Environment, variables: &[(&str, &'static str)]) -> Option<Self>
    where
        Self: Sized;
}
/// Trait to standardize configuration loading from environment variables and modification with new values
pub trait Configuration {
    /// Read the `.env` file and environment variables once, then populate values from them
    fn from_env() -> Self
    where
        Self: Sized,
    {
        Self::from_environment(&Environment::load())
    }
    /// Populate values from an environment the host has already read
    fn from_environment(environment: &Environment) -> Self;
    /// Return a copy of this configuration with the specified request body payload set
    fn with_body(self, value: impl Into<String>) -> Self;
    /// Return a copy of this configuration with the specified domain set
    fn with_domain(self, value: impl Into<String>) -> Self;
    /// Return a copy of this configuration with the specified resource identifier set
    fn with_identifier(self, value: impl Into<String>) -> Self;
    /// Return the authentication token
    fn token(&self) -> &Secret;
    /// Return the API domain
    fn domain(&self) -> &str;
    /// Return the optional resource identifier
    fn identifier(&self) -> Option<&str>;
    /// Return a copy of this configuration with custom API parameters set.
    /// These are appended to internally-constructed parameters before each request.
    fn with_params(self, params: Vec<Param>) -> Self;
    /// Return any custom API parameters
    fn params(&self) -> &[Param];
}
/// Trait for objects that can be persisted in a database
#[async_trait]
pub trait DatabasePersistence {
    /// Persist data to database
    async fn persist(self, database: Database<Table>) -> ApiResult<usize>;
}
/// Trait for types that can serve as a fallback error response parser
///
/// When `handle_or` fails to parse the primary response type, it calls
/// `into_error` on the fallback type to attempt an alternative parse
/// and surface a more descriptive error. Use [`NoFallback`] (the default)
/// when no fallback is needed, or [`Fallback<T>`] to wrap a concrete
/// error-response type.
pub trait FallbackResponse {
    /// Attempt to parse `content` as a fallback error type and return an
    /// error report, or `None` if parsing also fails.
    fn into_error(content: &str) -> Option<eyre::Report>;
    /// Attempt to parse and pretty-print JSON content for readable fallback output.
    fn to_string(content: &str) -> Option<String> {
        serde_json::from_str::<serde_json::Value>(content).ok().and_then(|value| match value {
            | serde_json::Value::String(inner) => serde_json::from_str::<serde_json::Value>(&inner)
                .ok()
                .and_then(|nested| serde_json::to_string_pretty(&nested).ok())
                .or_else(|| serde_json::to_string_pretty(&serde_json::Value::String(inner)).ok()),
            | other => serde_json::to_string_pretty(&other).ok(),
        })
    }
}
/// Helper trait for converting parameter collections into HTTP request body
pub trait IntoBody {
    /// Convert this value into a `serde_json::Value` for request body, using only body-style parameters.
    fn into_body(self) -> serde_json::Value;
}
/// Helper trait for converting parameter collections into HTTP headers
pub trait IntoHeaders {
    /// Convert this value into a `HeaderMap`, using only header-style parameters
    fn into_headers(self) -> HeaderMap;
}
/// Helper trait combining common bounds for API query field types
pub trait QueryField: fmt::Display + for<'a> TryFrom<&'a str> {}
/// Trait for working with request-response cycle using HTTP methods like GET, POST, PUT, PATCH, and DELETE
/// against resource URLs that return structured data
#[async_trait]
pub trait RemoteResource {
    /// Query field type used for request building
    type Query: QueryField + ValueValidator;
    /// Field list type used for response selection
    type Field: QueryField;

    /// Build context for endpoint paths using the associated query and field types
    fn context(&self, params: Option<Vec<Param>>) -> Context {
        self.context_with::<Self::Query, Self::Field>(params)
    }
    /// Build context for endpoint paths using explicit query and field types
    fn context_with<Q, F>(&self, data: Option<Vec<Param>>) -> Context
    where
        Q: QueryField + ValueValidator,
        F: QueryField;
    /// Handle a response from an endpoint request
    fn handle<R>(&self, response: ApiResult<ResponseContent>) -> ApiResult<R>
    where
        R: for<'de> Deserialize<'de>,
    {
        match response {
            | Ok(content) => match content {
                | ResponseContent::Json(content) => parse_json(&content),
                | ResponseContent::Xml(content) => parse_xml(&content),
                | ResponseContent::Yaml(content) => parse_yaml(&content),
                | ResponseContent::Raw(content) => {
                    let raw = TextResponse { content };
                    serde_json::to_string(&raw).map_err(|e| eyre!(e)).and_then(|json| parse_json(&json))
                }
            },
            | Err(e) => Err(eyre!(e)),
        }
    }
    /// Handle a raw HTTP response while preserving its status and headers.
    fn handle_response<R>(&self, response: ApiResult<HttpResponse>) -> ApiResult<TypedResponse<R>>
    where
        R: for<'de> Deserialize<'de>,
    {
        self.handle_response_or::<R, NoFallback>(response, is_success)
    }
    /// Handle a raw HTTP response, parsing it as `R` when the provider `accepts` its status.
    ///
    /// Any other status is an [`HttpResponseError`] whose detail comes from the provider error type `E`, or from the body when `E` does not match.
    /// Credentials in the detail are masked.
    fn handle_response_or<R, E>(&self, response: ApiResult<HttpResponse>, accepts: impl Fn(u16) -> bool) -> ApiResult<TypedResponse<R>>
    where
        R: for<'de> Deserialize<'de>,
        E: FallbackResponse,
    {
        match response {
            | Ok(response) => {
                let status_code = response.status_code;
                let headers = response.headers.clone();
                match response_content(response) {
                    | Ok(content) if accepts(status_code) => {
                        self.handle_or::<R, E>(Ok(content))
                            .map(|value| TypedResponse { value, headers, status_code })
                    }
                    | Ok(content) => {
                        let text = content.to_string();
                        let detail = E::into_error(&text).map_or_else(|| diagnostic(&text), |why| why.to_string());
                        Err(eyre!(HttpResponseError::new(status_code, detail)))
                    }
                    | Err(why) => Err(why),
                }
            }
            | Err(why) => Err(why),
        }
    }
    /// Handle a response from an endpoint request, trying to parse as `R` first,
    /// then falling back to `E` on parse failure to surface a richer error message
    fn handle_or<R, E>(&self, response: ApiResult<ResponseContent>) -> ApiResult<R>
    where
        R: for<'de> Deserialize<'de>,
        E: FallbackResponse;
    /// Send data to the endpoint and receive a response asynchronously
    async fn invoke(&self, action: impl Into<String> + Clone + Send, data: Option<Vec<Param>>) -> ApiResult<ResponseContent>;
    /// Send data to an endpoint and preserve the raw HTTP status, headers, and body.
    async fn invoke_response(&self, _action: impl Into<String> + Clone + Send, _data: Option<Vec<Param>>) -> ApiResult<HttpResponse> {
        Err(eyre!("Raw HTTP responses are not supported by this resource"))
    }
    /// Send data to the endpoint and receive a response asynchronously using explicit query/field types
    async fn invoke_with<Q, F>(&self, action: impl Into<String> + Clone + Send, data: Option<Vec<Param>>) -> ApiResult<ResponseContent>
    where
        Q: QueryField + ValueValidator,
        F: QueryField;
}
/// Common repository file metadata exposed by provider APIs
pub trait RepositoryFileMetadata {
    /// Return the repository-relative path
    fn path(&self) -> &str;
    /// Return the reported file size when available
    fn size(&self) -> Option<u64>;
}
/// Trait to enable validation of field values
pub trait ValueValidator {
    /// Verify associated field value is valid
    fn is_valid(&self, _value: &str) -> bool {
        true
    }
}
/// Describes the location/type of a parameter for an API resource
#[derive(Clone, Debug, Default, Deserialize, EnumIs, Serialize)]
pub enum ParamStyle {
    /// Query parameter key-value pair (e.g., "given-names:Jason")
    #[default]
    QueryPair,
    /// Query parameter with list of field values — used for specifying fields to boost
    QueryField,
    /// Specifies response fields (e.g., "given-names,family-name")
    FieldList,
    /// Key-value pair parameter (e.g., "key=value")
    KeyValuePair,
    /// Header parameter
    Header,
    /// Body parameter (data sent via POST or PUT request)
    Body,
    /// Value to be substituted directly into the URL path template
    TemplateValue,
}
/// Wrapper enum for including response content MIME type with response body text
#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum ResponseContent {
    /// JSON response content
    Json(String),
    /// Raw text response content
    Raw(String),
    /// YAML response content
    Yaml(String),
    /// XML response content
    Xml(String),
}
/// Type for repository tree entry
#[derive(Clone, Debug, Display, Serialize, Deserialize, PartialEq, PartialOrd, Eq, Ord)]
#[serde(rename_all = "lowercase")]
pub enum TreeEntryType {
    /// File-like repository entry
    #[serde(alias = "blob")]
    #[display("file")]
    File,
    /// Directory-like repository entry
    #[serde(alias = "tree")]
    #[display("directory")]
    Directory,
}
/// Represents authentication credentials for accessing an API
#[derive(Builder, Clone, Deserialize, JsonSchema, Redact, Serialize)]
#[builder(start_fn = init)]
pub struct Authentication {
    /// The token used for authenticating API requests
    #[serde(skip, default)]
    #[redact]
    pub token: Option<Secret>,
    /// The scheme used for authenticating API requests
    #[builder(default)]
    pub scheme: AuthenticationScheme,
}
/// An API token paired with the HTTP header required to send it.
#[derive(Clone, Redact)]
pub struct Credential {
    /// HTTP header used to authenticate the request.
    pub header: &'static str,
    /// Token value sent in the authentication header.
    #[redact]
    pub token: Secret,
}
/// Empty struct used for cases where no query fields are needed
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct EmptyField(String);
/// Represents an API endpoint with a lookup table for calling various paths
/// ### Note
/// Paths use handlebars templating syntax for dynamic URL construction, powered by [Tera](https://keats.github.io/tera/)
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = at, on(String, into))]
pub struct Endpoint {
    /// The domain of the API endpoint
    #[builder(start_fn)]
    pub domain: String,
    /// The name of the API endpoint (used mainly for logging and identification)
    #[builder(default = String::new())]
    pub name: String,
    /// The scheme of the API endpoint
    #[serde(default)]
    pub scheme: Option<Scheme>,
    /// The port of the API endpoint
    pub port: Option<u16>,
    /// Authentication credentials for accessing the API endpoint
    pub authentication: Option<Authentication>,
    /// Root path for the API endpoint
    /// ### Example
    /// "v3.0" for ORCiD API
    pub root: Option<String>,
    /// Resource data for generating full paths for the API endpoint using templates
    #[builder(default)]
    pub resources: OneOrMany<Resource>,
}
/// Environment variables a host reads once and passes to the providers it composes
///
/// Process variables take precedence over `.env` values. Blank values count as missing.
#[derive(Clone, Default)]
pub struct Environment(BTreeMap<String, Secret>);
/// Wrapper that enables any `Deserialize + fmt::Debug` type as a fallback
/// error response parser
///
/// ### Example
/// ```ignore
/// endpoint.handle_or::<Metadata, Fallback<ErrorResponse>>(response)
/// ```
pub struct Fallback<T>(PhantomData<T>);
/// Generic API response containing a single identifier
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Identifier<T> {
    /// Provider-specific identifier
    #[serde(rename = "id", alias = "iid")]
    pub identifier: T,
}
/// Default pass-through fallback — no secondary parse is attempted
pub struct NoFallback;
/// Describes a parameter (path, query, header, etc.) for an API resource
#[derive(Builder, Clone, Debug, Deserialize, Serialize)]
#[builder(start_fn = of_type, finish_fn = with_key, on(String, into))]
pub struct Param {
    /// The type/location of the parameter
    #[builder(start_fn)]
    pub style: ParamStyle,
    /// The name of the parameter (e.g., "q", "fl", etc.)
    #[builder(finish_fn)]
    pub name: String,
    /// Value(s) of the parameter
    #[builder(
        default = vec![],
        with = |vecs: Vec<Vec<Option<&str>>>| {
            vecs
                .into_iter()
                .map(|vec| vec.into_iter().map(|opt| opt.map(str::to_string)).collect())
                .collect()
        }
    )]
    pub values: Vec<Vec<Option<String>>>,
    /// Whether or not the parameter is required
    #[builder(default = false)]
    pub required: bool,
}
/// Builder for constructing `Vec<Param>` with a fluent, immutable API.
///
/// Methods consume `self` and return `Self` — no mutation, always chainable.
///
/// # Examples
///
/// ```ignore
/// use acorn::io::api::Params;
///
/// let params = Params::new()
///     .with_auth("sk-xxx", None)
///     .with_template("identifier", Some("chat-123"))
///     .with_keyvalue("limit", Some("10"))
///     .build();
/// ```
pub struct Params(Vec<Param>);
/// Represents a resource for an API endpoint, which can be used to generate full paths for requests
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
pub struct Resource {
    /// Resource name (e.g., "search", "status")
    pub name: String,
    /// HTTP method to use when invoking this resource (e.g., GET, POST)
    #[builder(with = |method: &str| HttpMethod::from(method))]
    #[serde(default)]
    pub method: HttpMethod,
    /// Template for the resource path (e.g., "/expanded-search/{{ query }}")
    pub template: String,
}
/// Wrapper struct for raw text responses that cannot be parsed as JSON or XML
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TextResponse {
    /// The raw text content from the response
    pub content: String,
}
/// Generic repository tree entry shared across provider APIs
#[skip_serializing_none]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TreeEntry {
    /// Repository-relative path
    pub path: String,
    /// Entry type normalized across provider naming
    #[serde(rename = "type")]
    pub entry_type: TreeEntryType,
    /// File size in bytes, when provided
    pub size: Option<u64>,
    /// Provider-specific identifier, when provided
    pub id: Option<String>,
    /// Entry basename, when provided
    pub name: Option<String>,
    /// File mode, when provided
    pub mode: Option<String>,
    /// Git object SHA, when provided
    pub sha: Option<String>,
    /// Provider URL, when provided
    pub url: Option<String>,
}
/// Typed endpoint response with transport metadata preserved.
#[derive(Clone, Debug)]
pub struct TypedResponse<T> {
    /// Deserialized response value.
    pub value: T,
    /// HTTP response headers.
    pub headers: HeaderMap,
    /// HTTP response status code.
    pub status_code: u16,
}
/// Reason a resolver gives when it has no record of an identifier, as opposed to a failed request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnknownIdentifier(pub String);
impl Searchable<Endpoint> for [Endpoint] {
    fn find_by_name(&self, value: impl Into<String>) -> Option<Endpoint> {
        let name = value.into();
        self.iter().find(|endpoint| endpoint.name.eq_ignore_ascii_case(&name)).cloned()
    }
}
impl Searchable<Resource> for [Resource] {
    fn find_by_name(&self, value: impl Into<String>) -> Option<Resource> {
        let name = value.into();
        self.iter().find(|resource| resource.name.eq_ignore_ascii_case(&name)).cloned()
    }
}
impl<E> Configuration for CoreApiOptions<E, Param>
where
    E: ApiExtension,
{
    fn from_environment(environment: &Environment) -> Self {
        Self {
            token: environment.secret(&[E::env_token_var()]).unwrap_or_default(),
            body: None,
            domain: environment.first(&[E::env_domain_var()]).map_or_else(E::default_domain, str::to_string),
            identifier: None,
            custom_params: Vec::new(),
            extension: E::default(),
        }
    }
    fn with_body(self, value: impl Into<String>) -> Self {
        Self {
            body: Some(value.into()),
            ..self
        }
    }
    fn with_domain(self, value: impl Into<String>) -> Self {
        Self {
            domain: value.into(),
            ..self
        }
    }
    fn with_identifier(self, value: impl Into<String>) -> Self {
        Self {
            identifier: Some(value.into()),
            ..self
        }
    }
    fn token(&self) -> &Secret {
        &self.token
    }
    fn domain(&self) -> &str {
        &self.domain
    }
    fn identifier(&self) -> Option<&str> {
        self.identifier.as_deref()
    }
    fn with_params(self, params: Vec<Param>) -> Self {
        Self {
            custom_params: params,
            ..self
        }
    }
    fn params(&self) -> &[Param] {
        &self.custom_params
    }
}
impl Authenticator for Credential {
    fn from_environment(environment: &Environment, variables: &[(&str, &'static str)]) -> Option<Self> {
        variables
            .iter()
            .find_map(|(name, header)| environment.secret(&[*name]).map(|token| Self { header: *header, token }))
    }
}
impl Credential {
    /// Consume the credential and return its HTTP header and token
    pub fn into_header_pair(self) -> (&'static str, Secret) {
        (self.header, self.token)
    }
}
impl Eq for Credential {}
impl PartialEq for Credential {
    fn eq(&self, other: &Self) -> bool {
        self.header == other.header && ExposeSecret::expose_secret(&self.token) == ExposeSecret::expose_secret(&other.token)
    }
}
impl fmt::Display for EmptyField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl TryFrom<&str> for EmptyField {
    type Error = String;

    fn try_from(value: &str) -> eyre::Result<Self, Self::Error> {
        Ok(EmptyField(value.to_string()))
    }
}
impl ValueValidator for EmptyField {
    fn is_valid(&self, _value: &str) -> bool {
        true
    }
}
#[async_trait]
impl RemoteResource for Endpoint {
    type Query = EmptyField;
    type Field = EmptyField;

    fn context_with<Q, F>(&self, data: Option<Vec<Param>>) -> Context
    where
        Q: QueryField + ValueValidator,
        F: QueryField,
    {
        let mut context = Context::new();
        match data {
            | Some(params) => {
                let (query_params, other_params): (Vec<Param>, Vec<Param>) =
                    params.into_iter().partition(|param| param.is_query() || param.style.is_key_value_pair());
                let query = Param::to_query_string::<Q, F>(query_params);
                context.insert("query", &query);
                other_params.into_iter().for_each(|Param { name, style, values, .. }| {
                    if style.is_template_value() {
                        values.into_iter().for_each(|vec| {
                            vec.into_iter().flatten().for_each(|value| {
                                let key = name.clone();
                                context.insert(&key, &value.clone());
                            });
                        });
                    }
                });
            }
            | None => (),
        }
        context.insert("base", &self.base());
        context
    }
    fn handle_or<R, E>(&self, response: ApiResult<ResponseContent>) -> ApiResult<R>
    where
        R: for<'de> Deserialize<'de>,
        E: FallbackResponse,
    {
        match response {
            | Ok(content) => {
                let raw_text = match &content {
                    | ResponseContent::Json(s) | ResponseContent::Xml(s) | ResponseContent::Yaml(s) | ResponseContent::Raw(s) => s.clone(),
                };
                let result: ApiResult<R> = match content {
                    | ResponseContent::Json(s) => parse_json(&s),
                    | ResponseContent::Xml(s) => parse_xml(&s),
                    | ResponseContent::Yaml(s) => parse_yaml(&s),
                    | ResponseContent::Raw(s) => {
                        let raw = TextResponse { content: s };
                        serde_json::to_string(&raw).map_err(|e| eyre!(e)).and_then(|json| parse_json(&json))
                    }
                };
                result.map_err(|err| E::into_error(&raw_text).unwrap_or(err))
            }
            | Err(why) => Err(eyre!(why)),
        }
    }
    /// Invoke an endpoint resource asynchronously with data and receive a response using [`EmptyField`] as the default query and field types.
    /// ### Example
    /// ```ignore
    /// let ror = endpoints.find_by_name("ror");
    /// let text = match &ror {
    ///     | Some(endpoint) => {
    ///         let response = endpoint.invoke("status", None).await;
    ///         endpoint.handle::<api::TextResponse>(response)
    ///     }
    ///     | None => Err(eyre!("No ROR endpoint found")),
    /// };
    /// println!("ROR Status: {text:#?}");
    /// ```
    async fn invoke(&self, name: impl Into<String> + Clone + Send, data: Option<Vec<Param>>) -> ApiResult<ResponseContent> {
        self.invoke_with::<Self::Query, Self::Field>(name, data).await
    }
    async fn invoke_response(&self, name: impl Into<String> + Clone + Send, data: Option<Vec<Param>>) -> ApiResult<HttpResponse> {
        self.request_with::<Self::Query, Self::Field>(name, data).await
    }
    /// Invoke an endpoint resource asynchronously with data and receive a response using explicit query and field types.
    /// ### Example
    /// ```ignore
    /// use acorn::io::api::{self, INCLUDED_ENDPOINTS};
    /// use acorn_core::util::Searchable;
    ///
    /// let orcid = INCLUDED_ENDPOINTS.find_by_name("orcid");
    /// let text = match &orcid {
    ///     | Some(endpoint) => {
    ///         let data = vec![
    ///             param!(
    ///                 QueryPair,
    ///                 "q",
    ///                 (("affiliation-org-name", "Lyrasis"), ("ror-org-id", "\"https://ror.org/01qz5mb56\""),)
    ///             ),
    ///             param!(FieldList, "fl", "family-name"),
    ///         ];
    ///         let response = endpoint.invoke_with::<api::orcid::SearchField, api::orcid::OutputColumn>("search", Some(data)).await;
    ///         endpoint.handle::<api::orcid::SearchResponse>(response)
    ///     }
    ///     | None => Err(eyre!("No ORCiD endpoint found")),
    /// };
    /// println!("ORCiD Search Response: {text:#?}");
    /// ```
    async fn invoke_with<Q, F>(&self, name: impl Into<String> + Clone + Send, data: Option<Vec<Param>>) -> ApiResult<ResponseContent>
    where
        Q: QueryField + ValueValidator,
        F: QueryField,
    {
        match self.request_with::<Q, F>(name, data).await {
            | Ok(response) => response_content(response),
            | Err(why) => Err(why),
        }
    }
}
impl From<acorn_acre::Authentication> for Authentication {
    fn from(value: acorn_acre::Authentication) -> Self {
        Self {
            token: None,
            scheme: value.scheme,
        }
    }
}
impl From<Authentication> for acorn_acre::Authentication {
    /// Keep the declared scheme; the token is runtime-only and is dropped.
    fn from(value: Authentication) -> Self {
        Self { scheme: value.scheme }
    }
}
impl From<acorn_acre::Endpoint> for Endpoint {
    fn from(value: acorn_acre::Endpoint) -> Self {
        Self {
            domain: value.domain,
            name: value.name,
            scheme: value.scheme,
            port: value.port,
            authentication: value.authentication.map(Into::into),
            root: value.root,
            resources: value.resources.map(Into::into),
        }
    }
}
impl From<Endpoint> for acorn_acre::Endpoint {
    fn from(value: Endpoint) -> Self {
        Self {
            domain: value.domain,
            name: value.name,
            scheme: value.scheme,
            port: value.port,
            authentication: value.authentication.map(Into::into),
            root: value.root,
            resources: value.resources.map(Into::into),
        }
    }
}
impl From<acorn_acre::HttpMethod> for HttpMethod {
    fn from(value: acorn_acre::HttpMethod) -> Self {
        match value {
            | acorn_acre::HttpMethod::Get => Self::Get,
            | acorn_acre::HttpMethod::Delete => Self::Delete,
            | acorn_acre::HttpMethod::Patch => Self::Patch,
            | acorn_acre::HttpMethod::Post => Self::Post,
            | acorn_acre::HttpMethod::Put => Self::Put,
        }
    }
}
impl From<HttpMethod> for acorn_acre::HttpMethod {
    fn from(value: HttpMethod) -> Self {
        match value {
            | HttpMethod::Get => Self::Get,
            | HttpMethod::Delete => Self::Delete,
            | HttpMethod::Patch => Self::Patch,
            | HttpMethod::Post => Self::Post,
            | HttpMethod::Put => Self::Put,
        }
    }
}
impl From<acorn_acre::Resource> for Resource {
    fn from(value: acorn_acre::Resource) -> Self {
        Self {
            name: value.name,
            method: value.method.into(),
            template: value.template,
        }
    }
}
impl From<Resource> for acorn_acre::Resource {
    fn from(value: Resource) -> Self {
        Self {
            name: value.name,
            method: value.method.into(),
            template: value.template,
        }
    }
}
impl<'a> From<Uri<&'a str>> for Endpoint {
    fn from(value: Uri<&'a str>) -> Self {
        let domain = value.authority().map(|auth| auth.host().to_string()).unwrap_or_default();
        let port = value.authority().and_then(|auth| auth.port_to_u16().ok()).flatten();
        Self::from_parts(
            domain,
            Some(Scheme::from(value.scheme().as_str())).filter(|scheme| *scheme != Scheme::Unsupported),
            port,
        )
    }
}
impl Default for Endpoint {
    fn default() -> Self {
        Endpoint::at("example.com").scheme(Scheme::default()).build()
    }
}
impl Endpoint {
    /// Get the base URL for the API endpoint, constructed from scheme, domain, and port if not provided
    pub fn base(&self) -> String {
        let Self { domain, root, .. } = self;
        let scheme = self.scheme.as_ref().map_or("https".to_string(), |s| s.to_string());
        let port = self.port.map_or(String::new(), |port| format!(":{port}"));
        let root = root.as_ref().map_or(String::new(), |root| format!("/{root}"));
        format!("{scheme}://{domain}{port}{root}")
    }
    /// Execute a configured resource through an injected HTTP service with an optional raw body.
    pub(crate) async fn execute_resource(
        &self,
        service: &impl HttpService,
        name: &str,
        data: Option<Vec<Param>>,
        body: Option<Vec<u8>>,
        content_type: Option<&str>,
        max_response_bytes: usize,
    ) -> ApiResult<HttpResponse> {
        self.execute_resource_with::<EmptyField, EmptyField>(service, name, data, body, content_type, max_response_bytes)
            .await
    }
    /// Execute a bounded, non-redirecting resource with typed query and output fields.
    pub(crate) async fn execute_resource_with<Q, F>(
        &self,
        service: &impl HttpService,
        name: &str,
        data: Option<Vec<Param>>,
        body: Option<Vec<u8>>,
        content_type: Option<&str>,
        max_response_bytes: usize,
    ) -> ApiResult<HttpResponse>
    where
        Q: QueryField + ValueValidator,
        F: QueryField,
    {
        let params = data.unwrap_or_default();
        let request = match self.resource(name, &params) {
            | Ok(Resource { method, template, .. }) => {
                let context = self.context_with::<Q, F>(Some(params.clone()));
                let headers = params.into_headers();
                let headers = match content_type {
                    | Some(content_type) => HeaderValue::from_str(content_type)
                        .map_err(|why| eyre!("Invalid API content type — {why}"))
                        .map(|value| {
                            let mut headers = headers;
                            headers.insert(CONTENT_TYPE, value);
                            headers
                        }),
                    | None => Ok(headers),
                };
                headers.map(|headers| {
                    HttpRequest::init()
                        .allow_anonymous_fallback(false)
                        .maybe_body(body)
                        .follow_redirects(false)
                        .headers(headers)
                        .max_response_bytes(max_response_bytes)
                        .method(method)
                        .sensitive_url(false)
                        .url(render(&template, &context))
                        .build()
                })
            }
            | Err(why) => Err(why),
        };
        match request {
            | Ok(request) => service.execute(request).await,
            | Err(why) => Err(why),
        }
    }
    /// Request a resource through `service` and parse a successful response as `R`.
    ///
    /// `E` names the provider's error body. Use [`NoFallback`] to report the response text instead.
    pub(crate) async fn fetch<R, E>(&self, service: &(impl HttpService + Sync), name: &str, data: Vec<Param>) -> ApiResult<R>
    where
        R: for<'de> Deserialize<'de>,
        E: FallbackResponse,
    {
        let response = self.send::<EmptyField, EmptyField>(service, name, data).await;
        self.handle_response_or::<R, E>(response, is_success).map(|response| response.value)
    }
    /// Create an endpoint from explicit domain, scheme, and port parts.
    ///
    /// Unspecified parts fall back to the same defaults as [`Endpoint::default`].
    pub fn from_parts(domain: String, scheme: Option<Scheme>, port: Option<u16>) -> Self {
        Self {
            domain,
            scheme,
            port,
            ..Self::default()
        }
    }
    /// Find an endpoint template by name from [`INCLUDED_ENDPOINTS`]
    ///
    /// # Example
    /// ```ignore
    /// let endpoint = Endpoint::from_template("gitlab")?.with_domain("my-gitlab.example.com");
    /// ```
    pub fn from_template(name: impl Into<String>) -> ApiResult<Self> {
        let endpoint_name = name.into();
        INCLUDED_ENDPOINTS
            .find_by_name(&endpoint_name)
            .ok_or_else(|| eyre!("Endpoint template '{endpoint_name}' not found in application configuration"))
    }
    fn is_loopback(&self) -> bool {
        self.domain.eq_ignore_ascii_case("localhost")
            || self
                .domain
                .trim_matches(['[', ']'])
                .parse::<core::net::IpAddr>()
                .is_ok_and(|address| address.is_loopback())
    }
    async fn request_with<Q, F>(&self, name: impl Into<String> + Clone + Send, data: Option<Vec<Param>>) -> ApiResult<HttpResponse>
    where
        Q: QueryField + ValueValidator,
        F: QueryField,
    {
        let name: String = name.into();
        self.send::<Q, F>(&ReqwestHttpService::default(), &name, data.unwrap_or_default()).await
    }
    /// Find a resource and check the parameters its caller marked as required, before any request exists.
    fn resource(&self, name: &str, params: &[Param]) -> ApiResult<Resource> {
        match self.resources.find_by_name(name) {
            | Some(resource) => {
                let keys = extract_template_keys(&resource.template);
                let blank = params.iter().find(|param| param.required && param.is_blank());
                let unplaced = params
                    .iter()
                    .find(|param| param.required && param.style.is_template_value() && !keys.contains(&param.name));
                match (blank, unplaced) {
                    | (Some(param), _) => Err(eyre!("Resource '{name}' requires a value for '{}'", param.name)),
                    | (None, Some(param)) => Err(eyre!("Resource '{name}' has no '{}' placeholder", param.name)),
                    | (None, None) => Ok(resource),
                }
            }
            | None => Err(eyre!("Resource '{name}' not found")),
        }
    }
    /// Render a configured resource URL without issuing its request.
    pub fn resource_url(&self, name: &str, data: Option<Vec<Param>>) -> ApiResult<String> {
        let context = self.context_with::<EmptyField, EmptyField>(data);
        self.resources
            .find_by_name(name)
            .map(|resource| render(&resource.template, &context))
            .ok_or_else(|| eyre!("Resource '{name}' not found"))
    }
    /// Send a resource request through `service` and return the response whatever its status.
    pub(crate) async fn send<Q, F>(&self, service: &(impl HttpService + Sync), name: &str, params: Vec<Param>) -> ApiResult<HttpResponse>
    where
        Q: QueryField + ValueValidator,
        F: QueryField,
    {
        match self.resource(name, &params) {
            | Ok(Resource { method, template, .. }) => {
                let url = render(&template, &self.context_with::<Q, F>(Some(params.clone())));
                debug!("=> {} {}", Label::run(), format!("{method} {url}").cyan());
                let headers = params.clone().into_headers();
                let has_body = matches!(method, HttpMethod::Patch | HttpMethod::Post | HttpMethod::Put);
                let request = HttpRequest::init()
                    .headers(headers)
                    .maybe_json_body(has_body.then(|| params.into_body()))
                    .method(method)
                    .url(url)
                    .build();
                service.execute(request).await
            }
            | Err(why) => Err(why),
        }
    }
    fn split_domain(value: &str) -> (String, Option<Scheme>, Option<u16>) {
        Uri::parse(value)
            .ok()
            .and_then(|uri| {
                uri.authority().map(|authority| {
                    (
                        authority.host().to_string(),
                        Some(Scheme::from(uri.scheme().as_str())).filter(|scheme| *scheme != Scheme::Unsupported),
                        authority.port_to_u16().ok().flatten(),
                    )
                })
            })
            .or_else(|| {
                let authority = format!("//{}", value.trim());
                UriRef::parse(authority.as_str()).ok().and_then(|uri| {
                    uri.authority()
                        .map(|parsed| (parsed.host().to_string(), None, parsed.port_to_u16().ok().flatten()))
                })
            })
            .unwrap_or_else(|| (value.trim().to_string(), None, None))
    }
    /// Create a new endpoint with a custom domain while preserving all other properties
    pub fn with_domain(&self, domain: impl Into<String>) -> Self {
        let (domain, scheme, port) = Self::split_domain(domain.into().as_str());
        Self {
            domain,
            scheme: scheme.or_else(|| self.scheme.clone()),
            port: port.or(self.port),
            ..self.clone()
        }
    }
}
impl From<Location> for Endpoint {
    fn from(value: Location) -> Self {
        let domain = value.host().unwrap_or_default();
        let port = value.port();
        Self::from_parts(domain, Some(value.scheme()), port)
    }
}
impl From<Repository> for Endpoint {
    fn from(value: Repository) -> Self {
        value.location().into()
    }
}
impl Environment {
    /// Return the first configured non-blank value in `names` precedence order, without surrounding whitespace
    pub fn first(&self, names: &[&str]) -> Option<&str> {
        names
            .iter()
            .filter_map(|name| self.0.get(&Self::key(name)))
            .map(|value| ExposeSecret::expose_secret(value).trim())
            .find(|value| !value.is_empty())
    }
    /// Read the process environment without loading `.env`
    pub fn from_process() -> Self {
        vars_os()
            .filter_map(|(name, value)| name.into_string().ok().zip(value.into_string().ok()))
            .collect()
    }
    /// Variable names ignore case on Windows, as they do in the process environment
    fn key(name: &str) -> String {
        if cfg!(windows) {
            name.to_uppercase()
        } else {
            name.to_string()
        }
    }
    /// Load `.env` into variables the process has not set, then read the process environment
    pub fn load() -> Self {
        if let Err(why) = dotenvy::from_filename(".env") {
            debug!("=> {} Load .env — {why}", Label::skip());
        }
        Self::from_process()
    }
    /// Return [`Environment::first`] as a secret
    pub fn secret(&self, names: &[&str]) -> Option<Secret> {
        self.first(names).map(Secret::from)
    }
}
impl fmt::Debug for Environment {
    /// List variable names only, because any value may be a credential
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_set().entries(self.0.keys()).finish()
    }
}
impl<K, V> FromIterator<(K, V)> for Environment
where
    K: AsRef<str>,
    V: Into<String>,
{
    fn from_iter<T: IntoIterator<Item = (K, V)>>(values: T) -> Self {
        Self(
            values
                .into_iter()
                .map(|(name, value)| (Self::key(name.as_ref()), Secret::from(value.into())))
                .collect(),
        )
    }
}
impl<T> FallbackResponse for Fallback<T>
where
    T: for<'de> Deserialize<'de> + fmt::Debug,
{
    fn into_error(content: &str) -> Option<eyre::Report> {
        serde_json::from_str::<T>(content).ok().map(|why| {
            let message = Self::to_string(content).unwrap_or_else(|| format!("{why:#?}"));
            eyre!("{}", diagnostic(&message))
        })
    }
}
impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                | HttpMethod::Get => "GET",
                | HttpMethod::Post => "POST",
                | HttpMethod::Put => "PUT",
                | HttpMethod::Patch => "PATCH",
                | HttpMethod::Delete => "DELETE",
            }
        )
    }
}
impl FallbackResponse for NoFallback {
    fn into_error(_: &str) -> Option<eyre::Report> {
        None
    }
    fn to_string(_: &str) -> Option<String> {
        None
    }
}
impl Param {
    /// Check if every value of this parameter is missing or blank
    fn is_blank(&self) -> bool {
        self.values.iter().flatten().flatten().all(|value| value.trim().is_empty())
    }
    /// Check if this parameter is a query parameter (either a query pair, boosted query field, or field list)
    pub fn is_query(&self) -> bool {
        self.style.is_query_pair() | self.style.is_query_field() | self.style.is_field_list()
    }
    /// Convert a list of params to a query string
    pub fn to_query_string<Q: QueryField + ValueValidator, F: QueryField>(params: Vec<Param>) -> String {
        let query = params
            .iter()
            .filter(|param| param.is_query() || param.style.is_key_value_pair())
            .map(|param| param.to_string::<Q, F>())
            .filter(|s| !s.is_empty())
            .collect::<Vec<String>>()
            .join("&");
        if !query.is_empty() {
            format!("?{query}")
        } else {
            String::new()
        }
    }
    /// Create a query pair parameter with key-value pairs
    /// ### Example
    /// ```ignore
    /// let param = Param::from_query_pair("q", vec![("given-names", "Jason"), ("family-name", "Wohlgemuth")]);
    /// let rendered = param.to_string::<orcid::SearchField, orcid::OutputColumn>();
    /// let expected = "q=given-names:Jason+AND+family-name:Wohlgemuth";
    /// assert_eq!(rendered, expected);
    /// ```
    pub fn from_query_pair(key: &str, pairs: Vec<(&str, &str)>) -> Self {
        Param::of_type(ParamStyle::QueryPair)
            .values(pairs.into_iter().map(|(k, v)| vec![Some(k), Some(v)]).collect())
            .with_key(key)
    }
    /// Create a field list parameter with a list of field names
    pub fn from_field_list(key: &str, fields: Vec<&str>) -> Self {
        Param::of_type(ParamStyle::FieldList)
            .values(fields.into_iter().map(|f| vec![Some(f)]).collect())
            .with_key(key)
    }
    /// Create a boosted query field parameter with a list of field names
    pub fn from_query_field(key: &str, fields: Vec<&str>) -> Self {
        Param::of_type(ParamStyle::QueryField)
            .values(fields.into_iter().map(|f| vec![Some(f)]).collect())
            .with_key(key)
    }

    /// Render this parameter to a query string using the provided field types.
    /// - `Q` is used for query pairs and boosted query fields and must support validation (`Validate` trait).
    /// - `F` is used for field lists (e.g., output columns).
    pub fn to_string<Q: QueryField + ValueValidator, F: QueryField>(&self) -> String {
        let key = self.name.as_str();
        let rendered: Option<String> = match self.style {
            | ParamStyle::QueryPair => {
                let separator = "+AND+";
                let pairs: Vec<(&str, &str)> = self
                    .values
                    .iter()
                    .filter_map(
                        |vec| match (vec.first().and_then(|o| o.as_deref()), vec.get(1).and_then(|o| o.as_deref())) {
                            | (Some(k), Some(v)) => Some((k, v)),
                            | _ => None,
                        },
                    )
                    .collect();
                param_from_query_pairs::<Q>(key, separator, pairs)
            }
            | ParamStyle::QueryField => {
                let separator = URL_ENCODED_SPACE;
                let fields: Vec<&str> = self.values.iter().filter_map(|vec| vec.first().and_then(|o| o.as_deref())).collect();
                param_from_query_fields::<Q>(key, separator, fields)
            }
            | ParamStyle::FieldList => {
                let separator = ",";
                let fields: Vec<&str> = self.values.iter().filter_map(|vec| vec.first().and_then(|o| o.as_deref())).collect();
                param_from_field_list::<F>(key, separator, fields)
            }
            | ParamStyle::KeyValuePair => {
                let value = self
                    .values
                    .iter()
                    .filter_map(|vec| vec.first().and_then(|o| o.as_deref()))
                    .collect::<String>();
                param_from_key_value_pair::<Q>(key, &value)
            }
            | _ => None,
        };
        rendered.unwrap_or_default()
    }
}
impl Default for Params {
    fn default() -> Self {
        Self::new()
    }
}
impl Params {
    /// Start building an empty param list
    pub fn new() -> Self {
        Self(Vec::new())
    }
    /// Build and return the underlying `Vec<Param>`
    pub fn build(self) -> Vec<Param> {
        self.0
    }
    /// Populate with Bearer auth header and identifier template value from a
    /// [`Configuration`] provider.
    pub fn from_config(config: &impl Configuration) -> Self {
        Self::new()
            .with_auth(ExposeSecret::expose_secret(config.token()), None)
            .with_template("identifier", config.identifier())
    }
    /// Add an authentication header from a `SecretBox<str>` if non-empty.
    pub fn with_auth_secret(self, token: &Secret, name: Option<&str>) -> Self {
        self.with_auth(ExposeSecret::expose_secret(token), name)
    }
    /// Add any pre-built `Param` value
    pub fn with(self, param: Param) -> Self {
        Self(self.0.into_iter().chain(once(param)).collect())
    }
    /// Add an `api_key` query parameter if the supplied key is non-empty.
    pub fn with_api_key(self, api_key: &str) -> Self {
        self.with_api_key_maybe(Some(api_key))
    }
    /// Add an `api_key` query parameter when an optional key is present and non-empty.
    pub fn with_api_key_maybe(self, api_key: Option<&str>) -> Self {
        match api_key.map(str::trim).filter(|value| !value.is_empty()) {
            | Some(value) => self.with_keyvalue("api_key", Some(value)),
            | None => self,
        }
    }
    /// Add an `api_key` query parameter from a `SecretBox<str>` if non-empty.
    pub fn with_api_key_secret(self, api_key: &Secret) -> Self {
        self.with_api_key(ExposeSecret::expose_secret(api_key))
    }
    /// Add an `api_key` query parameter from an optional `SecretBox<str>` if present and non-empty.
    pub fn with_api_key_secret_maybe(self, api_key: Option<&Secret>) -> Self {
        match api_key.map(ExposeSecret::expose_secret).map(str::trim).filter(|v| !v.is_empty()) {
            | Some(value) => self.with_keyvalue("api_key", Some(value)),
            | None => self,
        }
    }
    /// Add an authentication header if `token` is non-empty.
    ///
    /// When `name` is `None`, adds `Authorization: Bearer {token}` (Bearer auth).
    /// When `name` is `Some(header_name)`, adds `{header_name}: {token}` (custom header).
    ///
    /// Used by Bearer providers (OpenAI, RAiD) and custom-header providers (GitLab's `PRIVATE-TOKEN`).
    pub fn with_auth(self, token: &str, name: Option<&str>) -> Self {
        let value = token.trim();
        if !value.is_empty() {
            let (header_name, header_value): (&str, String) = match name {
                | None => ("Authorization", format!("Bearer {value}")),
                | Some(name) => (name, value.to_string()),
            };
            self.with(param!(Header, header_name, header_value.as_str()))
        } else {
            self
        }
    }
    /// Add an authentication header when an optional token is present and non-empty
    /// ### Note
    /// Uses the same header semantics as [`Params::with_auth`]
    pub fn with_auth_maybe(self, token: Option<&str>, name: Option<&str>) -> Self {
        match token.map(str::trim).filter(|value| !value.is_empty()) {
            | Some(value) => self.with_auth(value, name),
            | None => self,
        }
    }
    /// Add an authentication header from a `SecretBox<str>` if non-empty.
    pub fn with_auth_secret_maybe(self, token: Option<&Secret>, name: Option<&str>) -> Self {
        match token.map(ExposeSecret::expose_secret).map(str::trim).filter(|v| !v.is_empty()) {
            | Some(value) => self.with_auth(value, name),
            | None => self,
        }
    }
    /// Add a template-value parameter, skipping if the value is `None` or empty
    pub fn with_template(self, key: &str, value: Option<&str>) -> Self {
        match value {
            | Some(v) if !v.is_empty() => self.with(param!(ParamStyle::TemplateValue, key, v)),
            | _ => self,
        }
    }
    /// Add a template value the request cannot be sent without
    ///
    /// A blank value, or a resource without a `key` placeholder, fails before any request is sent.
    pub fn with_required_template(self, key: &str, value: &str) -> Self {
        self.with(Param {
            required: true,
            ..param!(ParamStyle::TemplateValue, key, value)
        })
    }
    /// Add a query key-value pair, skipping if the value is `None` or empty
    pub fn with_keyvalue(self, key: &str, value: Option<&str>) -> Self {
        match value {
            | Some(v) if !v.is_empty() => self.with(param!(ParamStyle::KeyValuePair, key, v)),
            | _ => self,
        }
    }
    /// Add a named body parameter (always added)
    pub fn with_body(self, key: &str, value: &str) -> Self {
        self.with(param!(ParamStyle::Body, key, value))
    }
    /// Add a named body parameter, skipping if the value is `None` or empty
    pub fn with_body_maybe(self, key: &str, value: Option<&str>) -> Self {
        match value {
            | Some(v) if !v.is_empty() => self.with(param!(ParamStyle::Body, key, v)),
            | _ => self,
        }
    }
    /// Add a field-list parameter (always added)
    pub fn with_field(self, key: &str, value: &str) -> Self {
        self.with(param!(ParamStyle::FieldList, key, value))
    }
    /// Merge custom parameters into this param list.
    /// Skipped when `custom` is empty to avoid unnecessary allocation.
    pub fn with_custom(self, custom: &[Param]) -> Self {
        if custom.is_empty() {
            self
        } else {
            Self(self.0.iter().chain(custom.iter()).cloned().collect())
        }
    }
}
impl fmt::Display for ResponseContent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::Json(content) | Self::Raw(content) | Self::Yaml(content) | Self::Xml(content) => formatter.write_str(content),
        }
    }
}
/// Blanket implementation for all types that satisfy the bounds
impl core::error::Error for UnknownIdentifier {}
impl fmt::Display for UnknownIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl<T> QueryField for T where T: fmt::Display + for<'a> TryFrom<&'a str> {}
impl fmt::Display for TextResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.content)
    }
}
impl TreeEntry {
    /// Whether this tree entry is a file
    pub fn is_file(&self) -> bool {
        self.entry_type == TreeEntryType::File
    }
    /// Whether this tree entry is a directory
    pub fn is_directory(&self) -> bool {
        self.entry_type == TreeEntryType::Directory
    }
    /// Consume the entry and return its repository-relative path
    pub fn path(self) -> String {
        self.path
    }
}
impl IntoBody for Vec<Param> {
    fn into_body(self) -> serde_json::Value {
        let params: Vec<Param> = self.into_iter().filter(|Param { style, .. }| style.is_body()).collect();
        match params.as_slice() {
            | [Param { name, values, .. }] if name.is_empty() => {
                let flattened: Vec<String> = values.iter().cloned().flat_map(|vec| vec.into_iter().flatten()).collect();
                if flattened.len() == 1 {
                    let raw = flattened.into_iter().next().unwrap_or_default();
                    serde_json::from_str::<serde_json::Value>(&raw).unwrap_or(serde_json::Value::String(raw))
                } else if flattened.is_empty() {
                    serde_json::Value::Null
                } else {
                    serde_json::Value::Array(flattened.into_iter().map(serde_json::Value::String).collect())
                }
            }
            | _ => {
                let body = params
                    .into_iter()
                    .map(|param| {
                        let Param { name, values, .. } = param;
                        let flattened: Vec<String> = values.into_iter().flat_map(|vec| vec.into_iter().flatten()).collect();
                        let value = if flattened.len() == 1 {
                            #[allow(clippy::unwrap_used)]
                            serde_json::Value::String(flattened.into_iter().next().unwrap())
                        } else if flattened.is_empty() {
                            serde_json::Value::Null
                        } else {
                            serde_json::Value::Array(flattened.into_iter().map(serde_json::Value::String).collect())
                        };
                        (name, value)
                    })
                    .collect();
                serde_json::Value::Object(body)
            }
        }
    }
}
impl IntoHeaders for Vec<Param> {
    fn into_headers(self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        self.into_iter().filter(|Param { style, .. }| style.is_header()).for_each(|param| {
            let Param { name, values, .. } = param;
            if let Ok(header_name) = name.parse::<HeaderName>() {
                values.into_iter().for_each(|vec| {
                    vec.into_iter().for_each(|opt_value| {
                        if let Some(raw) = opt_value {
                            if let Ok(mut header_value) = HeaderValue::from_str(&raw) {
                                header_value.set_sensitive(true);
                                headers.append(header_name.clone(), header_value);
                            }
                        }
                    });
                });
            }
        });
        headers
    }
}
/// Provider error detail with its credentials masked and its length bounded, so it can go in errors and logs
pub(crate) fn diagnostic(detail: &str) -> String {
    let masked = match serde_json::from_str::<serde_json::Value>(detail) {
        | Ok(value) if value.is_array() || value.is_object() => serde_json::to_string_pretty(&mask_json(value)).unwrap_or_default(),
        | _ => redact_sensitive_text(detail.trim()),
    };
    if masked.is_empty() {
        "no response detail".to_string()
    } else {
        masked.chars().take(MAXIMUM_DIAGNOSTIC_CHARACTERS).collect()
    }
}
pub(crate) fn extract_template_keys(template: &str) -> Vec<String> {
    fn extract_key(expression: &str) -> Option<String> {
        let trimmed = expression.trim().trim_matches('-');
        trimmed
            .split('|')
            .next()
            .map(str::trim)
            .and_then(|base| base.split_whitespace().next().map(str::trim))
            .and_then(|key| (!key.is_empty()).then(|| key.to_string()))
    }
    template
        .split("{{")
        .skip(1)
        .filter_map(|segment| segment.split_once("}}").map(|(before, _)| before))
        .filter_map(extract_key)
        .unique()
        .collect()
}
/// Returns the value of the first header in `names` that is present and valid UTF-8.
pub fn first_header<'a>(headers: &'a HeaderMap, names: &[&str]) -> Option<&'a str> {
    names.iter().filter_map(|name| headers.get(*name)).find_map(|value| value.to_str().ok())
}
/// Whether an HTTP status reports success
pub(crate) fn is_success(status_code: u16) -> bool {
    (200..=299).contains(&status_code)
}
fn mask_json(value: serde_json::Value) -> serde_json::Value {
    let mask_entry = |(key, value): (String, serde_json::Value)| {
        let normalized = key.replace(['-', '_'], "").to_ascii_lowercase();
        let is_sensitive = SENSITIVE_KEY_SUFFIXES.iter().any(|suffix| normalized.ends_with(suffix));
        let value = if is_sensitive { "[REDACTED]".into() } else { mask_json(value) };
        (key, value)
    };
    match value {
        | serde_json::Value::Array(items) => items.into_iter().map(mask_json).collect(),
        | serde_json::Value::Object(entries) => entries.into_iter().map(mask_entry).collect(),
        | serde_json::Value::String(text) => redact_sensitive_text(&text).into(),
        | value => value,
    }
}
/// Create a query string from a list of field values
pub(crate) fn param_from_field_list<T: QueryField>(key: &str, separator: &str, fields: Vec<&str>) -> Option<String> {
    let values: Vec<String> = fields
        .into_iter()
        .filter_map(|value: &str| {
            let val = value;
            match T::try_from(val) {
                | Ok(column) => Some(column.to_string()),
                | Err(_) => None,
            }
        })
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(format!("{key}={}", values.join(separator)))
    }
}
/// Create a query string component from a key-value pair with key and value validation
pub(crate) fn param_from_key_value_pair<T: QueryField + ValueValidator>(key: &str, value: &str) -> Option<String> {
    match T::try_from(key) {
        | Ok(field) => {
            if field.is_valid(value) {
                Some(format!("{}={}", field, urlencoding::encode(value)))
            } else {
                warn!("=> {} Invalid key value ({}{})", Label::using(), format!("{key}=").dimmed(), value.red());
                None
            }
        }
        | Err(_) => {
            warn!("=> {} Invalid key ({}{})", Label::using(), key.red(), format!("={value}").dimmed());
            None
        }
    }
}
/// Create a boosted query string from a list of fields with weighted relevance
pub(crate) fn param_from_query_fields<T: QueryField>(key: &str, separator: &str, fields: Vec<&str>) -> Option<String> {
    let valid_fields: Vec<T> = fields.into_iter().filter_map(|value| T::try_from(value).ok()).collect();
    if valid_fields.is_empty() {
        None
    } else {
        let count = valid_fields.len();
        Some(format!(
            "{}={}",
            key,
            valid_fields
                .into_iter()
                .enumerate()
                .map(|(i, field)| format!("{}{URL_ENCODED_CARAT}{}.0", field, count.saturating_add(1).saturating_sub(i)))
                .collect::<Vec<String>>()
                .join(separator),
        ))
    }
}
/// Create a query string from a lookup table of key-value pairs with field validation
pub(crate) fn param_from_query_pairs<T: QueryField + ValueValidator>(key: &str, separator: &str, pairs: Vec<(&str, &str)>) -> Option<String> {
    let values: Vec<String> = pairs
        .into_iter()
        .filter_map(|(k, v)| {
            let key: &str = k;
            let value: &str = v.trim();
            match T::try_from(key) {
                | Ok(field) => {
                    if field.is_valid(value) {
                        Some(format!("{}:{}", field, urlencoding::encode(value)))
                    } else {
                        warn!(
                            "=> {} Invalid query value ({}{})",
                            Label::using(),
                            format!("{key}=").dimmed(),
                            value.red()
                        );
                        None
                    }
                }
                | Err(_) => {
                    warn!("=> {} Invalid query key ({}{})", Label::using(), key.red(), format!("={value}").dimmed());
                    None
                }
            }
        })
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(format!("{}={}", key, values.join(separator)))
    }
}
pub(crate) fn parse_json<R>(content: &str) -> ApiResult<R>
where
    R: for<'de> Deserialize<'de>,
{
    match serde_json::from_str::<R>(content) {
        | Ok(response) => Ok(response),
        | Err(why) => Err(eyre!(why)),
    }
}
pub(crate) fn parse_xml<R>(content: &str) -> ApiResult<R>
where
    R: for<'de> Deserialize<'de>,
{
    match quick_xml::de::from_str::<R>(content) {
        | Ok(response) => Ok(response),
        | Err(why) => Err(eyre!(why)),
    }
}
pub(crate) fn parse_yaml<R>(content: &str) -> ApiResult<R>
where
    R: for<'de> Deserialize<'de>,
{
    match serde_norway::from_str::<R>(content) {
        | Ok(response) => Ok(response),
        | Err(why) => Err(eyre!(why)),
    }
}
/// Construct a query string for an endpoint API query from a list of field-value pairs, a list of fields, and a list of fields with boosted relevance.
///
/// The query string is constructed by joining the following parts with "&":
///
/// - The field-value pairs, joined with "+AND+", prefixed with "?q=".
/// - The list of fields, joined with ",", prefixed with "&fl=".
/// - The list of fields with boosted relevance, joined with URL encoded space, prefixed with "&qf=".
///
/// If the list of field-value pairs is empty, an empty string is returned.
pub(crate) fn query_string<Q: QueryField + ValueValidator, F: QueryField>(
    query_pairs: Vec<(&str, &str)>,
    field_list: Vec<&str>,
    query_fields: Vec<&str>,
) -> String {
    let params = vec![
        Param::from_query_pair("q", query_pairs),
        Param::from_field_list("fl", field_list),
        Param::from_query_field("qf", query_fields),
    ];
    Param::to_query_string::<Q, F>(params)
}
pub(crate) fn render(template: &str, context: &Context) -> String {
    let missing_values = extract_template_keys(template)
        .into_iter()
        .filter(|key| !context.contains_key(key))
        .map(|key| (key, serde_json::Value::String(String::new())));
    let merged = match context.clone().into_json() {
        | serde_json::Value::Object(existing) => serde_json::Value::Object(existing.into_iter().chain(missing_values).collect()),
        | _ => serde_json::Value::Object(missing_values.collect()),
    };
    Context::from_serialize(merged)
        .ok()
        .and_then(|context| Tera::one_off(template, &context, false).ok())
        .unwrap_or_default()
}
/// Validate that a required secret is present and non-empty
/// ### Note
/// The returned error intentionally excludes secret values
pub(crate) fn require_non_empty_secret(secret: &Secret, path: &str, names: &[&str]) -> ApiResult<Secret> {
    let value = ExposeSecret::expose_secret(secret).trim();
    if value.is_empty() {
        let env_list = names.join(", ");
        Err(eyre!("Missing required token for {path} request. Set one of: {env_list}"))
    } else {
        Ok(Secret::from(value))
    }
}
fn response_content(response: HttpResponse) -> ApiResult<ResponseContent> {
    match String::from_utf8(response.body) {
        | Ok(text) => {
            trace!("=> {} Response {text}", Label::using());
            if detect_json(&text) {
                Ok(ResponseContent::Json(text))
            } else if detect_xml(&text) {
                Ok(ResponseContent::Xml(text))
            } else {
                Ok(ResponseContent::Raw(text))
            }
        }
        | Err(why) => Err(eyre!("HTTP response body is not valid UTF-8 — {why}")),
    }
}
/// Normalize an external username into a stable path component
pub fn sluggify(username: &str, user_id: u64) -> String {
    let (slug, _) = username
        .trim()
        .to_ascii_lowercase()
        .chars()
        .fold((String::new(), false), |(mut value, separator), character| {
            if character.is_ascii_alphanumeric() {
                value.push(character);
                (value, false)
            } else if !value.is_empty() && !separator {
                value.push('-');
                (value, true)
            } else {
                (value, separator)
            }
        });
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        format!("user-{user_id}")
    } else {
        slug.to_string()
    }
}

#[cfg(test)]
mod tests;
