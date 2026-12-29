//! Module for communicating with RAiD service point API
//!
//! See <https://metadata.raid.org> for more information
//!
use crate::io::api::{self, is_success, require_non_empty_secret, ApiResult, Configuration, Endpoint, Fallback, Param, Params, RemoteResource};
use crate::io::http::{HttpService, ReqwestHttpService};
use crate::util::constants::app::DEFAULT_RAID_DOMAIN;
use crate::util::constants::env::{RAID_API_TOKEN, RAID_SERVER_HOST, RAID_TOKEN_VARIABLE_NAMES};
use acorn_core::options::{ApiExtension, ApiOptions};
use acorn_schema::pid::raid::Metadata;
use acorn_schema::validation::Validate;
use bon::Builder;
use color_eyre::eyre::eyre;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use veil::Redact;

/// A service point's full record list has no paging, so this bounds the largest list ACORN will read.
const MAXIMUM_RESPONSE_BYTES: usize = 64 * 1024 * 1024;
const TEMPLATE: &str = "raid::api";
/// RAiD API options
///
/// Configuration options for RAiD API operations
pub type Options = ApiOptions<Extension, Param>;
/// Server response for RAiD API errors
/// ### Example JSON output
/// ```json
/// {
///   "type": "https://raid.org.au/errors#InvalidDateException",
///   "title": "Invalid date",
///   "status": 400,
///   "detail": "2023-08-28; 2023-08; 2023 is an invalid date or has an unsupported format.",
///   "instance": "https://raid.org.au",
///   "failures": [
///     {
///       "fieldId": "access.statement.language.schemaUri",
///       "errorType": "invalidValue",
///       "message": "schema is unknown/unsupported"
///     }
///   ]
/// }
/// ```
#[derive(Builder, Clone, Debug, Serialize, Deserialize)]
#[builder(start_fn = with_token, on(String, into), on(api::Secret, into))]
pub struct ErrorResponse {
    /// Error type
    #[serde(rename = "type")]
    pub error_type: String,
    /// Error title
    pub title: String,
    /// HTTP status code
    pub status: u16,
    /// Detailed error message
    pub detail: String,
    /// Error instance
    pub instance: String,
    /// Validation failures associated with this error response
    pub failures: Option<Vec<ErrorResponseFailure>>,
}
/// RAiD API error response failure
/// ### Example JSON output
/// ```json
/// {
///   "fieldId": "access.statement.language.schemaUri",
///   "errorType": "invalidValue",
///   "message": "schema is unknown/unsupported"
/// }
/// ```
#[derive(Builder, Clone, Debug, Serialize, Deserialize)]
#[builder(start_fn = with_token, on(String, into), on(api::Secret, into))]
pub struct ErrorResponseFailure {
    /// Field associated with this validation failure
    #[serde(rename = "fieldId")]
    pub field_id: String,
    /// Error type for this failure
    #[serde(rename = "errorType")]
    pub error_type: String,
    /// Human-readable failure message
    pub message: String,
}
/// RAiD-specific API options.
#[derive(Builder, Clone, Debug, Default)]
#[builder(start_fn = init)]
pub struct Extension {
    /// Metadata for minting a new RAiD record
    pub metadata: Option<Metadata>,
    /// RAiD prefix (e.g., "10.83962")
    pub prefix: Option<String>,
    /// RAiD suffix (e.g., "000001")
    pub suffix: Option<String>,
}
/// RAiD service point
///
/// Primary entry point for interfacing with a RAiD service point
#[derive(Builder, Deserialize, Serialize, Validate, Redact)]
#[builder(start_fn = with_token, on(String, into), on(api::Secret, into))]
pub struct ServicePoint {
    /// Service point identifier
    pub identifier: String,
    /// Service point endpoint URL
    #[validate(url)]
    pub url: String,
    /// Service point bearer token for authentication
    #[serde(skip, default)]
    #[redact]
    pub token: Option<api::Secret>,
}
/// RAiD service point response
///
/// Primary entry point for interfacing with a RAiD service point
///
/// ###Example Response
/// ```json
/// {
///   "id": 20000033,
///   "name": "Oak Ridge National Laboratory",
///   "identifierOwner": "https://ror.org/01qz5mb56",
///   "repositoryId": "ATHH.AZKTIF",
///   "prefix": "10.83962",
///   "groupId": "212777f8-ecfe-43a6-a809-e6a551d393e3",
///   "techEmail": "research@ornl.gov",
///   "adminEmail": "raid@ornl.gov",
///   "enabled": true,
///   "appWritesEnabled": true
/// }
/// ```
#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ServicePointResponse {
    /// Identifier of associated response
    #[serde(alias = "id")]
    pub identifier: u64,
    /// Name of service point associated with response
    pub name: String,
    /// ROR of service point owner
    #[validate(ror)]
    #[serde(alias = "identifierOwner")]
    pub owner: String,
    /// Repository identifier
    #[serde(alias = "repositoryId")]
    pub repository: Option<String>,
    /// RAiD prefix used by service point
    pub prefix: String,
    /// Group identifier
    #[serde(alias = "groupId")]
    pub group: String,
    /// Email address for technical support
    #[serde(alias = "techEmail")]
    pub tech_email: String,
    /// Email address for administrative support
    #[serde(alias = "adminEmail")]
    pub admin_email: String,
    /// Status of service point
    pub enabled: bool,
    /// Status of app writes
    #[serde(alias = "appWritesEnabled")]
    pub app_writes_enabled: bool,
}
impl ApiExtension for Extension {
    fn default_domain() -> String {
        String::from(DEFAULT_RAID_DOMAIN)
    }
    fn env_token_var() -> &'static str {
        RAID_API_TOKEN
    }
    fn env_domain_var() -> &'static str {
        RAID_SERVER_HOST
    }
}
/// Resolve the endpoint and the authentication parameter every RAiD request needs, before any request exists
fn authenticate(options: &Options, action: &str) -> ApiResult<(Endpoint, Params)> {
    let path = format!("{TEMPLATE}::{action}");
    require_non_empty_secret(&options.token, &path, &RAID_TOKEN_VARIABLE_NAMES).and_then(|token| {
        Endpoint::from_template(TEMPLATE).map(|endpoint| (endpoint.with_domain(options.domain()), Params::new().with_auth_secret(&token, None)))
    })
}
/// Create a RAiD record with provided metadata
///
/// The metadata must be valid, so a record that RAiD would reject is never sent.
pub async fn create_record(options: &Options) -> ApiResult<Metadata> {
    create_record_with(options, &ReqwestHttpService::default()).await
}
/// Create a RAiD record through a bounded, credential-safe injectable transport.
pub(crate) async fn create_record_with(options: &Options, service: &(impl HttpService + Sync)) -> ApiResult<Metadata> {
    let action = "record::create";
    let metadata = options.extension.metadata.as_ref();
    let body = metadata
        .ok_or_else(|| eyre!("RAiD metadata is required for creating a record"))
        .and_then(|metadata| {
            metadata
                .validate()
                .map_err(|why| eyre!("RAiD metadata is not valid — {why}"))
                .map(|()| metadata)
        })
        .and_then(|metadata| serde_json::to_vec(metadata).map_err(|why| eyre!("Failed to serialize RAiD metadata to JSON — {why}")));
    match (body, authenticate(options, action)) {
        | (Ok(body), Ok((endpoint, params))) => {
            let params = params.with_custom(options.params()).build();
            let response = endpoint
                .execute_resource(
                    service,
                    action,
                    Some(params),
                    Some(body),
                    Some("application/json"),
                    MAXIMUM_RESPONSE_BYTES,
                )
                .await;
            endpoint
                .handle_response_or::<Metadata, Fallback<ErrorResponse>>(response, is_success)
                .map(|response| response.value)
        }
        | (Err(why), _) | (_, Err(why)) => Err(why),
    }
}
/// Read the one item `options` identifies, or every item when it has no identifier.
async fn read<T>(options: &Options, action: &str, service: &(impl HttpService + Sync)) -> ApiResult<Vec<T>>
where
    T: DeserializeOwned,
{
    match authenticate(options, action) {
        | Ok((endpoint, params)) => {
            let identifier = options.identifier().filter(|value| !value.is_empty());
            let params = params.with_template("identifier", identifier).with_custom(options.params()).build();
            let response = endpoint
                .execute_resource(service, action, Some(params), None, None, MAXIMUM_RESPONSE_BYTES)
                .await;
            if identifier.is_some() {
                let item = endpoint.handle_response_or::<T, Fallback<ErrorResponse>>(response, is_success);
                item.map(|response| vec![response.value])
            } else {
                let items = endpoint.handle_response_or::<Vec<T>, Fallback<ErrorResponse>>(response, is_success);
                items.map(|response| response.value)
            }
        }
        | Err(why) => Err(why),
    }
}
/// Retrieve RAiD record(s) attached to associated service point of provided options
///
/// If no identifier is provided, will return all RAiD records attached to the associated service point.
///
/// ### Example
/// ```ignore
/// use acorn::io::api::raid;
///
/// let options = raid::Options::from_env();
/// let result = raid::record(&options).await;
/// ```
pub async fn record(options: &Options) -> ApiResult<Vec<Metadata>> {
    record_with(options, &ReqwestHttpService::default()).await
}
/// Retrieve RAiD record(s) through a bounded, credential-safe injectable transport.
pub(crate) async fn record_with(options: &Options, service: &(impl HttpService + Sync)) -> ApiResult<Vec<Metadata>> {
    read(options, "record", service).await
}
/// Retrieve all service point(s) for a given server
///
/// If no identifier is provided, will return all service points for the associated server
///
/// ### Example
/// ```ignore
/// use acorn::io::api::raid;
///
/// let options = raid::Options::from_env();
/// let result = raid::service_point(&options).await;
/// ```
pub async fn service_point(options: &Options) -> ApiResult<Vec<ServicePointResponse>> {
    service_point_with(options, &ReqwestHttpService::default()).await
}
/// Retrieve service point(s) through a bounded, credential-safe injectable transport.
pub(crate) async fn service_point_with(options: &Options, service: &(impl HttpService + Sync)) -> ApiResult<Vec<ServicePointResponse>> {
    read(options, "service-point", service).await
}
