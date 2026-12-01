//! Exact provider-origin credential lookup for private metadata enrichment previews.
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::local::{
    enrichment::{self, Request},
    resolve,
};
use secrecy::ExposeSecret;
use serde_json::Value;
use std::path::Path;

/// Resolve identifiers with exact-origin provider profiles kept outside the webview.
pub(crate) fn resolve(companion: &Path, digest: &str, request: &resolve::Request, cancellation: CancellationToken) -> Result<Value, String> {
    request
        .validate()
        .and_then(|()| {
            request
                .profiles()
                .into_iter()
                .map(|(origin, name, profile)| {
                    credentials::load(
                        &NativeStore,
                        Scope {
                            kind: Kind::Endpoint,
                            origin: origin.into(),
                            profile: profile.into(),
                        },
                    )
                    .map(|secret| (name, secret))
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .and_then(|credentials| {
            let credentials = credentials
                .iter()
                .map(|(name, secret)| (*name, secret.expose_secret()))
                .collect::<Vec<_>>();
            resolve::run_with_credentials(companion, digest, request, &credentials, cancellation)
        })
}
/// Resolve only selected provider credentials and preview an enriched private copy.
pub(crate) fn run(companion: &Path, digest: &str, request: &Request, cancellation: CancellationToken) -> Result<Value, String> {
    request
        .validate()
        .and_then(|()| {
            request
                .profiles()
                .into_iter()
                .map(|(origin, name, profile)| {
                    credentials::load(
                        &NativeStore,
                        Scope {
                            kind: Kind::Endpoint,
                            origin: origin.into(),
                            profile: profile.into(),
                        },
                    )
                    .map(|secret| (name, secret))
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .and_then(|credentials| {
            let credentials = credentials
                .iter()
                .map(|(name, secret)| (*name, secret.expose_secret()))
                .collect::<Vec<_>>();
            enrichment::run_with_credentials(companion, digest, request, &credentials, cancellation)
        })
}
