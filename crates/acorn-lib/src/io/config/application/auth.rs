//! Non-secret ACRE authorization profiles and source policy.
//!
//! Parsing and validation live in [`acorn_acre`]. This module translates a validated profile into host auth requests.
use acorn_acre::AuthConfiguration as AcreAuthConfiguration;
pub use acorn_acre::{AuthCache, AuthCloud, AuthFlow, AuthProfile, AuthProvider, AuthResource, SharePointSource, SourceProvider};
#[cfg(feature = "auth")]
use acorn_host::auth::{config::Resource, entra::Profile, TokenRequest};
use acorn_schema::validation::{Validate, ValidationReport};
#[cfg(feature = "auth")]
use color_eyre::eyre::{eyre, Result as EyreResult};
use core::ops::{Deref, DerefMut};
use serde::{Deserialize, Serialize};

/// Host view of an ACRE authorization configuration.
///
/// The portable shape is [`acorn_acre::AuthConfiguration`]. Field access and validation forward to it.
/// Host `From` impls translate cloud, grant, and persistence values.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct AuthConfiguration(AcreAuthConfiguration);
/// Validated host inputs selected from an ACRE authorization profile.
#[cfg(feature = "auth")]
#[derive(Debug)]
pub struct ResolvedProfile {
    /// Selected profile name.
    pub name: String,
    /// Validated public-client settings.
    pub profile: Profile,
    /// Resource and scopes requested from the provider.
    pub request: TokenRequest,
}
impl AuthConfiguration {
    /// Resolve a named or first-declared profile into validated host inputs.
    #[cfg(feature = "auth")]
    pub fn resolve_profile(&self, name: Option<&str>, resource_name: Option<&str>, scope_override: Option<&[String]>) -> EyreResult<ResolvedProfile> {
        self.profile(name)
            .ok_or_else(|| eyre!("Auth profile is missing or unknown"))
            .and_then(|(profile_name, selected)| {
                selected
                    .resources
                    .values()
                    .map(|item| Resource::try_new(&item.audience, item.scopes.clone()).map_err(Into::into))
                    .collect::<EyreResult<Vec<_>>>()
                    .and_then(|resources| {
                        selected
                            .resources
                            .get(resource_name.unwrap_or(&selected.default_resource))
                            .ok_or_else(|| eyre!("Selected auth resource is missing"))
                            .and_then(|selected_resource| {
                                let scopes = scope_override.map_or_else(|| selected_resource.scopes.clone(), <[String]>::to_vec);
                                Resource::try_new(&selected_resource.audience, scopes)
                                    .map_err(Into::into)
                                    .and_then(|request_resource| {
                                        Profile::try_new(
                                            selected.cloud.into(),
                                            selected.client_id.clone(),
                                            selected.flow.into(),
                                            selected.cache.into(),
                                            selected.tenant_id.clone(),
                                            resources,
                                        )
                                        .map_err(Into::into)
                                        .map(|profile| ResolvedProfile {
                                            name: profile_name.to_string(),
                                            profile,
                                            request: TokenRequest {
                                                account: None,
                                                resource: request_resource,
                                            },
                                        })
                                    })
                            })
                    })
            })
    }
}
impl Deref for AuthConfiguration {
    type Target = AcreAuthConfiguration;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for AuthConfiguration {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl Validate for AuthConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        self.0.validate()
    }
}
