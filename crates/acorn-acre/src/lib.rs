#![doc = include_str!("../README.md")]
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#[cfg(any(feature = "alloc", test))]
extern crate alloc;
#[cfg(feature = "alloc")]
mod bucket;
#[cfg(feature = "alloc")]
mod error;
#[cfg(feature = "alloc")]
mod folder;
#[cfg(feature = "alloc")]
mod job;

#[cfg(feature = "alloc")]
use acorn_core::OneOrMany;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use bon::Builder;
#[cfg(feature = "alloc")]
pub use bucket::{Bucket, BucketSource};
#[cfg(feature = "alloc")]
pub use error::AcreError;
#[cfg(feature = "alloc")]
pub use folder::{BucketReference, Folder, FolderOptions, VariableReferences};
#[cfg(feature = "alloc")]
pub use job::{JobId, JobSchedule};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Supported Application Configuration for Research Enablement schema versions.
///
/// Version 1 documents are not supported. Migrate them to 2.0.0 before use.
#[derive(Clone, Copy, Debug, Default, Eq, eserde::Deserialize, JsonSchema, PartialEq, Serialize)]
pub enum AcreSchemaVersion {
    /// ACRE schema version 2.0.0.
    #[default]
    #[serde(rename = "2.0.0")]
    V2_0_0,
}
/// Whitelist entry for downloadable items
/// ### Note
/// An empty whitelist is interpreted to mean there are no restrictions and any item will be allowed
#[cfg(feature = "alloc")]
#[derive(Builder, Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[builder(start_fn = init)]
pub struct WhitelistLookup {
    /// Whitelisted buckets
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buckets: Option<OneOrMany<String>>,
    /// Whitelisted model IDs/URLs, or one URL to a JSON whitelist document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<OneOrMany<String>>,
}
/// Registered repository processing action.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, strum::Display, strum::EnumIs)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum WorkflowAction {
    /// Check quality without changing content.
    Check,
    /// Invoke configured enrichment capabilities.
    Enrich,
    /// Normalize and deterministically serialize content.
    Format,
    /// Gather research activity into a report from a configured source.
    Gather,
    /// Create a linked-data companion artifact.
    Link,
    /// Parse and validate content.
    Validate,
}

#[cfg(test)]
mod tests;
