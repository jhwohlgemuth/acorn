//! Resolve named endpoint authentication without returning credentials over IPC.
use crate::credentials::{self, Kind, Scope, Store};
use acorn_host::command::agent::{Endpoint, EndpointMode};
use secrecy::SecretString;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EndpointRequest {
    origin: String,
    model: String,
    mode: EndpointMode,
    profile: String,
    use_saved_credential: bool,
}
impl EndpointRequest {
    pub(super) fn resolve(&self, store: &impl Store, offline: bool) -> Result<(Endpoint, Option<SecretString>), String> {
        self.settings(offline).and_then(|endpoint| {
            let secret = if self.use_saved_credential {
                credentials::load(store, self.scope()).map(Some)
            } else {
                Ok(None)
            };
            secret.map(|secret| (endpoint, secret))
        })
    }
    fn scope(&self) -> Scope {
        Scope {
            kind: Kind::Endpoint,
            origin: self.origin.clone(),
            profile: self.profile.clone(),
        }
    }
    fn settings(&self, offline: bool) -> Result<Endpoint, String> {
        self.scope().normalized().and_then(|scope| {
            let endpoint = Endpoint {
                origin: scope.origin,
                model: self.model.clone(),
                mode: self.mode,
                offline,
            };
            endpoint.validate().map(|()| endpoint)
        })
    }
    pub(super) fn validate(&self, offline: bool) -> Result<(), String> {
        self.settings(offline).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::RefCell;
    use secrecy::ExposeSecret;
    use serde_json::json;

    struct SelectedStore {
        expected: RefCell<Option<String>>,
    }
    impl Store for SelectedStore {
        fn delete(&self, _handle: &str) -> Result<(), String> {
            unreachable!()
        }
        fn load(&self, handle: &str) -> Result<Option<SecretString>, String> {
            let mut expected = self.expected.borrow_mut();
            match expected.as_ref() {
                | Some(value) if value != handle => Ok(None),
                | _ => {
                    *expected = Some(handle.into());
                    Ok(Some("synthetic-endpoint-token".into()))
                }
            }
        }
        fn save(&self, _handle: &str, _secret: &SecretString) -> Result<(), String> {
            unreachable!()
        }
    }
    fn request() -> EndpointRequest {
        serde_json::from_value(
            json!({"origin":"https://example.invalid","model":"fixture","mode":"chat-completions","profile":"work","use_saved_credential":true}),
        )
        .unwrap()
    }

    #[test]
    fn test_endpoint_credentials_require_exact_scope() {
        let store = SelectedStore {
            expected: RefCell::new(None),
        };
        let (endpoint, secret) = request().resolve(&store, false).unwrap();
        assert_eq!(endpoint.origin, "https://example.invalid");
        assert_eq!(secret.unwrap().expose_secret(), "synthetic-endpoint-token");
        let mut changed = request();
        changed.profile = "other".into();
        assert!(changed.resolve(&store, false).unwrap_err().contains("No saved credential"));
        changed = request();
        changed.origin = "https://other.invalid".into();
        assert!(changed.resolve(&store, false).is_err());
        assert!(request().resolve(&store, true).unwrap_err().contains("Offline"));
        changed.use_saved_credential = false;
        assert!(changed.resolve(&store, false).unwrap().1.is_none());
    }
}
