//! Scoped secrets in the operating system's protected credential store.
use ring::digest::{digest, SHA256};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use url::{Host, Url};

const SERVICE: &str = "org.ornl.acorn.desktop.credentials.v1";
const STORE_ERROR: &str = "Protected credential store unavailable, locked or access denied. Unlock it and restart ACORN if necessary.";
pub(crate) trait Store {
    fn delete(&self, handle: &str) -> Result<(), String>;
    fn load(&self, handle: &str) -> Result<Option<SecretString>, String>;
    fn save(&self, handle: &str, secret: &SecretString) -> Result<(), String>;
}
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    Claude,
    Codex,
    Daemon,
    Endpoint,
    Github,
    Gitlab,
    Opencode,
}
pub(crate) struct NativeStore;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaveRequest {
    pub consent: bool,
    pub scope: Scope,
    pub secret: SecretString,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scope {
    pub kind: Kind,
    pub origin: String,
    pub profile: String,
}
#[derive(Debug, Serialize)]
pub(crate) struct Status {
    pub handle: String,
    pub scope: Scope,
    pub stored: bool,
}
impl Store for NativeStore {
    fn delete(&self, handle: &str) -> Result<(), String> {
        entry(handle).and_then(|entry| match entry.delete_credential() {
            | Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            | Err(_) => Err(STORE_ERROR.into()),
        })
    }
    fn load(&self, handle: &str) -> Result<Option<SecretString>, String> {
        entry(handle).and_then(|entry| match entry.get_password() {
            | Ok(secret) => Ok(Some(secret.into())),
            | Err(keyring::Error::NoEntry) => Ok(None),
            | Err(_) => Err(STORE_ERROR.into()),
        })
    }
    fn save(&self, handle: &str, secret: &SecretString) -> Result<(), String> {
        entry(handle).and_then(|entry| entry.set_password(secret.expose_secret()).map_err(|_| STORE_ERROR.into()))
    }
}
impl SaveRequest {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let secret = self.secret.expose_secret();
        if !self.consent {
            Err("Consent is required to save or replace this scoped credential".into())
        } else if secret.is_empty() || secret.len() > 8192 || secret.chars().any(char::is_control) {
            Err("Enter a credential of 1–8192 bytes without control characters".into())
        } else {
            self.scope.normalized().map(|_| ())
        }
    }
}
impl Scope {
    fn handle(&self) -> Result<String, String> {
        serde_json::to_vec(self)
            .map(|bytes| digest(&SHA256, &bytes).as_ref().iter().map(|byte| format!("{byte:02x}")).collect())
            .map_err(|_| "Cannot identify credential scope".into())
    }
    pub(crate) fn normalized(&self) -> Result<Self, String> {
        if self.profile.is_empty()
            || self.profile.len() > 64
            || !self
                .profile
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            || self.origin.len() > 512
        {
            Err("Use a profile identifier of 1–64 letters, digits, hyphens or underscores and an origin of at most 512 bytes".into())
        } else {
            Url::parse(&self.origin)
                .map_err(|_| "Enter an HTTPS origin, such as https://github.com".to_string())
                .and_then(|url| {
                    let loopback = match url.host() {
                        | Some(Host::Ipv4(address)) => address.is_loopback(),
                        | Some(Host::Ipv6(address)) => address.is_loopback(),
                        | Some(Host::Domain(name)) => name == "localhost",
                        | None => false,
                    };
                    let local_service = !matches!(self.kind, Kind::Github | Kind::Gitlab) && url.scheme() == "http" && loopback;
                    if url.host_str().is_none()
                        || !(url.scheme() == "https" || local_service)
                        || !url.username().is_empty()
                        || url.password().is_some()
                        || url.path() != "/"
                        || url.query().is_some()
                        || url.fragment().is_some()
                    {
                        Err("Use an HTTPS origin without paths, credentials, query or fragment; service profiles also allow loopback HTTP".into())
                    } else {
                        Ok(Self {
                            kind: self.kind,
                            origin: url.origin().ascii_serialization(),
                            profile: self.profile.clone(),
                        })
                    }
                })
        }
    }
}
pub(crate) fn delete(store: &impl Store, scope: Scope) -> Result<Status, String> {
    scope.normalized().and_then(|scope| {
        scope.handle().and_then(|handle| {
            store.delete(&handle).map(|()| Status {
                handle,
                scope,
                stored: false,
            })
        })
    })
}
fn entry(handle: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, handle).map_err(|_| STORE_ERROR.into())
}
pub(crate) fn load(store: &impl Store, scope: Scope) -> Result<SecretString, String> {
    scope.normalized().and_then(|scope| scope.handle()).and_then(|handle| {
        store
            .load(&handle)
            .and_then(|secret| secret.ok_or_else(|| "No saved credential matches this origin and profile".into()))
    })
}
pub(crate) fn save(store: &impl Store, request: SaveRequest) -> Result<Status, String> {
    request.validate().and_then(|()| request.scope.normalized()).and_then(|scope| {
        scope
            .handle()
            .and_then(|handle| store.save(&handle, &request.secret).map(|()| Status { handle, scope, stored: true }))
    })
}
pub(crate) fn status(store: &impl Store, scope: Scope) -> Result<Status, String> {
    scope.normalized().and_then(|scope| {
        scope.handle().and_then(|handle| {
            store.load(&handle).map(|secret| Status {
                handle,
                scope,
                stored: secret.is_some(),
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeMap;
    use core::cell::RefCell;

    #[derive(Default)]
    struct MemoryStore(RefCell<BTreeMap<String, SecretString>>);
    struct UnavailableStore;
    impl Store for MemoryStore {
        fn delete(&self, handle: &str) -> Result<(), String> {
            self.0.borrow_mut().remove(handle);
            Ok(())
        }
        fn load(&self, handle: &str) -> Result<Option<SecretString>, String> {
            Ok(self.0.borrow().get(handle).cloned())
        }
        fn save(&self, handle: &str, secret: &SecretString) -> Result<(), String> {
            self.0.borrow_mut().insert(handle.into(), secret.clone());
            Ok(())
        }
    }
    impl Store for UnavailableStore {
        fn delete(&self, _: &str) -> Result<(), String> {
            Err(STORE_ERROR.into())
        }
        fn load(&self, _: &str) -> Result<Option<SecretString>, String> {
            Err(STORE_ERROR.into())
        }
        fn save(&self, _: &str, _: &SecretString) -> Result<(), String> {
            Err(STORE_ERROR.into())
        }
    }
    fn request(scope: Scope, secret: &str) -> SaveRequest {
        SaveRequest {
            consent: true,
            scope,
            secret: secret.to_string().into(),
        }
    }
    fn scope() -> Scope {
        Scope {
            kind: Kind::Github,
            origin: "https://github.com".into(),
            profile: "default".into(),
        }
    }

    #[test]
    fn test_consent_bounds_and_forged_scope() {
        let store = MemoryStore::default();
        let mut value = request(scope(), "synthetic-secret");
        value.consent = false;
        assert!(save(&store, value).is_err());
        for secret in ["".to_string(), "x".repeat(8193), "line\nbreak".into()] {
            assert!(save(&store, request(scope(), &secret)).is_err());
        }
        assert!(store.0.borrow().is_empty());
        assert!(serde_json::from_value::<Scope>(
            serde_json::json!({"kind":"github","origin":"https://github.com","profile":"default","handle":"forged"})
        )
        .is_err());
        assert!(serde_json::from_value::<SaveRequest>(serde_json::json!({"scope":scope(),"secret":"x","consent":true,"path":"forged"})).is_err());
    }
    #[test]
    fn test_normalized_origin_and_scoped_isolation() {
        let store = MemoryStore::default();
        let saved = save(&store, request(scope(), "synthetic-secret")).unwrap();
        let mut normalized = scope();
        normalized.origin = "https://GITHUB.com:443/".into();
        assert_eq!(status(&store, normalized).unwrap().handle, saved.handle);
        for other in [
            Scope {
                kind: Kind::Gitlab,
                ..scope()
            },
            Scope {
                origin: "https://other.example".into(),
                ..scope()
            },
            Scope {
                profile: "other".into(),
                ..scope()
            },
        ] {
            assert!(!status(&store, other.clone()).unwrap().stored);
            delete(&store, other).unwrap();
            assert!(status(&store, scope()).unwrap().stored);
        }
    }
    #[test]
    #[ignore = "requires an unlocked protected store; writes only a unique synthetic entry"]
    fn test_real_protected_store_lifecycle() {
        if let Ok(profile) = std::env::var("ACORN_CREDENTIAL_RESTART_PROFILE") {
            let identity = Scope {
                profile,
                origin: "https://credential-test.invalid".into(),
                ..scope()
            };
            assert!(status(&NativeStore, identity).unwrap().stored);
        } else {
            let profile = format!(
                "test-{}-{}",
                std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
            );
            let identity = Scope {
                profile,
                origin: "https://credential-test.invalid".into(),
                ..scope()
            };
            let store = NativeStore;
            assert!(!status(&store, identity.clone()).unwrap().stored);
            let first = save(&store, request(identity.clone(), "acorn-synthetic-test-only"));
            let reopened = acorn_cmd::CommandSpec::new(std::env::current_exe().unwrap())
                .args(["--exact", "credentials::tests::test_real_protected_store_lifecycle", "--ignored"])
                .env("ACORN_CREDENTIAL_RESTART_PROFILE", &identity.profile)
                .checked_execute(&acorn_cmd::ExecutionOptions::new().with_timeout(core::time::Duration::from_secs(15)));
            let replaced = save(&NativeStore, request(identity.clone(), "acorn-synthetic-replacement-only"));
            let deleted = delete(&NativeStore, identity.clone());
            assert!(first.unwrap().stored);
            assert!(reopened.is_ok(), "fresh process can reopen the protected entry");
            assert!(replaced.unwrap().stored);
            assert!(!deleted.unwrap().stored);
            assert!(!status(&NativeStore, identity).unwrap().stored);
        }
    }
    #[test]
    #[ignore = "requires a machine or isolated container without a protected store"]
    fn test_real_protected_store_unavailable() {
        let identity = Scope {
            origin: "https://credential-test.invalid".into(),
            profile: format!("unavailable-{}", std::process::id()),
            ..scope()
        };
        assert!(status(&NativeStore, identity.clone()).is_err());
        assert!(save(&NativeStore, request(identity.clone(), "synthetic-secret")).is_err());
        assert!(delete(&NativeStore, identity).is_err());
    }
    #[test]
    fn test_redaction_replace_and_delete() {
        let store = MemoryStore::default();
        let value = request(scope(), "synthetic-secret");
        assert!(!format!("{value:?}").contains("synthetic-secret"));
        let saved = save(&store, value).unwrap();
        assert!(!serde_json::to_string(&saved).unwrap().contains("synthetic-secret"));
        let replacement = save(&store, request(scope(), "replacement-secret")).unwrap();
        assert_eq!(replacement.handle, saved.handle);
        assert_eq!(store.load(&saved.handle).unwrap().unwrap().expose_secret(), "replacement-secret");
        assert!(!delete(&store, scope()).unwrap().stored);
        assert!(!status(&store, scope()).unwrap().stored);
        assert!(delete(&store, scope()).is_ok());
    }
    #[test]
    fn test_rejects_ambiguous_or_insecure_origins() {
        for origin in [
            "http://github.com",
            "http://localhost",
            "https://user:token@example.org",
            "https://example.org/path",
            "https://example.org/?token=secret",
            "https://example.org/#fragment",
            "file:///tmp/file",
        ] {
            assert!(
                Scope {
                    origin: origin.into(),
                    ..scope()
                }
                .normalized()
                .is_err(),
                "{origin}"
            );
        }
        assert!(Scope {
            kind: Kind::Daemon,
            origin: "http://127.0.0.1:8080".into(),
            ..scope()
        }
        .normalized()
        .is_ok());
        assert!(Scope {
            kind: Kind::Endpoint,
            origin: "http://[::1]:11434".into(),
            ..scope()
        }
        .normalized()
        .is_ok());
        assert!(Scope {
            kind: Kind::Endpoint,
            origin: "http://localhost.example.org".into(),
            ..scope()
        }
        .normalized()
        .is_err());
    }
    #[test]
    fn test_unavailable_store_never_reports_success() {
        assert!(status(&UnavailableStore, scope()).is_err());
        assert!(save(&UnavailableStore, request(scope(), "synthetic-secret")).is_err());
        assert!(delete(&UnavailableStore, scope()).is_err());
    }
}
