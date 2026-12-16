//! Portable API endpoint declarations.
//!
//! These shapes describe what an ACRE `endpoints` entry contains. They carry no credentials, HTTP client or templating engine;
//! the host builds its runtime endpoint from them.
use acorn_core::{OneOrMany, Scheme};
use acorn_schema::{agent::AuthenticationScheme, validation::Validate};
use alloc::string::String;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// HTTP method used to invoke an endpoint resource.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HttpMethod {
    /// HTTP GET
    #[default]
    Get,
    /// HTTP DELETE
    Delete,
    /// HTTP PATCH
    Patch,
    /// HTTP POST
    Post,
    /// HTTP PUT
    Put,
}
/// Authentication scheme declared for an endpoint.
///
/// The credential itself is never part of ACRE; the host resolves it at request time.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
pub struct Authentication {
    /// The scheme used for authenticating API requests
    pub scheme: AuthenticationScheme,
}
/// API endpoint with named resource templates.
/// ### Note
/// Resource templates use handlebars-style syntax; the host renders them.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
pub struct Endpoint {
    /// The domain of the API endpoint
    pub domain: String,
    /// The name of the API endpoint (used mainly for logging and identification)
    pub name: String,
    /// The scheme of the API endpoint
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<Scheme>,
    /// The port of the API endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Authentication scheme for accessing the API endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication: Option<Authentication>,
    /// Root path for the API endpoint
    /// ### Example
    /// "v3.0" for ORCiD API
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    /// Resource data for generating full paths for the API endpoint using templates
    pub resources: OneOrMany<Resource>,
}
/// Named resource of an endpoint, invoked with a method and a path template.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
pub struct Resource {
    /// Resource name (e.g., "search", "status")
    pub name: String,
    /// HTTP method to use when invoking this resource (e.g., GET, POST)
    #[serde(default)]
    pub method: HttpMethod,
    /// Template for the resource path (e.g., "/expanded-search/{{ query }}")
    pub template: String,
}
